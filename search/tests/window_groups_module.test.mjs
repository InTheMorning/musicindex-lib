import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import { EXTRA_PAGE_CAP, WINDOW_DAYS, windowGroups } from '../web/window-groups.mjs';

const file = JSON.parse(readFileSync(new URL('../cases/window-groups-cases.json', import.meta.url), 'utf8'));

test('the module gives each window group', () => {
  assert.equal(EXTRA_PAGE_CAP, file.extra_page_cap);
  assert.ok(file.cases.length > 0);
  for (const { name, entries, options, expected } of file.cases) {
    const rows = entries.map(({ group_key: groupKey, kind, date, order_date: orderDate }) =>
      ({ groupKey, kind, date, orderDate }));
    const { days, newest_first: newestFirst, list_end: listEnd } = options;
    if (expected === null) {
      assert.throws(() => windowGroups(rows, { days, newestFirst, listEnd }), RangeError, name);
      continue;
    }
    const items = expected.items.map(({ group, position }) => {
      if (!group) return { position };
      const { members, anchor_date: anchorDate, oldest_date: oldestDate, window_start: windowStart, open } = group;
      return { group: { members, anchorDate, oldestDate, windowStart, open } };
    });
    assert.deepEqual(windowGroups(rows, { days, newestFirst, listEnd }), { items, anyOpen: expected.any_open }, name);
  }
});

test('the module checks the options', () => {
  assert.deepEqual(WINDOW_DAYS, { default: 14, min: 1, max: 60 });
  assert.ok(Object.isFrozen(WINDOW_DAYS));
  for (const days of [-1, 7.5, '14', null, NaN, Infinity]) {
    assert.throws(() => windowGroups([], { days, newestFirst: true, listEnd: false }), RangeError);
  }
  for (const value of [undefined, null, 0, 'false']) {
    assert.throws(() => windowGroups([], { newestFirst: value, listEnd: false }), TypeError);
    assert.throws(() => windowGroups([], { newestFirst: true, listEnd: value }), TypeError);
  }
});

test('the module treats missing entry properties as absent values', () => {
  const rows = [
    { groupKey: 'a', kind: 'single', date: 1, orderDate: 1 },
    { groupKey: 'a', kind: 'single', date: 0, orderDate: 0 },
    { kind: 'single', date: 1, orderDate: 1 },
    { groupKey: 'a', date: 1, orderDate: 1 },
    { groupKey: 'a', kind: 'single', orderDate: 1 },
    { groupKey: 'a', kind: 'album', date: 1 },
  ];
  assert.deepEqual(windowGroups(rows, { newestFirst: true, listEnd: false }), {
    items: [
      { group: { members: [0, 1], anchorDate: 1, oldestDate: 0, windowStart: 1 - 14 * 86_400, open: false } },
      { position: 2 }, { position: 3 }, { position: 4 }, { position: 5 },
    ],
    anyOpen: false,
  });
});
