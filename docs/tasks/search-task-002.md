# Task 002: The Request Of `role:`

Owner: musicindex ADR 0118 R-QUERY-23 and Stophammer ADR 0124 §3 and §5.
The operator accepted Stophammer ADR 0124 on 2026-12-05 (stophammer commit dd804fe). The orchestrator session sent
this task on 2026-12-05.

## Goal

Send `role:` and `-role:` to the node in the crate `musicindex-search`, the module `search/web/query-text.mjs` and
the case file, when the node states the capability `search_role_filter`.

- The plan option `search_role` has the name of the capability: `search_role_filter` in the crate and the Swift
  binding, `searchRoleFilter` in the module and the WebAssembly binding.
- With the option, `role:VALUE` gives the parameter `role=VALUE`, and `-role:VALUE` gives `not_role=VALUE`. Only the
  publisher request gets them, because the node gives `400 unsupported_filter` for them with another `type`.
- A feed or a track request is refused for `role`. A feed or a track request drops `not_role`, and the scope note
  names `role:`.
- A second positive `role:` is a field error with the code `one_role_only`, the same as a second `host:`. `-role:` can
  repeat, and each `not_role` is one of the 10 exclusions.
- Without the option, each plan with `role:` gives the skip `role_unavailable`.

## Operator Choices

- Operator choice (example): `role:label` stays in the example queries. Its plan sends a request only with
  `search_role_filter`. On 2026-12-05 the primary node gave 2 label feeds from `stated_rels`, so the example gives
  rows on a node with the capability. The live check on 2026-12-05 gave the same 2 label feeds (criterion 7).
- Operator choice (a field of another entity): `role:` with `kind:`, `after:`, `before:`, `release:` or `duration:`
  gives no request, because no entity takes both. The plan gives `no_index_part` and the note "No results".
- Operator choice (the orchestrator selected it for the operator on 2026-12-05, a routine defect): the node gives
  `400 invalid_filter` for the 11th `not_` parameter of one request. It counts each `not_` parameter (Stophammer
  ADR 0100 §The Filters). When a request of the plan has more than 10, the plan gives the skip
  `too_many_exclusions`. The note is "Music Index takes up to 10 exclusions" and "Remove a - term to search Music
  Index.". The count is for each request, because a publisher drops `not_release` and a feed or a track drops
  `not_role`.

## Files

- Read: `../stophammer/docs/adr/0124-a-search-filters-publisher-feeds-by-role.md`,
  `../musicindex/docs/adr/0118-the-field-list-the-notes-the-scope-counts-and-the-examples-of-a-search.md`.
- Change: `search/src/query.rs`, `search/src/plan.rs`, `search/src/request.rs`, `search/src/note.rs`,
  `search/src/field_list.rs`, `search/src/examples.rs`, `search/web/query-text.mjs`, `search/cases/query-text-cases.json`,
  `search/tests/query_text_cases.rs`, `search/tests/query_text_module.test.mjs`, `ffi/src/search.rs`,
  `ffi/tests/swift/search/main.swift`, `wasm/src/lib.rs`, `wasm/tests/search_cases.test.mjs`, `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Field value parser | extend | search/src/query.rs | Adds the error `OneRoleOnly` and `RoleValue::token`. |
| Index plan and options | extend | search/src/plan.rs | Adds `role` and `not_role` to the Index filters. |
| Request parameters | extend | search/src/request.rs | Adds the pairs `role` and `not_role`. |
| JavaScript module | extend | search/web/query-text.mjs | The same changes as the crate. |
| Case file | extend | search/cases/query-text-cases.json | Adds the role plan, note and scope note cases. |
| Node rule test | extend | search/tests/query_text_cases.rs | Adds the role rules of Stophammer ADR 0124 §3. |

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-search`, `deno test -A search/tests/query_text_module.test.mjs` and
`ffi/tests/swift/run.sh`:

1. The crate, the module and the Swift binding give each role case of the case file.
2. Each request of the case file keeps the role rules of Stophammer ADR 0124 §3: `role` and `not_role` only with
   `type=publisher`, one `role` at most, each value in `artist`, `label` and `curator`, and 10 exclusions at most.
3. Each request of the case file has a word, a positive filter, or an exclusion with `send_exclusions_only`
   (Stophammer ADR 0123 §1). `role` is a positive filter.
4. With `search_role_filter`, `example_queries` gives `role:label`, and its request has a positive term.
5. A plan with a request of 11 `not_` parameters gives the skip `too_many_exclusions`, and a plan with 10 sends.
   The node rule test fails on a request of the case file with more than 10 `not_` parameters.

Mechanical, proved only in CI by the job `wasm-js`:

6. The WebAssembly binding gives the `example_cases` of the case file with the option `searchRoleFilter`.

Mechanical, done one time against the live node on 2026-12-05:

7. `https://api.musicindex.org` (version 0.26.0, `git_revision` dd804fe) states `search_role_filter`,
   `search_exclusion_only` and `search_medium`. With these options, the module gives one publisher request for each
   text, and no feed or track request. The node gives these results:
   - `role:curator` sends `type=publisher&role=curator` and gets 4 feeds. They are the 4 GUIDs of
     `GET /v1/feeds/playlist-publishers`.
   - `role:label` sends `type=publisher&role=label` and gets 2 feeds.
   - `-role:label` sends `type=publisher&not_role=label` and gets 1795 feeds in 36 pages. None of them is one of the
     2 label feeds.
   - `role=label artist` and `role=label,artist` get `400` ("role must be one role token"). `role=label` with no
     `type` and with `type=feed` gets `400`. The plans of the crate do not send these requests.

Visual: none.
