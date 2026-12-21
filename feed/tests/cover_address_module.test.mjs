import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { DEFAULT_COVER_BASE, checkBase, coverAddress, coverKey } from "../web/cover-address.mjs";

const { cases } = JSON.parse(readFileSync(new URL("../cases/cover-address-cases.json", import.meta.url), "utf8"));
assert.ok(cases.length);

for (const { name, base, cover_url: coverUrl, side, address, error } of cases) {
  test(name, () => {
    if (error === "base") {
      assert.throws(() => coverAddress(base, coverUrl, side), { message: "Invalid cover base." });
    } else {
      assert.equal(coverKey(coverUrl), address.split("/").at(-2));
      assert.equal(coverAddress(base, coverUrl, side), address);
    }
  });
}

test("Default base", () => {
  assert.equal(DEFAULT_COVER_BASE, "https://musicindex.org/art");
});

test("Invalid sides", () => {
  for (const side of [0, 256, "192", undefined]) {
    assert.throws(() => coverAddress(DEFAULT_COVER_BASE, "", side), { message: "Invalid cover side." });
  }
});

const nodeCases = new URL("../../node/cases/node-cases.json", import.meta.url);
const { address_cases: addressCases } = JSON.parse(readFileSync(nodeCases, "utf8"));
assert.ok(addressCases.length);

for (const { text, base, error } of addressCases) {
  test(`Node base ${JSON.stringify(text)}`, () => {
    if (error) {
      assert.throws(() => checkBase(text), { code: error });
    } else {
      assert.equal(checkBase(text), base);
    }
  });
}
