// The crate and the browser module use the same test data (musicindex ADR 0117 R-CORE-5).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import { compareKeys, foldMatchText, headingLetter, orderKey, sortKey } from '../web/name-keys.mjs';

const readCases = (file) => JSON.parse(readFileSync(new URL(file, import.meta.url), 'utf8'));
const {
  fold_match_cases: foldMatchCases,
  heading_cases: headingCases,
  sequence_cases: sequenceCases,
} = readCases('../cases/name-keys-cases.json');
const { vectors } = readCases('../cases/order-key-vectors.json');

test('the module gives each key of Stophammer ADR 0090', () => {
  assert.ok(vectors.length > 0);
  for (const { note, input, sort_key: sort, order_key: order } of vectors) {
    assert.equal(sortKey(input), sort, note);
    assert.equal(orderKey(input), order, note);
  }
});

test('the module gives each match fold', () => {
  assert.ok(foldMatchCases.length > 0);
  for (const { name, text, expected } of foldMatchCases) {
    assert.equal(foldMatchText(text), expected, name);
  }
});

test('the module gives each heading', () => {
  assert.ok(headingCases.length > 0);
  for (const { name, text, expected } of headingCases) {
    assert.equal(headingLetter(orderKey(text)), expected, name);
  }
});

test('the module gives each sequence', () => {
  assert.ok(sequenceCases.length > 0);
  for (const { name, names, expected } of sequenceCases) {
    const sorted = [...names].sort((a, b) => compareKeys(orderKey(a), orderKey(b)) || compareKeys(a, b));
    assert.deepEqual(sorted, expected, name);
  }
});

test('compareKeys gives -1, 0 or 1', () => {
  assert.equal(compareKeys('\ue000', '😌'), -1);
  assert.equal(compareKeys('😌', '😌'), 0);
  assert.equal(compareKeys('😌', '\ue000'), 1);
  assert.equal(compareKeys('a', 'ab'), -1);
  assert.equal(compareKeys('ab', 'a'), 1);
});
