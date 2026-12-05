// The live walk of musicindex ADR 0118 R-QUERY-21: each example query that a
// node gets gives rows on that node.
//
// Run: deno run --allow-net search/scripts/examples-give-rows.mjs [NODE]
// NODE is the base URL of a node. The default is https://api.musicindex.org.
//
// The script reads the capabilities of the node and makes the plan options from
// them, as an app does. For each example that the module gives with those
// options, it sends each request of the plan. An example passes when one or more
// requests give rows. The script stops with code 1 when an example gives no row.
//
// This check needs the network and the data of a node, so CI does not run it.
// Run it after each change of the example list, and record the result in the
// task file.

import { createQueryText } from '../web/query-text.mjs';

const node = (Deno.args[0] ?? 'https://api.musicindex.org').replace(/\/$/, '');
const getJSON = async (url) => {
  const response = await fetch(url);
  const body = await response.json();
  if (!response.ok) throw new Error(`${url} gives ${response.status}: ${JSON.stringify(body)}`);
  return body;
};

const capabilities = (await getJSON(`${node}/v1/node/capabilities`)).capabilities ?? [];
const options = {
  sendExclusionsOnly: capabilities.includes('search_exclusion_only'),
  searchMedium: capabilities.includes('search_medium'),
  searchRoleFilter: capabilities.includes('search_role_filter'),
};
console.log(`${node}: options ${JSON.stringify(options)}`);

const queryText = createQueryText();
let failed = 0;
for (const example of queryText.exampleQueries(options)) {
  const plan = queryText.plan(queryText.parse(example), options);
  const counts = [];
  for (const entity of ['feed', 'track', 'publisher']) {
    const request = plan[entity];
    if (request === null || request === undefined) continue;
    const url = new URL(`${node}/v1/search`);
    url.searchParams.append('type', entity);
    if (request.q !== null) url.searchParams.append('q', request.q);
    for (const [name, value] of request.params) url.searchParams.append(name, value);
    const rows = (await getJSON(url)).data ?? [];
    counts.push([entity, rows.length]);
  }
  const rows = counts.some(([, count]) => count > 0);
  if (!rows) failed += 1;
  const list = counts.map(([entity, count]) => `${entity} ${count}`).join(', ');
  console.log(`${rows ? 'rows' : 'NO ROWS'}: ${example} (${list})`);
}
if (failed > 0) {
  console.log(`musicindex ADR 0118 R-QUERY-21: ${failed} of the examples give no row on ${node}. `
    + 'Change the example in search/src/examples.rs and search/web/query-text.mjs.');
  Deno.exit(1);
}
