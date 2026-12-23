// Runs value/cases/amounts.json and value/cases/percentages-cases.json through
// the JavaScript binding of musicindex-wasm (musicindex ADR 0117 R-CORE-5 item 2). Run
// wasm/tests/run.sh first. It writes the binding to target/wasm-js.
// A difference is a defect. Correct the crate, or change the case with the ADR
// that owns the rule (musicindex ADR 0075 and ADR 0114).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { initSync, percentages, splitAmount, wholeSats } from "../../target/wasm-js/musicindex_wasm.js";

const root = new URL("../../", import.meta.url);
initSync({
  module: readFileSync(new URL("target/wasm-js/musicindex_wasm_bg.wasm", root)),
});
const file = JSON.parse(readFileSync(new URL("value/cases/amounts.json", root), "utf8"));
const percentageFile = JSON.parse(readFileSync(new URL("value/cases/percentages-cases.json", root), "utf8"));

test("musicindex ADR 0117 R-CORE-5: the binding gives each part of amounts.json", () => {
  assert.ok(file.cases.length > 0);
  const differences = [];
  for (const item of file.cases) {
    const payment = {
      amount_msat: item.amount_msat,
      app_percents: item.app_percents,
      episode: item.episode,
      songs: item.songs,
    };
    let actual;
    let matches;
    try {
      actual = splitAmount(payment);
      matches = item.error === undefined &&
        JSON.stringify(actual) === JSON.stringify(item.parts_msat);
    } catch (error) {
      actual = error.code;
      matches = error.code === item.error;
    }
    if (!matches) {
      differences.push(`${item.name}\n  binding: ${JSON.stringify(actual)}`);
    }
  }
  assert.deepEqual(differences, [], `${differences.length} of ${file.cases.length} cases differ`);
});

test("musicindex ADR 0075 R-VALUE-5: percentages matches each case", () => {
  assert.ok(percentageFile.percentages_cases.length > 0);
  for (const item of percentageFile.percentages_cases) {
    const actual = percentages(item.shares);
    assert.equal(actual.length, item.percentages.length, `${item.name}: musicindex ADR 0075 R-VALUE-5`);
    for (let index = 0; index < actual.length; index += 1) {
      const got = actual[index];
      const expected = item.percentages[index];
      if (got === null || expected === null) {
        assert.equal(got, expected, `${item.name}: musicindex ADR 0075 R-VALUE-5`);
      } else {
        assert.ok(Math.abs(got - expected) < 1e-9,
          `${item.name}: musicindex ADR 0075 R-VALUE-5: ${got} differs from ${expected}`);
      }
    }
  }
});

// amounts.json has no whole-sat values. The values are the values of
// value/tests/amounts.rs.
test("musicindex ADR 0114 R-AMOUNT-1 item 3: wholeSats rounds down to a full sat", () => {
  for (const [msat, sats] of [[0, 0], [999, 0], [1000, 1], [42750, 42], [812250, 812]]) {
    assert.equal(wholeSats(msat), sats);
  }
  assert.throws(() => wholeSats(-1), (error) => error.code === "input");
});
