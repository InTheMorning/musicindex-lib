# Search Task 007: The Window Groups Of Singles

This task moves the window groups of singles from HitIt into `musicindex-search`, with a JavaScript form for the website.
A window group holds two or more singles of one group key that are in one window of days.

The rule is musicindex ADR 0169 (`/home/citizen/build/musicindex/docs/adr/0169-one-rule-groups-the-singles-of-an-artist.md`).
The source is `window_groups` and `WindowLength` in `/home/citizen/build/HitIt/src/view_models/window_groups.rs`.
The owner is musicindex ADR 0169 R-SINGLES-1 to R-SINGLES-3. The code names this record.
Do not change HitIt or the website.

## Operator and orchestrator choices, 2026-12-25

- The function sorts the singles of each key by release date. Equal dates keep the list order.
- The close rule is the HitIt rule. It reads the order date, which is not always the release date.
- The date 0 is a date. A caller gives no date for "no date".
- The input has the resolved `ReleaseKind`, or none. The caller checks the medium.
- The website gets a module, because ADR 0049 rejects WebAssembly for it. There is no `wasm` export.
- The group key and the count of Library singles stay in the apps.

## Work

1. `search/src/window_groups.rs`, public in `lib.rs`:
   - `EXTRA_PAGE_CAP: usize = 5`: the most extra pages that a pager loads for one page request.
   - `WindowLength`, with `DEFAULT` (14), `MIN_DAYS` (1), `MAX_DAYS` (60), `from_days`, `days` and `Default`.
   - `WindowEntry<K>`: `group_key: Option<K>`, `kind: Option<ReleaseKind>`, `date: Option<i64>`,
     `order_date: Option<i64>`. The dates are Unix seconds. The position of an entry is its index in the slice.
   - `WindowOptions`: `length: WindowLength`, `newest_first: bool`, `list_end: bool`.
   - `WindowGroup`: `members: Vec<usize>` (newest first, the anchor is the first), `anchor_date`, `oldest_date`,
     `window_start` and `open: bool`, with a method `anchor()`.
   - `WindowItem`: `Plain(usize)` or `Group(WindowGroup)`.
   - `WindowGroups`: `items: Vec<WindowItem>` and `any_open: bool`.
   - `window_groups<K: Ord>(entries: &[WindowEntry<K>], options: WindowOptions) -> WindowGroups`.
2. The rule of `window_groups`:
   - A row is in a group only when `ReleaseKind::is_single` is true for its kind and it has a key and a release date.
     Each other row is plain.
   - The newest single of a key that is in no group is the anchor. The group takes each single of the key whose
     release date is at or after the anchor date minus the length. Then the rule starts again.
   - A group of one single is plain. A group comes at the place of its anchor. The other members give no item.
   - With `list_end`, each group is closed. Else, with `newest_first` = false, each group is open. Else a group is
     closed when an entry of any kind has an order date before `window_start`, or has no order date.
   - `any_open` is true when a group is open. A plain single does not count.
   - Use saturating subtraction. Read the order dates one time, not one time for each group.
3. `search/web/window-groups.mjs`: the same rule with no import. The style is `search/web/name-keys.mjs`.
   - It exports `EXTRA_PAGE_CAP`, `WINDOW_DAYS` (`{ default: 14, min: 1, max: 60 }`, frozen) and
     `windowGroups(entries, { days, newestFirst, listEnd })`. `days` is 14 when it is not given.
     `newestFirst` and `listEnd` are necessary. A value that is not a boolean throws a `TypeError`.
     A `days` value that is not an integer from 1 to 60 throws a `RangeError`.
   - An entry is `{ groupKey, kind, date, orderDate }`. `kind` is `'album'`, `'ep'`, `'single'` or null, as
     `releaseKind` of `query-text.mjs` gives it. `null` and `undefined` mean "none". The date 0 is a date. An empty key
     is a key.
   - The result is `{ items, anyOpen }`. An item is `{ position }` or
     `{ group: { members, anchorDate, oldestDate, windowStart, open } }`.
4. `search/cases/window-groups-cases.json`: the cases, with snake_case names. The Rust test, the module test, and the
   Swift and Kotlin tests read this file.
5. `ffi/src/search.rs`: `WindowGroupEntry` with a `String` key, `WindowGroupOptions` (`days: Option<u32>`,
   `newest_first`, `list_end`), `SinglesWindowGroup`, `WindowGroupItem`, `WindowGroupList`,
   `window_groups(entries, options) -> Option<WindowGroupList>` and `window_extra_page_cap() -> u32`.
   `None` for `days` gives the default. A `days` value out of range gives `None` as the result. Positions are `u32`.
   Use the exported kind enum when one exists. The binding has no rule of its own.
6. Tests: `search/tests/window_groups_cases.rs`, `search/tests/window_groups_module.test.mjs`, and the search tests in
   `ffi/tests/swift` and `ffi/tests/kotlin`. Add the module test to the job `search-module` in
   `.github/workflows/ci.yml`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Release kind | reuse | search/src/kind.rs | `is_single` decides what is a single. |
| Search binding | extend | ffi/src/search.rs | It has the other functions of the crate. |
| Window groups | new | search/src/window_groups.rs | Searched `search/`, `api/` and `publisher/`. The code is in HitIt and the website only. |

## Acceptance criteria (mechanical)

Each criterion is a case in the case file, so each form runs it. The range errors of `days` are a test of each form.

1. The days 20, 15, 8 and 1 with a length of 14 give one group of three and one plain row.
2. A single exactly one length before the anchor is in the group. A single one second older is not.
3. A list that is not newest first gives the same groups as the sorted list. The days 60 and 100 give two plain rows.
   The group is at the place of its anchor, also when the anchor is not the first member in the list.
4. Equal release dates keep the list order.
5. An album, an EP, a row with no kind, a row with no key and a row with no release date are plain. They do not split a group.
6. Two keys do not mix. One key can give two groups.
7. An old row, or a row with no order date, closes the window at each place in the list. An order date equal to
   `window_start` does not close it.
8. A release date that is not the order date: the order date closes the window, and the release date makes the group.
9. With `newest_first` = false, a group is open also when an old row exists. With `list_end`, each group is closed.
10. A plain single never makes `any_open` true. One open group and one closed group give `any_open` true.
11. The date 0 is a date. An empty list gives no item. A length of 7 and a length of 60 change the groups.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and
`deno test -A search/tests/window_groups_module.test.mjs`.
The main session runs the Swift and Kotlin checks and writes the README and `AGENTS.md`.
Use the skill `/home/citizen/.agents/skills/rust-dev/SKILL.md` for Rust.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Do not change `docs/tasks/episode-songs-task-002.md`. Put temporary files of more than 100 MB in `target/`, and delete
your temporary files at the end.
