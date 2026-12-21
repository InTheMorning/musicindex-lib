# API Task 078: The Agreed Role Filter And The Row Covers Of Stophammer 51fc77f

Owner: musicindex ADR 0158 R-AGREED-3 items 4 and 6, Stophammer ADR 0133 and Stophammer ADR 0126 items 14 and 30.
The Stophammer commit is `51fc77f` (earlier hash `e5b1f60`). The orchestrator session sent the task on 2026-12-21.

Status: done.

Operator choice, 2026-12-21, relayed by the orchestrator session: the Backstage scope sends its own publisher
request with `agreed_role_other_than=artist`. The scope "All" keeps the one shared publisher request and divides its
rows in the client. The Backstage browse list reads `GET /v1/feeds/by-name?medium=publisher&include=link_facts`.

Main session choice, 2026-12-21: the sort Newest of the Backstage browse list stays on `GET /v1/artist-names` with
the client rule `is_backstage`. Only that route gives the date of the newest release of a row (musicindex ADR 0050
R-SITE-9 item 5), and it refuses `agreed_role_other_than` (Stophammer ADR 0133 §2). The website made the same choice
in its site rows task 001, decision 11.

Main session choice, 2026-12-21, after the first run stopped at decision 4: the list does not know the scope that the
person selects, and `Open` sends the request of each scope. Thus `Open` also sends the Backstage request, as a fifth
request with the flag. The scope counts need the first page of each scope (musicindex ADR 0118 R-QUERY-9,
Stophammer ADR 0133 §4). Add no event that selects a scope.

The first run copied the OpenAPI document and wrote `api/src/generated.rs` again (decision 1). That part is done.

## Goal

Stophammer `51fc77f` adds two things:

1. The filter `agreed_role_other_than` for `publisher` rows (Stophammer ADR 0133). `agreed_role_other_than=artist`
   keeps a feed whose `agreed_roles` hold one or more tokens that are not `artist`. This is the rule `is_backstage`
   of `publisher/src/kind.rs`. The node lists the field in `search_filters` and `list_filters` of
   `/v1/node/capabilities`. A client sends the field only when the node lists it. Other nodes can run an older
   Stophammer, so the client rule stays for a node that does not list the field.
2. `cover_image_urls`, at most 4 web URLs of the covers of the releases of a row (Stophammer ADR 0126 items 14 and
   30). A publisher row with `include=link_facts` gives it on `by-name`, `recent`, `artist-names` and `search`. A name
   row of `GET /v1/artist-names` gives it with no include.

## Read First

1. Stophammer ADR 0133 (`../stophammer/docs/adr/0133-a-filter-keeps-the-feeds-with-an-agreed-role.md`), and the
   rows of `cover_image_urls` in Stophammer ADR 0126 (`../stophammer/docs/adr/0126-the-lists-and-their-rows.md`).
2. `../stophammer/docs/API.md`: `GET /v1/feeds/by-name` (with `from`, `reverse`, `cursor` and the scan limit) and
   `GET /v1/artist-names`.
3. `api/src/search_list.rs`: `SearchListOptions`, `SearchScope` and `entity()`, the publisher request and the store
   of the scope membership of each publisher row.
4. `api/src/artist_browse.rs`: `OpenBrowse::send`, `browse_row` and `ArtistBrowseList::backstage`.
5. `api/src/node_options.rs` and `musicindex_search::saved_filter::FilterFields`.
6. `api/src/artwork.rs` (`entity_artwork`) and `api/src/library/artists.rs` (`LibraryArtistRow`).
7. `ffi/src/api.rs` and `ffi/src/library.rs`: the binding types of the rows, the lists and the options.
8. AGENTS.md: the part about `api/src/generated.rs` and `musicindex-api-codegen`.

## Decisions

### The generated types

1. Copy `../stophammer/docs/openapi.json` at commit `51fc77f` to `api/openapi/openapi.json`. Use
   `git -C ../stophammer show 51fc77f:docs/openapi.json`. Then run `cargo run -p musicindex-api-codegen`. Do not edit
   `api/src/generated.rs` by hand.

### The capability

2. `NodeOptions` gets one flag for the search scope and one flag for the browse list, or one flag for each, from
   `filter_fields`:
   - The search flag is true when `search_filters` lists `agreed_role_other_than` for the row type `publisher` of
     `GET /v1/search`.
   - The browse flag is true when `list_filters['feeds/by-name'].publisher` lists `agreed_role_other_than`.
   Read the field from `FilterFields`. Do not parse the capabilities answer a second time.
3. `SearchListOptions` gets the search flag. `ArtistBrowseList::backstage` takes the browse flag. The binding gives
   the two flags to the apps: in `NodeOptions` of the binding, in `SearchListOptions` of the binding and in the
   constructor `ArtistBrowseList.backstage`.

### The search scope Backstage

4. With the search flag, the scope Backstage sends its own request:
   `GET /v1/search?type=publisher&agreed_role_other_than=artist&include=link_facts` with the same `q`, plan
   parameters and saved filter parameters as the shared publisher request. Its rows, its state, `has_more` and
   `can_load_more` come from this request. A load more of Backstage pages this request only.
   `Open` sends this request together with the other requests. The same text as the open search sends it again only
   when it failed, as each other request. `Filter` and `Sort` treat it as each other request.
5. With the search flag, the scope Artists and the scope "All" keep the one shared publisher request, and the client
   divides its rows as now. The Backstage group of the scope "All" keeps the client rule `is_backstage` on the shared
   rows. The extra request is only for the scope Backstage.
6. Each row of the Backstage request also goes through `is_backstage`. A row that the node keeps and the client rule
   does not keep is not shown. Write a test for this condition.
7. Without the search flag, the scope Backstage works as now: the shared request and the client rule.
8. The saved filter: when the saved filter has `role:` or `-role:` for the publisher request, the Backstage request
   also gets it. The two fields apply together (Stophammer ADR 0133 §2).

### The browse list Backstage

9. With the sort A to Z, the Backstage browse list reads
   `GET /v1/feeds/by-name?medium=publisher&include=link_facts`, with `limit`, `from`, `reverse` and `cursor` as now.
   With the browse flag, it also sends `agreed_role_other_than=artist`. Without the browse flag, it reads the same
   route with no filter and keeps the client rule `is_backstage`. Each row also goes through `is_backstage`, as in
   decision 6.
10. The scan limit: a filtered `by-name` page can hold fewer rows than `limit`, or no row, with `has_more` true. The
    list continues with the cursor and gives no gap. The list already continues a page with no visible row. Make
    sure that this also covers an empty filtered page.
11. The sort Newest of Backstage stays on `GET /v1/artist-names` with `sort=date` and the client rule, as now (the
    main session choice above).
12. The Artists browse list does not change.
13. A `by-name` row is a feed object with the link facts, not an `ArtistNameRow`. Map it to `ArtistBrowseRow` with the
    same fields: the ID, the title, `sort_name`, the image, the link facts and the route to the publisher page. If a
    field of `ArtistBrowseRow` has no source in the feed object, stop and report it.

### The row covers

14. `SearchListRow`, `ArtistBrowseRow` and `LibraryArtistRow` get the field `cover_image_urls: Vec<String>`. A row
    with no value gets an empty list. The binding rows get the same field.
15. `SearchListRow` gets the value only for a publisher row. `ArtistBrowseRow` gets it from the publisher row or from
    the name row. `LibraryArtistRow` gets it from the publisher facts, where it gets `artwork_url` now.
16. The app gives `image_url` and `cover_image_urls` to `entity_artwork`. Do not change `entity_artwork`. Add one
    test per row type that gives the field of a row to `entity_artwork` and gets a mosaic.

### Cases and runners

17. Add cases to `api/cases/search-list-cases.json`, `api/cases/artist-browse-cases.json`,
    `api/cases/node-options-cases.json` and the Library case file of the artist rows. Each case has `owner`
    "Stophammer ADR 0133" or "Stophammer ADR 0126 item 14". Cover:
    - The Backstage scope with the search flag: the request URL, a full page, a load more, a node row that the client
      rule removes, and the scope "All" with no extra request.
    - The Backstage scope without the flag: no change of the present cases.
    - The Backstage browse list A to Z with and without the browse flag, an empty filtered page with `has_more`
      true, and the sort Newest on `artist-names`.
    - `cover_image_urls` on each of the three row types.
    - The two flags in the node options, from a capabilities answer with and without the field.
18. The Swift runner `ffi/tests/swift/api/main.swift` and the Kotlin runner `ffi/tests/kotlin/api/ApiCases.kt` read
    each new case field. A runner fails on a case field that it does not know.

### Limits

19. Do not change `publisher/src/kind.rs`. Do not change a file in `../stophammer` or another repository.
20. Do not make an architecture choice. If a decision does not fit the code, stop and report it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Backstage rule | reuse | publisher/src/kind.rs | `is_backstage` stays the client rule. |
| Filter fields of the node | reuse | api/src/node_options.rs | `FilterFields` gives the fields of each route. |
| Search list | extend | api/src/search_list.rs | The scope Backstage gets its own request with the flag. |
| Browse list | extend | api/src/artist_browse.rs | The Backstage list reads `by-name`. |
| Request paging | reuse | api/src/request.rs | `PagedRequest` and `Requests` page the new requests. |
| Library artist row | extend | api/src/library/artists.rs | The row gets `cover_image_urls`. |
| Entity artwork | reuse | api/src/artwork.rs | `entity_artwork` takes the covers. |
| Generated types | extend | api/src/generated.rs | The codegen writes the new fields. |
| Binding | extend | ffi/src/api.rs | The flags and the row field. |
| Library binding | extend | ffi/src/library.rs | The row field. |

## Acceptance Criteria

Mechanical:

1. `cargo fmt --all -- --check` exits 0.
2. `cargo clippy --workspace --all-targets -- -D warnings` exits 0.
3. `cargo test --workspace` exits 0, with the cases of decision 17.
4. `api-codegen/tests/generated_is_current.rs` passes.
5. `ffi/tests/swift/run.sh` exits 0. Then `ffi/tests/kotlin/run.sh` exits 0. Do not run the two at the same time.

## Brief

A delegate does not commit. Leave the change in the working tree and report it. The main agent reads the diff, runs
the checks and commits. Write each comment and the report in Simplified Technical English. The skill is at
`/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Put no file of more than 100 MB in `/tmp`. Use `target/` for
build output. Delete your temporary files at the end of the task.

## Report

Give the changed files, the exit status of each check, the names of the new flags and fields, and each point where
the code does not agree with a decision.

## Corrections After The Astra Review

The first two runs are done. Do only these corrections. Do not change `api/src`, `ffi/src` or `api-codegen`. If a new
case shows a defect in `api/src`, stop and report it.

1. `api/tests/search_list_cases.rs`, `api/tests/artist_browse_cases.rs` and `api/tests/library_cases.rs` assert a
   mosaic for each row with a cover list that is not empty. That is wrong for a row with an own image, with one cover
   or with two equal covers. Assert the mosaic only when the row has no own image and two or more different cover
   URLs. Keep one helper for this condition in each file.
2. `api/cases/search-list-cases.json`, the case "Backstage pages the agreed role request and All keeps the shared
   rows": the Backstage rows are in alphabetical sequence before the event `sort`, so the case cannot find a sort that
   does nothing. Give two or more rows of the Backstage answer in a sequence that is not alphabetical, and correct
   each expected view.
3. `api/cases/artist-browse-cases.json`: add one Backstage case with the browse flag that proves these points:
   - A letter jump that reads the list again sends `from` and `agreed_role_other_than=artist` on `by-name`, and the
     request of the earlier side also sends `reverse=true`.
   - The sort Newest reads `/v1/artist-names`, and the change back to A to Z reads `/v1/feeds/by-name` with the filter.
4. Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace`. Then run `ffi/tests/swift/run.sh` and after it `ffi/tests/kotlin/run.sh`, because the two
   runners read the same case files.

## Main Session Notes At The Review

1. The generator removes four fields from the required lists of the document (`allow_older_responses` in
   `api-codegen/src/lib.rs`), because an older node does not send them. The task did not ask for it. The main session
   kept it.
2. Open, for the orchestrator: when only the Backstage request fails, an app that reads the state of each scope for
   "All" shows an error there (Astra review).
3. Not done: the Library runners of the binding accept a case field that they do not know. That was so before this
   task.
