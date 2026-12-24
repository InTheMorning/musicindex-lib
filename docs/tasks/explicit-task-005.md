# Explicit Task 005: The Flag Of The Artist Rows And The Playlist Publisher

This task uses two new fields of Stophammer `f1b8298`. The owner is musicindex ADR 0164, R-EXPLICIT-1 to R-EXPLICIT-5
(`/home/citizen/build/musicindex/docs/adr/0164-the-phone-apps-hide-explicit-items-by-default.md`). Stophammer ADR 0135
§3 item 3 owns the fields. The orchestrator session sent the task on 2026-12-24.

## The API contract

- `ArtistNameRow.explicit`, boolean or null. A `publisher` row gives the flag of its feed. A `name` row gives null.
- `ConfirmedPublisher.explicit` and `UnconfirmedPublisher.explicit`, boolean or null. They give the flag of the
  publisher feed. The value is null when the node does not hold the feed.
- An earlier node sends none of the three fields.

## Work

`api/openapi/openapi.json` and `STOPHAMMER_REVISION` already have the values of `f1b8298`.

1. `api-codegen/src/lib.rs`: add the three fields to `allow_older_responses`. Run
   `cargo run -p musicindex-api-codegen`.
2. `api/src/artist_names.rs`: with the setting off, remove each artist row with the flag. When this removes each row of
   a page, read the next page, as the release titles do. `is_explicit` of the row uses the flag.
3. `explicit_unknown` of the artist names is `true` only when a visible row has no flag. The setting must also be off,
   and the request must not send `not_explicit`. The other sources of the list do not change.
4. `api/src/artist_browse.rs`: the rows of `/v1/artist-names` use the flag for the mark and for the hide rule. When the
   hide rule removes each row of a page and the page has a cursor, the list reads the next page. An empty page of
   `/v1/artist-names` with no removed row keeps its current behavior. `publisher_name_row` gives the flag of its feed.
   The list records the ID of each row before the hide rule. A page with no new ID stops the automatic read (API task
   021).
   Remove the separate `explicit` value of `BrowseRow` if the field of `ArtistNameRow` replaces it.
5. `api/src/recent_feeds.rs`: `PublisherLink` gets `is_explicit: bool`. With the setting off, the view of a row gives
   `None` for a `confirmed_publisher` or an `unconfirmed_publisher` with the flag. The row itself stays, because the
   flag of the playlist decides about the row (R-EXPLICIT-1 item 2). A null flag keeps the link with no mark.
   `explicit_unknown` does not change.
6. `ffi/src/api.rs`: `PublisherLink.is_explicit` with a doc comment and no default. Correct the Swift and Kotlin
   runners in `ffi/tests/`.

The Library does not change. Its rows always show (R-EXPLICIT-3 item 3), and `api/src/library/` reads the generated
types. Use `is_explicit` and `retain_visible` of `api/src/list_filter.rs`. Do not write a second rule.

## Session Choice, Open For The Operator

- With the setting off, a playlist with an explicit publisher shows, but the row does not give the publisher. ADR 0164
  has no words about this combination.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Explicit rule and row removal | reuse | api/src/list_filter.rs | Each list uses the same two functions. |
| Read of the next page | reuse | api/src/request.rs | `continue_if` reads each cursor one time. |
| Older response fields | extend | api-codegen/src/lib.rs | An earlier node does not send the fields. |
| Publisher link | extend | api/src/recent_feeds.rs | It gets the mark. |

## Acceptance criteria (mechanical)

Add cases to `artist-names-cases.json`, `artist-browse-cases.json` and `recent-feeds-cases.json` in `api/cases/`. Swift
and Kotlin also run them.

1. Setting off: an artist row with the flag does not show in the names list or in the two browse groups. Rows with
   `false`, null and no field show with no mark.
2. Setting on: the same rows show, and only the row with the flag has `is_explicit`.
3. A page of `/v1/artist-names` can have only removed rows and a cursor. The list then starts one request for the next
   page. This applies to the names list and the browse list.
4. `explicit_unknown` of the names list is `false` when each row has a flag. It is `true` when a row has no flag and
   the request has no `not_explicit`.
5. Setting off: a playlist row with an explicit confirmed or unconfirmed publisher shows with no publisher link. A null
   flag keeps the link. Setting on: the link shows with `is_explicit`.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`, and delete your temporary files.
