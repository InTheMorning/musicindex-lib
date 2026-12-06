# Task 002: The Artist Row Of A Release

Owner: musicindex ADR 0057 R-ARTIST-2 (musicindex d8b54c8), with ADR 0117 R-CORE-1 and R-CORE-5. The rules come
from musicindex ADR 0067 items 79 to 84, 93 and 101, and from Stophammer ADR 0070 §4. Rainbrook asked for the
subject (Rainbrook ADR 0044 item 5). The orchestrator session sent the answers on 2026-12-06.

## Goal

Give the artist row of a release from its artist text and its `music_to_publisher` rows. The result is one of
these values:

- The artist pages of the release, by feed GUID. An artist page is a stated or an inferred artist page (ADR 0067
  items 79 to 84). No artist is the main artist (R-ARTIST-2 items 1 and 2).
- The name level: the sort key of the artist text and the text (Stophammer ADR 0070 §4, ADR 0067 item 101).
- No artist row. The app gives its own words.

The credit text does not change. The website header link keeps its rule of exactly one page (R-ARTIST-2 item 5).
The website and HitIt keep their copies until R-CORE-6.

## The Comparison Of The Two Copies

This session compared the website (`search.html` of musicindex, `albumPublisherRoles`, `albumPublishers` and
`albumNameLevel`) with HitIt (`select_artist_feed` in `src/view_models/named_feeds.rs`). The two copies gave
different results for seven of nine items. The rule for each item, on 2026-12-06:

- Operator choice (by the operator, on 2026-12-06): item 1. The crate gives each artist page, in the sequence of the
  RSS rows (R-ARTIST-2 items 1 to 3). A stated and an inferred artist page are both artist pages.
- Operator choice (the orchestrator selected it): item 2. A two-way row with no agreed role and no name match gives
  no artist page.
- Item 3: the two copies give the same result. A two-way row with no agreed role and a name match is an inferred
  artist page (ADR 0067 items 79 and 80).
- Item 4: the two copies give the same result. A label row with the agreement `both` gives the name level (ADR 0067
  item 101, Stophammer ADR 0070 §4).
- Operator choice (the orchestrator selected it): item 5. An indexed one-way row gives no artist page, and it stops
  the name level (ADR 0067 item 101, Stophammer ADR 0070 §4).
- Operator choice (the orchestrator selected it): item 6. A `placeholder` artist text gives no name and no name
  match. The result is an artist page only when a stated artist row exists. Else the result is no artist row.
- Operator choice (the orchestrator selected it): item 7. No artist text and no row give no artist row.
- Operator choice (the orchestrator selected it): item 8. The crate reads each `music_to_publisher` row, with no
  `music_names_publisher` filter (ADR 0067 item 93).
- Operator choice (the orchestrator selected it): item 9. The crate reads the agreed roles from `publisher_rel` and
  `music_rel` with the `rel` set of task 001 (ADR 0067 item 83). It uses `role_agreement` when the row gives it.

## Files

- Read: `../musicindex/search.html` (`albumPublisherRoles`, `albumPublishers`, `nameKey`, `albumNameLevel`),
  `../HitIt/src/view_models/named_feeds.rs`, `../HitIt/src/view_models/artist_identity.rs`, the records named in the
  owner line.
- Change: `publisher/src/release_artist.rs` (new), `publisher/src/lib.rs`, `publisher/tests/publisher_cases.rs`,
  `publisher/cases/publisher-cases.json`, `ffi/src/publisher.rs`, `ffi/tests/swift/publisher/main.swift`,
  `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Name sort key | reuse | search/src/name_order.rs | `sort_key` gives the key of the name level (Stophammer ADR 0070 §1). |
| Name match of a credit | reuse | publisher/src/names.rs | `credit_match` and `publisher_names` give the inferred artist page. |
| Role words | reuse | publisher/src/roles.rs | `rel_set` reads the agreed roles. |
| Artist row of a release | new | publisher/src/release_artist.rs | Searched publisher/src, search/src, value/src and ffi/src of musicindex-lib: no code reads the rows of a release. `kind.rs` reads the aggregate row of a publisher feed, which is a different input. |
| Swift and Kotlin binding | extend | ffi/src/publisher.rs | Adds `release_artist_row`. |
| Swift case runner | extend | ffi/tests/swift/publisher/main.swift | Adds the `release_artists` section. |

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-publisher` and `ffi/tests/swift/run.sh`:

1. The crate gives each of the 18 `release_artists` cases of `publisher/cases/publisher-cases.json`. Each of the
   nine items has one or more cases, and each case names R-ARTIST-2 or the record of its item in `owner`.
2. One case has a stated and an inferred artist page, and the crate gives the two GUIDs.
3. The Swift binding gives the same 66 cases of the file.
4. The ffi doc comment of `release_artist_row` names R-ARTIST-2.

Open: the website functions did not run against the `release_artists` cases. `musicindex-wasm` does not export the
subject. The Kotlin binding has no case run.

Visual: none. Each app owns the visual checks.
