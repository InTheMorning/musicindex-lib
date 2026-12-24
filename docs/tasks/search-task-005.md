# Search Task 005: The Saved Filter Does Not Apply To The Library

This task deletes the function that applies the saved filter to the Library rows.

The owner is musicindex ADR 0128 R-QUERY-25 item 7
(`/home/citizen/build/musicindex/docs/adr/0128-one-saved-filter-applies-to-each-catalog-request.md`).
The Library always shows each saved item, with no note about the saved filter. R-QUERY-27 is removed.

## Start condition

The apps `rainbrook` and `rainbrook-android` stopped each call of the parts below, or they change the calls when they
move the pin. `hitit` has no call. The main session examines this condition.

## Delete

1. `search/src/saved_filter.rs`: `library_missing` and `keeps_library_row`. Also delete each private part of
   `library_match.rs`, the terms that `SavedFilter` stores, and each `pub(crate)` that only these functions use.
2. `api/src/library/mod.rs`: the event `SavedFilter`, the field `saved_text` and their match arms.
3. `api/src/library/lists.rs`: `kept_episodes`, each `SavedFilter` parameter, the set `kept`, and the view fields
   `missing` and `search_missing`. Correct the doc comments of `field_names` and `show_episodes`.
4. `ffi/src/search.rs`: `library_filter` and `LibraryFilterResult`. Also delete `feed_host`, `kind`, `release_date`
   and `duration_secs` of `LibraryItem` and `SearchLibraryItem`, because no function reads them now,
   and the binding type `ReleaseKind`. `ffi/src/library.rs`: the same event and fields.
5. `search/cases/saved-filter-cases.json`: `library_cases`, and `items` if no other case reads it. Delete the test code
   for them in Rust, Swift and Kotlin.
6. `api/cases/library-*-cases.json`: the cases that prove the saved filter, the key `saved_filter`, the event
   `saved_filter`, and the two view fields. Keep a case that proves a different rule, without its saved filter.
7. Each comment and each `owner` text that names R-QUERY-27. Do not change the old task files.

## Keep

- `library_match`, the typed Library search, `host:` in that search (ADR 0062 R-QUERY-16), `is:`, `playlist:` and
  `has:`.
- The event `Filter` of the Library and the filter in `library/remote.rs` and `library/followed.rs`. They are for
  catalog requests.
- The unit test `membership_calls_equal_the_view_with_an_active_filter_and_search`. Keep its search part, and
  give it a name without the filter.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library match | reuse | search/src/library_match.rs | The typed search does not change. |

## Acceptance criteria (mechanical)

1. A test proves that the Library view gives the same releases, tracks, episodes and search rows before and after
   the event `Filter` with a filter that has terms (R-QUERY-25 item 7).
2. `keeps_library_row`, `library_missing`, `library_filter` and `search_missing` are not in the source or the cases.
3. Each other case file passes with the same rows as before.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.
