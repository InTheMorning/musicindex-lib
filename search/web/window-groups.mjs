// musicindex ADR 0169 R-SINGLES-1 to R-SINGLES-3 own the window groups of singles.
// An app keeps a copy of this module with the same bytes.
// The tests use cases/window-groups-cases.json.

export const EXTRA_PAGE_CAP = 5;
export const WINDOW_DAYS = Object.freeze({ default: 14, min: 1, max: 60 });
const SECONDS_PER_DAY = 86_400;

// Groups the singles by key and date. An entry is { groupKey, kind, date, orderDate }. The dates are Unix seconds as safe
// integers.
// The date of an index release is newest_item_at, not release_date (R-SINGLES-1 item 5). A value of 0 is a date.
export function windowGroups(entries, { days = WINDOW_DAYS.default, newestFirst, listEnd }) {
  if (typeof newestFirst !== 'boolean' || typeof listEnd !== 'boolean') {
    throw new TypeError('newestFirst and listEnd must be booleans.');
  }
  if (!Number.isInteger(days) || days < WINDOW_DAYS.min || days > WINDOW_DAYS.max) {
    throw new RangeError('The window length must be an integer from 1 to 60 days.');
  }

  const byKey = new Map();
  let oldestOrderDate = Infinity;
  const items = entries.map(({ groupKey, kind, date, orderDate }, position) => {
    oldestOrderDate = Math.min(oldestOrderDate, orderDate ?? -Infinity);
    if (kind === 'single' && groupKey != null && date != null) {
      if (!byKey.has(groupKey)) byKey.set(groupKey, []);
      byKey.get(groupKey).push({ date, position });
    }
    return { position };
  });

  let anyOpen = false;
  const lengthSeconds = days * SECONDS_PER_DAY;
  for (const dated of byKey.values()) {
    dated.sort((a, b) => b.date - a.date || a.position - b.position);
    let start = 0;
    while (start < dated.length) {
      const { date: anchorDate, position: anchor } = dated[start];
      const windowStart = anchorDate - lengthSeconds;
      let end = start + 1;
      while (end < dated.length && dated[end].date >= windowStart) end += 1;

      if (end - start >= 2) {
        const members = [anchor];
        for (let index = start + 1; index < end; index += 1) {
          const { position } = dated[index];
          members.push(position);
          items[position] = null;
        }
        const oldestDate = dated[end - 1].date;
        const open = !listEnd && (!newestFirst || oldestOrderDate >= windowStart);
        anyOpen ||= open;
        items[anchor] = { group: { members, anchorDate, oldestDate, windowStart, open } };
      }
      start = end;
    }
  }
  return { items: items.filter((item) => item !== null), anyOpen };
}
