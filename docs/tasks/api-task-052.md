# API Task 052: A Stored Podcast Record Keeps The Word "Show" After A Load

Owner: musicindex ADR 0149 R-PODSEARCH-5 item 1 and R-PODSEARCH-1 item 5
(`~/build/musicindex/docs/adr/0149-the-phone-search-finds-podcasts.md`). The type words are musicindex ADR 0122
R-CLIENT-2.

Source: a message from the orchestrator session on 2026-12-19, from a walk on the Android emulator. The operator
adds the show "Mutton, Mead & Music" from Search > Podcasts. `library.json` has `"group": "podcast"`,
`"typeWord": "Show"` and `"releaseKind": "unknown"`. After a restart of the app, the type word is "Album".

Cause: the `LibraryModel` load calls `with_type_words_again`. That function called `type_word`, and `type_word`
gave `release_type_word(Some("music"), kind, count)` when the record has a kind or a count. It did not read the
group. The load then saved the incorrect word.

Status: done.

## Files

- Read: `api/src/library/mod.rs`, `api/src/station.rs`, `api/src/feed_page.rs`.
- Change: `api/src/library/mod.rs`, `api/src/station.rs`, `api/src/feed_page.rs`,
  `api/cases/stored-group-cases.json`, `api/tests/stored_group_cases.rs`, `ffi/tests/swift/api/main.swift`,
  `ffi/tests/kotlin/api/ApiCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Type word of a release | reuse | publisher/src/row_text.rs | `release_type_word` gives "Show" for a medium that is not music. The page add uses it. |
| Medium group | extend | api/src/station.rs | `MediumGroup::medium` gives the medium value `music` or `podcast`. The feed page used a private copy of this match. |
| Stored type word | extend | api/src/library/mod.rs | `type_word` takes the group of the record. |
| Stored group cases | extend | api/cases/stored-group-cases.json | A Library case can have the expected `type_word` after a load. |

## Design

1. `MediumGroup::medium(self)` gives `"music"` or `"podcast"`. `FeedPage` uses it, and its own match is deleted.
2. `library::type_word` gets the first parameter `group: MediumGroup` and gives `Some(group.medium())` to
   `release_type_word`. Thus the load gives the same word as the page add.
3. `with_type_words_again` gives the group of each release and each track.
4. A stored podcast record with the incorrect word "Album" gets "Show" again at the next load, and the load saves
   the file.

## Case File

`api/cases/stored-group-cases.json`, section `library`, with the optional key `type_word`: the type word of the
record after a `LibraryModel` load. New cases:

1. A podcast release with the kind `unknown` and a track count keeps "Show".
2. A podcast release with the word "Album" gets "Show" again.
3. A podcast single track with the kind `unknown` and a track count keeps "Show".
4. A music release with the kind `unknown` and a track count gets "Album".

## Acceptance Criteria

Mechanical:

1. The Rust test `stored_library_groups` passes each case. Without the change in step 2, case 1 fails with "Album".
2. The Swift and Kotlin api runners compare the type word of each case with `type_word`, and pass.
3. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: the apps show "Show" for a Library show after a restart. That check is on a device.

## Findings

The search of 2026-12-19 found no other call of `release_type_word` with the medium `music` for a stored or queued
record. The other calls are the page (`api/src/feed_page.rs`, the route group), the search rows
(`api/src/search_list.rs`, the medium of the search item) and a private feed (`api/src/library/private_feed.rs`,
the medium of the feed). `api/src/search_list.rs` gives the credit line of a music search row with the medium
`music`. That row is from a search, not from a record.

## Changes For The Apps At The Pin

- No binding change. The binding type words come from the crate load.
- A file that a version with the fault saved has "Album" for a podcast record. The next load corrects it and gives a
  `SaveLibrary` effect.
