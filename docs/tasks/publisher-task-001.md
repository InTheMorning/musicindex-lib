# Task 001: The Publisher Kind, The Artist Group And The Curator Row

Owner: musicindex ADR 0117 R-CORE-1 and R-CORE-5. The rules come from musicindex ADR 0057 R-SITE-15 and ADR 0067
items 79 and 80. They also come from ADR 0081 R-CURATOR-3, ADR 0097, ADR 0102 and ADR 0119 R-CURATOR-7 to
R-CURATOR-9. The orchestrator
session sent this task on 2026-12-05. Rainbrook phase 4 needs the subject through `musicindex-ffi`.

## Goal

Put one copy of the publisher logic in a crate, and export it to Swift and Kotlin.

- The kind of a publisher feed and its artist group: Stated, Inferred, and Artist names with no feed.
- The curator rows of the Playlists browse: one row for each curator, with the role label, the count words and the
  sort.
- The case file `publisher/cases/publisher-cases.json`. Each case names the record that owns its rule.

The website and HitIt keep their copies. Each one moves to the crate later, one subject at a time (R-CORE-6). The
orchestrator schedules that work.

## Crate Choice

The subject is in a new crate `musicindex-publisher` in `publisher/`. The crate `musicindex-search` is about the
query text, and this subject does not read the query text. The new crate uses the name order of `musicindex-search`
for the A to Z sort.

## The Comparison Of The Two Copies

Before the cases, this session compared the website (`search.html` of musicindex, `publisherKindFromRow`,
`publisherGroups` and `showPlaylistGroups`) with HitIt (`classify_index_artist`, `ArtistGroup::of_class` and
`PlaylistCurators`). The two copies gave different results for some inputs. The orchestrator selected the rule for
each difference on 2026-12-05 from the records:

- Operator choice (the orchestrator selected it): the name match gives the inferred artist (ADR 0057 R-ARTIST-1
  item 1.2, ADR 0067 items 79 and 80). The crate reads `first_named_count` only when the row does not give
  `confirmed_release_artists` (Stophammer ADR 0099 item 15). The records do not state this fallback. An empty list
  of release artists is a list, so it gives no match.
- Operator choice (the orchestrator selected it): a row with no `two_way_link_count` has no kind and no group. A
  count of 0 is an unverified link before the roles (ADR 0067 item 79).
- Operator choice (the orchestrator selected it): the playlist count applies only when the node states
  `playlist_links`.
- Operator choice (the orchestrator selected it): with Newest, a row with no date comes last in each direction
  (ADR 0119 R-CURATOR-9 item 3). The rows with a date sort by `newest_playlist_at`, newest first, then by the GUID.
- Operator choice (the orchestrator selected it): the rows of the route are the set of curator rows (R-CURATOR-7). A
  loaded playlist adds no row.
- Operator choice (the orchestrator selected it): A to Z sorts by the order key of `musicindex-search` (Stophammer
  ADR 0090 §2), then by the GUID.

The orchestrator accepted the four proposals of this session on 2026-12-05:

- Operator choice (the orchestrator selected it): each agreed role value and each link role is a `rel` value, with
  Unicode lowercase. A comma or white space separates the words (Stophammer ADR 0049, amended on 2026-10-01). Thus
  `" Artist label "`, `"label,artist"` and `"artist, label"` each give two roles.
- Operator choice (the orchestrator selected it): a curator row with no `two_way_playlist_link_count` has no count
  words. An unknown count does not show as 0.
- Operator choice (the orchestrator selected it): the first route row for a GUID gives the row. A blank GUID gives no
  row. The crate does not trim a GUID.
- Operator choice (the orchestrator selected it): the crate gives `newest_playlist_at` as a number, and the app
  formats the date.

## Files

- Read: `../musicindex/search.html` lines 4008 to 4195 and 5257 to 5320, `../HitIt/src/view_models/artists_everything.rs`,
  `../HitIt/src/view_models/artist_groups.rs`, `../HitIt/src/view_models/playlist_curators.rs`, the ADRs named in
  the owner line.
- Change: `Cargo.toml`, `Cargo.lock`, `publisher/` (new), `ffi/Cargo.toml`, `ffi/src/lib.rs`,
  `ffi/src/publisher.rs` (new), `ffi/tests/swift/publisher/main.swift` (new), `ffi/tests/swift/run.sh`,
  `.github/workflows/ci.yml`, `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Name order key | reuse | search/src/name_order.rs | The A to Z sort of the curator rows uses `order_key`. |
| Role words and role label | new | publisher/src/roles.rs | Searched search/src, value/src, ffi/src and wasm/src of musicindex-lib: no role word code. The website and HitIt copies stay in the apps until R-CORE-6. |
| Name match of a credit | new | publisher/src/names.rs | Searched search/src/name_order.rs and value/src: `sort_key` keeps the punctuation. The match form removes it, so the two keys are different rules. |
| Publisher kind and artist group | new | publisher/src/kind.rs | Searched each crate of musicindex-lib: no link fact code. |
| Curator rows | new | publisher/src/curators.rs | Searched each crate of musicindex-lib: no curator code. |
| Swift and Kotlin binding | extend | ffi/src/lib.rs | Adds the module `publisher`. |
| Swift case runner | extend | ffi/tests/swift/run.sh | Adds the run of `publisher/main.swift`. |

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-publisher` and `ffi/tests/swift/run.sh`:

1. The crate gives each case of `publisher/cases/publisher-cases.json`: 11 name cases, 23 kind cases, 12 curator
   cases and 2 role label cases.
2. The Swift binding gives the same 48 cases.
3. Each case names an owner. The crate test fails on a case with no owner. A changed expected value makes the crate
   test fail (this session changed one label on 2026-12-05, and the test failed).

Mechanical, done one time with a script on 2026-12-05:

4. The website functions `creditMatch`, `publisherKindFromRow`, `knownRoles` and `roleLabel` give the expected value
   of each name, kind and role label case, except two. Those two are the `first_named_count` fallback and the role
   value with two words. The comma cases were added after this check, and the website does not split an agreed
   role value. The curator cases follow the HitIt sort, so the website copy gives a different result for
   the reversed Newest case.

Open: `musicindex-wasm` does not export the subject. The website moves to the crate later (R-CORE-6). The Kotlin
binding has no case run.

Visual: none. Each app owns the visual checks.
