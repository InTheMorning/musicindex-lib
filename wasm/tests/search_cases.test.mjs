// Runs the example_cases of search/cases/query-text-cases.json through the
// JavaScript binding of musicindex-wasm (musicindex ADR 0117 R-CORE-5 item 2,
// ADR 0118 R-QUERY-21). Run wasm/tests/run.sh first. It writes the binding to
// target/wasm-js.
// A difference is a defect. Correct the crate, or change the case with the ADR
// that owns the rule (musicindex ADR 0118).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { exampleQueries, initSync } from "../../target/wasm-js/musicindex_wasm.js";

const root = new URL("../../", import.meta.url);
initSync({
  module: readFileSync(new URL("target/wasm-js/musicindex_wasm_bg.wasm", root)),
});
const file = JSON.parse(readFileSync(new URL("search/cases/query-text-cases.json", root), "utf8"));

test("musicindex ADR 0118 R-QUERY-21: the binding gives the examples of each case", () => {
  assert.ok(file.example_cases.length > 0);
  const differences = [];
  for (const item of file.example_cases) {
    const actual = exampleQueries(item.options);
    if (JSON.stringify(actual) !== JSON.stringify(item.examples)) {
      differences.push(`${JSON.stringify(item.options)}\n  binding: ${JSON.stringify(actual)}`);
    }
  }
  assert.deepEqual(differences, [], `${differences.length} of ${file.example_cases.length} cases differ`);
});

test("musicindex ADR 0118 R-QUERY-21: no options are the default options", () => {
  assert.deepEqual(exampleQueries(undefined), exampleQueries({}));
  assert.throws(() => exampleQueries({ search_role_filter: "yes" }), (error) => error.code === "input");
});
