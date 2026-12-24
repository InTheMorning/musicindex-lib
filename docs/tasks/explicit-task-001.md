# Explicit Task 001: The Catalog Lists Hide The Explicit Items

This task adds the setting for explicit items to the catalog lists of the crate `api`, and it gives each row its mark.

The owner is musicindex ADR 0164, R-EXPLICIT-1 to R-EXPLICIT-5
(`/home/citizen/build/musicindex/docs/adr/0164-the-phone-apps-hide-explicit-items-by-default.md`). Read it first.
Stophammer ADR 0135 §3 and §4 own the API part. Start after the commit of language task 005.
Tasks 002 (the pages and the Library marks) and 003 (the report) are separate. Do not do their work here.

## The API contract

`stophammer` confirmed these points on 2026-12-24 (Stophammer commit `9d6c54e`). No node release has them.

- `explicit`, boolean: `ArtistTrackItem`, `LiveItemListResponse`, `LiveItemResponse`, `TrackSummary`.
- `explicit`, boolean or null: `SearchResponseItem`.
- `remote_explicit`, boolean or null: `FeedRemoteItemResponse`, `PublisherResponse`.
- `explicit` of `FeedResponse`, `TrackResponse` and `PlaylistPublisherRow` exists now and is always present. The rows
  from these types use it. A followed curator is a Library row, so it always shows, and it gets the mark.
- `declared_explicit`, boolean: `FeedResponse`, `TrackResponse`. The crate does not read it (R-EXPLICIT-1 item 6).
- The parameter is `not_explicit=true`. The capabilities name it `not_explicit` in `search_filters` and `list_filters`.
- `feeds/recent` and `feeds/by-name` take the parameter with each `medium`. For a medium that has no entry in the
  capabilities, such as `all`, the `feed` entry tells if the node takes it. This applies to `not_explicit` only.

## Work

1. `api/openapi/openapi.json`: add the fields of the contract by hand, with a description. Put them in `required`, as
   the node will. In `api-codegen/src/lib.rs`, add them to `allow_older_responses`, because an earlier node does not
   send them. Generate `api/src/generated.rs`.
2. `ListFilter` in `api/src/list_filter.rs` gets `show_explicit: bool`, with the default `false`. A list with no
   `ListFilter` also hides the explicit items.
3. One function in `api/src/list_filter.rs` tells if a request sends `not_explicit=true`: the setting is off, and the
   capabilities name the field for the route and the row type. `list_filter_params`, `optional_params` and the search
   URL use it. An empty saved filter also sends the parameter. The parameter does not change `FilterState`, does not
   count as one of the 10 exclusions, and does not start a search.
4. With the setting off, each list removes each row whose `explicit` is `true`: Search (each scope, "All" and the
   publishers), recent feeds, artist browse, the name suggestions, recent tracks and the Live tab. A removed row gives
   no count, no cover and no text. An absent or null flag is unknown, and the row stays.
5. When a list removes each row of a page and the page has a cursor, the list reads the next page, one time for each
   cursor. `automatic` in `api/src/recent_tracks.rs` is the example. Put the shared part in one place.
6. Each row gets `is_explicit: bool`. It is `false` for an unknown row (R-EXPLICIT-5 item 3).
7. Each list view gets `explicit_unknown: bool` (R-EXPLICIT-4 item 4). It is `false` with the setting on. With the
   setting off, it is `true` in these conditions:
   - A row that shows has an absent or null flag. The parameter in the request does not change this.
   - The list shows a row of `ArtistNameRow`, and the request did not send the parameter. The API gives no flag for
     this type, so the parameter is the only filter.
8. `api/src/library/remote.rs`: the reads of the saved rows and `followed.rs` always show each item and never send the
   parameter (R-EXPLICIT-3 item 3). The public playlists hide the explicit rows. When the first read also gives the
   public playlists, the crate removes the rows and sends no second request. The filtered read sends the parameter.
   The toggle of the public playlists does not change this rule (R-EXPLICIT-2 item 3).
9. A change of `show_explicit` is a change of `ListFilter`. Each open list starts again from the first page and
   ignores an old response, as with the saved filter. In the Library, only the public playlists start again.
10. `ffi`: `ListFilter.show_explicit` with no default, `is_explicit` on each row and `explicit_unknown` on each view.
    Correct the Swift and Kotlin runners.

Keep the rule of R-EXPLICIT-1 in one function that more than one list uses. If a rule of the record does not permit an
item, stop and report it. If a row has a source of the flag that this task does not name, use the field `explicit` of
its response type, continue, and name the row in the report.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Filter parameters of a request | extend | api/src/list_filter.rs | It gets the setting and the parameter. |
| Capability fields | reuse | search/src/saved_filter.rs | `FilterFields` holds each field name of the node. |
| Older response fields | extend | api-codegen/src/lib.rs | `allow_older_responses` makes a field optional. |
| Read of the next page after an empty page | extend | api/src/recent_tracks.rs | The other lists need the same rule. |

## Acceptance criteria (mechanical)

Criteria 2 to 7 are cases in the case files of `api/cases/`, so Swift and Kotlin also run them.

1. A response of an earlier node with none of the new fields parses for each changed type.
2. With the setting off, no view of a catalog list has a row with the flag. This includes a case for each list of
   item 4 and for the public playlists.
3. The request has `not_explicit=true` only when the setting is off and the capabilities name it for the route and the
   row type. A case has `medium=all`. A case has an empty saved filter.
4. A list of rows with no flag keeps each row, gives no mark and gives `explicit_unknown`. A search row with a null flag
   also gives it when the request has the parameter. An artist name list with the parameter does not give it.
5. With the setting on, each row shows, a row with the flag has `is_explicit`, and no request has the parameter.
6. A change of the setting removes the rows and the cursor of each list. A response to the previous request has no
   effect.
7. The saved rows, the followed feeds and "New" of the Library are the same with each value of the setting.
8. A page with only explicit rows and a cursor starts one request for the next page.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.
