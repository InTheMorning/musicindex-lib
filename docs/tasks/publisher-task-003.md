# Task 003: The Credit Line And The Type Word Of A Row

Owner: musicindex ADR 0122 R-CLIENT-2 items 4 and 5, R-CLIENT-3 and R-CLIENT-4 (musicindex d216962). Also: ADR
0117 R-CORE-1 and R-CORE-5, and ADR 0121 R-IO-3. The source is the brief
`research_notes/client-apps/row-rules-scope-brief.md` at musicindex-research commit 17ee1b4, step 2.

## Goal

Add three functions to `musicindex-publisher`, and export them in `musicindex-ffi`:

- `track_credit_line`: the track artist, else "Unknown artist". The release artist is not a replacement.
- `release_credit_line`: the release artist, else "Unknown artist" for an empty artist or the source `placeholder`.
- `search_row_type_word`: the type word and the dot of a search row. The word comes from the item, not from the
  search scope. A publisher row reads the kind of `publisher_kind`.

Each credit line tells the app if its text is a fallback, because the app shows a fallback in its muted color.

## Files

- Read: `search.html` of musicindex at 026782b (`resultLines`, `artistText`, `releaseKind`, `publisherKindFromRow`
  and `publisherRowKind`), and `Rainbrook/Core/BrowserSearch.swift` and
  `Tests/RainbrookCoreTests/BrowserSearchTests.swift` of Rainbrook at 979d8f0.
- Change: `publisher/src/row_text.rs` (new), `publisher/src/lib.rs`, `publisher/Cargo.toml` (only the
  description), `publisher/cases/publisher-cases.json`, `publisher/tests/publisher_cases.rs`, `ffi/src/publisher.rs`,
  `ffi/tests/swift/publisher/main.swift`, `ffi/tests/kotlin/publisher/PublisherCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Publisher kind | reuse | publisher/src/kind.rs | `publisher_kind` gives the kind of a publisher row. |
| Role label | reuse | publisher/src/roles.rs | `role_label` gives the first role, and `screen_word` gives its word. |
| Release kind | reuse | search/src/kind.rs | `ReleaseKind::resolve` and `label` give the kind word of a music feed. |
| Case file | extend | publisher/cases/publisher-cases.json | Three new sections. The subject keeps one case file. |
| Case file test | extend | publisher/tests/publisher_cases.rs | One test for each new section. |
| Publisher binding module | extend | ffi/src/publisher.rs | The three functions and their records. |
| Swift case runner | extend | ffi/tests/swift/publisher/main.swift | It runs the new sections. |
| Kotlin case runner | extend | ffi/tests/kotlin/publisher/PublisherCases.kt | It runs the new sections. |
| Row text module | new | publisher/src/row_text.rs | Searched publisher/src, search/src and ffi/src. No crate gives a credit line or a search row type word. |

## Rules

- The cases come from the site rules and from the Rainbrook search tests. Where the two sources do not agree,
  ADR 0122 decides. Each case has `name`, `owner` and `source`.
- No function of the crate or the binding has a path to a panic from an input that the app can give (R-IO-3).

## Where The Site, Rainbrook And ADR 0122 Do Not Agree

- An inferred artist: the site shows "Inferred artist". ADR 0122 R-CLIENT-4 item 3 and ADR 0102 R-WORD-3 item 3 keep
  the word "Artist" with a hollow dot. The crate gives "Artist" with a hollow dot.
- A publisher feed with no confirmed link: the site shows "Unverified link". ADR 0102 R-WORD-3 item 5 gives "Feed"
  with a hollow dot to each other feed with no role. The crate gives "Feed".
- A music feed with no stated kind and no count: Rainbrook shows "Release". ADR 0080 R-WORD-1 items 2 and 7 give no
  type word. The crate gives no word, as the visible row of the site.

## The Rainbrook Results That Change

- `testScopesAndRoleCountsUseOnePage`: the last four type words are "Artist", "Label", "Curator" and "Feed". The
  publisher hits of the test have no `two_way_link_count`, so `publisher_kind` gives no kind and each word is "Feed"
  with a hollow dot. With the link facts of Stophammer ADR 0076 §3, the words stay the same.
- `testEmptyRolePageWithMoreHasNoCount`: the type word "Curator" becomes "Feed" with no link facts, and stays
  "Curator" with them.
- `testListSortsAndReleaseTypeWords`: "Playlist" does not change. `ReleaseTypeWord` gives "Release" for `unknown` and
  for no kind. The crate gives no word when the row also has no count, "Single" for one track and "Album" for each
  other count. A stated kind is read with no case, so "ALBUM" gives "Album" and not "Release".
- A feed with a medium that is not music, for example `podcast`, has no type word. Rainbrook gives the word of its
  stated kind.
- No Rainbrook test covers these changes of the credit line:
  - A track with no track artist shows "Unknown artist", not the release artist.
  - A release with no release artist, or with the source `placeholder`, shows "Unknown artist".

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-publisher`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh` and
the gate of `project-baseline`:

1. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in the
   workspace.
2. The sections `track_credit_lines`, `release_credit_lines` and `search_row_type_words` exist. The Rust test, the
   Swift runner and the Kotlin runner run each case of the three sections. The two scripts exit with status 0.
3. When one expected value in each new section changes, the Rust test and the two runners fail. The main session does
   this check.

Visual: none in this repository. ADR 0122 gives the visual checks of Rainbrook.

Operator choice (the session selected it, open for the operator): a text of white space is not empty, as on the
site. A track artist of one space is the credit line, with no fallback.

## Open Points

- The site and Rainbrook keep their own copies until each one calls the functions (ADR 0122 R-CLIENT-2 item 2).
