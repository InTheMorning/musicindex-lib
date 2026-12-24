// Runs the case file against the JavaScript module (musicindex ADR 0049 R-QUERY-3).
// The crate runs the same file. A difference between them is a defect, so correct
// the module or the crate, and do not change a case to make a test pass.
//
// Usage: node --test search/tests/query_text_module.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { moduleTextBlock, readModuleMessages, writeModuleTextBlock } from '../scripts/write-module-texts.mjs';

import {
  createQueryText,
  defaultRules,
  exampleQueryList,
  hostKeepsRow,
  hostMatches,
  indexOrderPairs,
  kindPairs,
  quoteFieldValue,
} from '../web/query-text.mjs';

const moduleUrl = new URL('../web/query-text.mjs', import.meta.url);
const file = JSON.parse(readFileSync(new URL('../cases/query-text-cases.json', import.meta.url), 'utf8'));
const {
  apply_cases: applyCases,
  cases,
  cursor_cases: cursorCases,
  example_cases: exampleCases,
  example_queries: exampleQueries,
  field_table: fieldTableCases,
  host_cases: hostCases,
  label_cases: labelCases,
  note_cases: noteCases,
  order_cases: orderCases,
  quote_cases: quoteCases,
  scope_note_cases: scopeNoteCases,
} = file;

const canonical = (value) => {
  if (Array.isArray(value)) return value.map(canonical);
  if (value !== null && typeof value === 'object') {
    return Object.fromEntries(Object.keys(value).sort().map((key) => [key, canonical(value[key])]));
  }
  return value;
};
const same = (a, b) => JSON.stringify(canonical(a)) === JSON.stringify(canonical(b));

// The plan options of a case. A case with no `options` has the default options
// (musicindex ADR 0112 R-QUERY-18 item 4).
const optionsOf = (expected) => ({
  sendExclusionsOnly: expected.options?.send_exclusions_only === true,
  searchMedium: expected.options?.search_medium === true,
  searchRoleFilter: expected.options?.search_role_filter === true,
});

const resultOf = (queryText, expected) => {
  const { text } = expected;
  const options = optionsOf(expected);
  const terms = queryText.parse(text);
  return {
    text,
    ...(expected.options === undefined ? {} : { options: expected.options }),
    terms,
    scope: queryText.scope(terms),
    index_q: queryText.indexQ(terms),
    runnable: queryText.runnable(terms, options),
    plan: queryText.plan(terms, options),
  };
};

const failures = (queryText) => cases.filter((expected) => {
  try {
    return !same(resultOf(queryText, expected), expected);
  } catch {
    return true;
  }
});

test('musicindex ADR 0049 R-QUERY-3: the module gives each result of the case file', () => {
  assert.ok(cases.length > 0);
  const queryText = createQueryText({ language: 'en' });
  const differences = failures(queryText).map((expected) => [
    JSON.stringify(expected.text),
    `  case:   ${JSON.stringify(canonical(expected))}`,
    `  module: ${JSON.stringify(canonical(resultOf(queryText, expected)))}`,
  ].join('\n'));
  assert.equal(
    differences.length,
    0,
    `musicindex ADR 0049 R-QUERY-3: ${differences.length} of ${cases.length} cases differ. `
      + `Correct the module or the crate. Do not change a case to make this test pass.\n${differences.join('\n')}`,
  );
});

test('Stophammer ADR 0084: the module gives each order of the case file', () => {
  assert.ok(orderCases.length > 0);
  for (const { capabilities, run, sort, reverse, params } of orderCases) {
    assert.deepEqual(
      indexOrderPairs({ sort, reverse }, run, capabilities),
      params,
      `Stophammer ADR 0084: ${JSON.stringify({ capabilities, run, sort, reverse })}. Correct indexOrderPairs.`,
    );
  }
});

test('musicindex ADR 0020 R-WORD-1: the module gives each label of the case file', () => {
  assert.ok(labelCases.length > 0);
  const { releaseKind, kindLabel } = createQueryText({ language: 'en' });
  for (const { stated, track_count: count, label } of labelCases) {
    assert.equal(
      kindLabel(releaseKind(stated, count)),
      label,
      `musicindex ADR 0020 R-WORD-1: ${JSON.stringify({ stated, count })}. Correct releaseKind.`,
    );
  }
});

test('musicindex ADR 0118 R-QUERY-7: the module gives the field table of the case file', () => {
  assert.deepEqual(
    JSON.parse(JSON.stringify(createQueryText({ language: 'en' }).fieldTable)),
    fieldTableCases,
    'musicindex ADR 0118 R-QUERY-7: correct fieldTable, or change the case with the ADR that owns the rule.',
  );
});

test('musicindex ADR 0118 R-QUERY-11: the module gives each quote case', () => {
  assert.ok(quoteCases.length > 0);
  for (const { text, value } of quoteCases) {
    assert.equal(
      quoteFieldValue(text),
      value,
      `musicindex ADR 0118 R-QUERY-11: quoteFieldValue(${JSON.stringify(text)}) must give ${JSON.stringify(value)}. Correct quoteFieldValue.`,
    );
  }
});

test('musicindex ADR 0118 R-QUERY-11: a placeholder is the quoted value of its example', () => {
  for (const row of createQueryText({ language: 'en' }).fieldTable.filter((entry) => entry.placeholder !== null)) {
    assert.equal(
      row.example,
      row.token + quoteFieldValue(row.placeholder),
      `musicindex ADR 0118 R-QUERY-11: the example of ${row.token} must be the token and the quoted placeholder. Correct the row.`,
    );
  }
});

test('musicindex ADR 0118 R-QUERY-7: the module gives each cursor case', () => {
  assert.ok(cursorCases.length > 0);
  const queryText = createQueryText({ language: 'en' });
  for (const expected of cursorCases) {
    const { text, before, library } = expected;
    assert.ok(text.startsWith(before));
    const result = queryText.fieldListRows(text, before.length, library, optionsOf(expected));
    const actual = {
      text,
      before,
      library,
      ...(expected.options === undefined ? {} : { options: expected.options }),
      edit: result.edit === null
        ? null
        : { before: text.slice(0, result.edit.start), text: text.slice(result.edit.start, result.edit.end) },
      rows: result.rows,
      names: result.names,
      error: result.error,
    };
    assert.deepEqual(
      actual,
      expected,
      `musicindex ADR 0118 R-QUERY-7: ${JSON.stringify({ text, before, library })}. Correct fieldListRows.`,
    );
  }
});

test('musicindex ADR 0117 R-CORE-1: the module applies each field list row', () => {
  assert.ok(applyCases.length > 0);
  const queryText = createQueryText({ language: 'en' });
  for (const expected of applyCases) {
    const { text, before, choice } = expected;
    assert.ok(text.startsWith(before));
    let row = choice;
    if (choice.name === undefined) {
      row = queryText.fieldListRows(text, before.length, 'present').rows
        .find((item) => item.field === choice.field && item.value === choice.value);
      assert.ok(row, `musicindex ADR 0117 R-CORE-1: ${JSON.stringify(expected)} has no field list row. Correct the case.`);
    }
    const result = queryText.applyFieldRow(text, before.length, row);
    const edit = result === null ? null : { text: result.text, before: result.text.slice(0, result.cursor) };
    assert.deepEqual(
      edit,
      expected.edit,
      `musicindex ADR 0117 R-CORE-1: ${JSON.stringify({ text, before, choice })}. Correct applyFieldRow.`,
    );
  }
});

test('musicindex ADR 0118 R-QUERY-8: the module gives each note case', () => {
  assert.ok(noteCases.length > 0);
  const queryText = createQueryText({ language: 'en' });
  for (const expected of noteCases) {
    const { text, library, note } = expected;
    const options = optionsOf(expected);
    const terms = queryText.parse(text);
    assert.deepEqual(
      queryText.searchNote(terms, queryText.plan(terms, options), library, options),
      note,
      `musicindex ADR 0118 R-QUERY-8: ${JSON.stringify({ text, library, options })}. Correct searchNote.`,
    );
  }
});

test('musicindex ADR 0118 R-QUERY-8: the module gives each scope note case', () => {
  assert.ok(scopeNoteCases.length > 0);
  const queryText = createQueryText({ language: 'en' });
  for (const expected of scopeNoteCases) {
    const { text, entity, note } = expected;
    const options = optionsOf(expected);
    const terms = queryText.parse(text);
    assert.deepEqual(
      queryText.scopeNote(terms, queryText.plan(terms, options), entity),
      note,
      `musicindex ADR 0118 R-QUERY-8: ${JSON.stringify({ text, entity, options })}. Correct scopeNote.`,
    );
  }
});

test('musicindex ADR 0062 R-QUERY-16: the module gives each host case', () => {
  assert.ok(hostCases.length > 0);
  for (const expected of hostCases) {
    const { value, feed_host: feedHost } = expected;
    assert.deepEqual(
      {
        value,
        feed_host: feedHost,
        matches: feedHost === null ? null : hostMatches(value, feedHost),
        host_keeps: hostKeepsRow(value, false, feedHost),
        not_host_keeps: hostKeepsRow(value, true, feedHost),
      },
      expected,
      `musicindex ADR 0062 R-QUERY-16: ${JSON.stringify({ value, feedHost })}. Correct hostMatches or hostKeepsRow.`,
    );
  }
});

// A person cannot give these values to the crate, because its type does not hold them.
test('Stophammer ADR 0084 section 5: the module sends no parameter that gives 400', () => {
  const capabilities = ['sort'];
  assert.deepEqual(indexOrderPairs({ sort: 'relevance', reverse: true }, 'command', capabilities), []);
  assert.deepEqual(indexOrderPairs({ sort: 'other', reverse: true }, 'command', capabilities), []);
});

// The usual JavaScript forms. Each one replaces one rule of the module.
const mistakes = {
  'isSpace with the regular expression \\s': { isSpace: (ch) => /\s/.test(ch) },
  'field names with toLowerCase': { lowerAscii: (text) => text.toLowerCase() },
  'isAlphanumeric with \\p{L}\\p{N}': { isAlphanumeric: (text) => /[\p{L}\p{N}]/u.test(text) },
  'a day checked with Date.UTC': {
    validDay: (year, month, day) => {
      const date = new Date(Date.UTC(year, month - 1, day));
      return date.getUTCMonth() === month - 1 && date.getUTCDate() === day && date.getUTCFullYear() === year;
    },
  },
  'a day with no check of the month length': {
    validDay: (_year, month, day) => month >= 1 && month <= 12 && day >= 1 && day <= 31,
  },
  // A value above 2^53 is also above the u32 limit, so the two forms refuse it. An
  // amount of more than 308 digits gives an exception with this form.
  'numbers with Number': {
    readNumber: (text) => (/^[0-9]+$/.test(text) ? BigInt(Number(text)) : null),
  },
};

for (const [name, rules] of Object.entries(mistakes)) {
  test(`the cases catch this JavaScript mistake: ${name}`, () => {
    const wrong = failures(createQueryText({ ...defaultRules, ...rules }));
    assert.ok(
      wrong.length > 0,
      `musicindex ADR 0049 R-QUERY-3 item 3: no case catches "${name}". Add a case that the crate passes.`,
    );
  });
}

test('musicindex ADR 0049 R-QUERY-6: each set of kinds gives its request', () => {
  const pairs = (name, value) => [['kind', 'unknown'], [name, value]];
  assert.equal(kindPairs([]), null);
  assert.equal(kindPairs(['ep']), null);
  assert.deepEqual(kindPairs(['single']), pairs('tracks', '1'));
  assert.deepEqual(kindPairs(['album']), pairs('min_tracks', '2'));
  assert.deepEqual(kindPairs(['album', 'single']), pairs('min_tracks', '1'));
  assert.deepEqual(kindPairs(['album', 'ep', 'single']), pairs('min_tracks', '1'));
  assert.deepEqual(kindPairs(['ep', 'single']), pairs('tracks', '1'));
  assert.deepEqual(kindPairs(['ep', 'album']), pairs('min_tracks', '2'));
  // The plan gives `playlist` its `medium` (musicindex ADR 0118 R-QUERY-22).
  assert.equal(kindPairs(['playlist']), null);
  assert.deepEqual(kindPairs(['playlist', 'single']), pairs('tracks', '1'));
});

test('musicindex ADR 0118 R-QUERY-21: the module gives the examples of the case file', () => {
  assert.deepEqual(
    [...exampleQueryList],
    exampleQueries,
    'musicindex ADR 0118 R-QUERY-21 item 4: change exampleQueryList and the case file together.',
  );
  assert.equal(exampleCases.length, 8);
  const queryText = createQueryText({ language: 'en' });
  for (const expected of exampleCases) {
    assert.deepEqual(
      queryText.exampleQueries(optionsOf(expected)),
      expected.examples,
      `musicindex ADR 0118 R-QUERY-21 item 7: the examples for ${JSON.stringify(expected.options)}. Correct exampleQueries.`,
    );
  }
});

// Each set of the plan options, as the module reads them.
const eachOptionSet = () => [0, 1, 2, 3, 4, 5, 6, 7].map((bits) => ({
  sendExclusionsOnly: (bits & 1) !== 0,
  searchMedium: (bits & 2) !== 0,
  searchRoleFilter: (bits & 4) !== 0,
}));

test('musicindex ADR 0118 R-QUERY-21 items 5, 7 and 8: each example is a correct Index query', () => {
  const queryText = createQueryText({ language: 'en' });
  const canExclude = ['artist:', 'title:', 'release:', 'host:'];
  for (const text of exampleQueryList) {
    const terms = queryText.parse(text);
    assert.ok(
      terms.every((term) => term.kind !== 'field' || term.state === 'valid'),
      `musicindex ADR 0118 R-QUERY-21 item 5: ${text} has a field error. Change exampleQueryList.`,
    );
    assert.equal(
      queryText.scope(terms),
      'everything',
      `musicindex ADR 0118 R-QUERY-21 item 8: ${text} has a Library field or in:. Change exampleQueryList.`,
    );
    assert.ok(
      terms.every((term) => !term.excluded || term.kind !== 'field' || canExclude.includes(term.field)),
      `musicindex ADR 0118 R-QUERY-21 item 5: ${text} has a - before a field that the Index cannot exclude. Change exampleQueryList.`,
    );
  }
  for (const options of eachOptionSet()) {
    const given = queryText.exampleQueries(options);
    for (const text of exampleQueryList) {
      const sends = queryText.plan(queryText.parse(text), options).skip === undefined;
      assert.equal(
        given.includes(text),
        sends,
        `musicindex ADR 0118 R-QUERY-21 item 7: ${text} with ${JSON.stringify(options)}. Correct exampleQueries.`,
      );
    }
  }
  assert.ok(queryText.exampleQueries({}).length > 0);
});

// Stophammer ADR 0123 section 1: the node runs a request only with a word, a
// positive filter, or an exclusion. `medium` is none of them. The node runs a
// request with only exclusions only when the app sends one (`sendExclusionsOnly`).
test('Stophammer ADR 0123 section 1: each example request has a positive term', () => {
  const queryText = createQueryText({ language: 'en' });
  const positive = ['artist', 'title', 'release', 'host', 'kind', 'tracks', 'min_tracks', 'max_tracks', 'after',
    'before', 'min_duration', 'max_duration', 'role'];
  for (const options of eachOptionSet()) {
    for (const text of queryText.exampleQueries(options)) {
      const queryPlan = queryText.plan(queryText.parse(text), options);
      for (const entity of ['feed', 'track', 'publisher']) {
        const request = queryPlan[entity];
        if (request === null) continue;
        const names = request.params.map(([name]) => name);
        const takes = request.q !== null
          || names.some((name) => positive.includes(name))
          || (options.sendExclusionsOnly && names.some((name) => name.startsWith('not_')));
        assert.ok(
          takes,
          `Stophammer ADR 0123 section 1: the ${entity} request of ${text} with ${JSON.stringify(options)} has no `
            + 'word, no positive filter and no exclusion, so the node gives missing_positive_term. Correct hasPositive '
            + 'or the example in exampleQueryList.',
        );
      }
    }
  }
});

// A count from 1 is in the range of a request when the label of that count is one of
// its kinds. A count of zero is the known difference of R-QUERY-6 item 1.
test('musicindex ADR 0049 R-QUERY-6: the label and the request agree', () => {
  const { releaseKind } = createQueryText({ language: 'en' });
  const all = ['album', 'ep', 'single'];
  for (let mask = 1; mask < 8; mask += 1) {
    const kinds = all.filter((_kind, bit) => mask & (1 << bit));
    const params = Object.fromEntries(kindPairs(kinds) ?? []);
    const requested = (count) => {
      if (kindPairs(kinds) === null) return false;
      if (params.tracks !== undefined) return count === Number(params.tracks);
      return count >= Number(params.min_tracks)
        && (params.max_tracks === undefined || count <= Number(params.max_tracks));
    };
    for (let count = 1; count <= 200; count += 1) {
      assert.equal(
        kinds.includes(releaseKind(null, count)),
        requested(count),
        `musicindex ADR 0049 R-QUERY-6: ${kinds} and ${count} tracks. Change TRACK_COUNTS so each set `
          + 'of kinds gives one range with no gap, or change kindPairs.',
      );
    }
  }
});

test('musicindex ADR 0049 R-QUERY-4 item 4: the module loads as one file with no dependency', () => {
  const source = readFileSync(moduleUrl, 'utf8');
  assert.doesNotMatch(
    source,
    /^\s*import\b|\bimport\(|\brequire\(|\bprocess\.|\bfetch\(|\bDeno\./m,
    'musicindex ADR 0049 R-QUERY-4 item 4: the module has no import and no I/O. The website calls fetch.',
  );
});

const textDrift = 'ADR 0162 R-LANG-1: the texts of query-text.mjs differ from language/texts. Run node search/scripts/write-module-texts.mjs.';
const checkTextBlock = (source) => assert.ok(moduleTextBlock(source) === writeModuleTextBlock(), textDrift);

test('ADR 0162 R-LANG-1: the text block matches the Fluent files', () => {
  checkTextBlock(readFileSync(moduleUrl, 'utf8'));
});

test('The text guard detects a change to one character', () => {
  const source = readFileSync(moduleUrl, 'utf8').replace('"kind-album": "Album"', '"kind-album": "album"');
  assert.throws(() => checkTextBlock(source), { message: textDrift });
});

test('The tag, base language and English supply each message in order', () => {
  const english = readFileSync(new URL('../../language/texts/en.ftl', import.meta.url), 'utf8');
  const texts = {
    en: readModuleMessages(english, 'en.ftl'),
    fr: readModuleMessages(`
kind-album = Album français
kind-single = Simple
search-field-artist-placeholder = nom de l’artiste
`, 'fr.ftl'),
    'fr-CA': { 'kind-album': 'Album québécois' },
  };
  const labels = ({ kindLabel }) => ['album', 'single', 'ep'].map(kindLabel);
  const quebec = createQueryText({ language: 'fr-CA', texts });
  assert.deepEqual(labels(quebec), ['Album québécois', 'Simple', 'EP']);
  assert.deepEqual(labels(createQueryText({ language: 'fr-BE', texts })), ['Album français', 'Simple', 'EP']);
  assert.deepEqual(labels(createQueryText({ texts })), ['Album', 'Single', 'EP']);
  assert.equal(quebec.fieldTable[0].example, 'artist:"nom de l’artiste"');
});

test('The module uses the number form of the tag when the base language supplies the message', async () => {
  const english = readFileSync(new URL('../../language/texts/en.ftl', import.meta.url), 'utf8');
  const en = readModuleMessages(english, 'en.ftl');
  const fr = readModuleMessages('search-exclusion-limit-title = Limite de { NUMBER($count) }', 'fr.ftl');
  const source = readFileSync(moduleUrl, 'utf8').replace('const INDEX_EXCLUSION_MAX = 10;', 'const INDEX_EXCLUSION_MAX = 10000;');
  const { createQueryText: queryTextForLimit } = await import('data:text/javascript,' + encodeURIComponent(source));
  const plan = { skip: 'too_many_exclusions' };
  for (const [language, base, expected] of [
    ['fr-CA', fr, 'Limite de 10\u00a0000'],
    ['fr-BE', fr, 'Limite de 10\u202f000'],
    ['fr-CA', {}, 'Music Index takes up to 10,000 exclusions'],
  ]) {
    const queryText = queryTextForLimit({ language, texts: { en, fr: base } });
    assert.equal(queryText.searchNote([], plan, 'absent').title, expected);
  }
});

test('The text generator rejects an unsupported Fluent form', () => {
  assert.throws(() => readModuleMessages('search-error = { DATETIME($date) }', 'en.ftl'), /en.ftl: search-error/);
});
