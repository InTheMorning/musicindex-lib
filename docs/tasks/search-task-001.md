# Task 001: The Example Queries, `kind:playlist` And `role:`

Owner: musicindex ADR 0118 R-QUERY-21, R-QUERY-22 and R-QUERY-23, "Change For The Lib Session" items 1 to 7.
The operator accepted ADR 0118 on 2026-12-05. The orchestrator session sent this task on 2026-12-05.

## Goal

Do "Change For The Lib Session" of ADR 0118 in the crate `musicindex-search`, the module `search/web/query-text.mjs`,
the case file and the two binding crates.

- The list of example queries of R-QUERY-21. A function gives the examples whose plan sends a request with the plan
  options of the app.
- The value `playlist` of `kind:` (R-QUERY-22). With the option `search_medium`, it gives only the feed request with
  `medium=musicL`. Without the option, it gives no request.
- The field `role:` with the values `artist`, `label` and `curator` (R-QUERY-23), and the plan option
  `search_role_filter`. Without the option, the field list shows no `role:` row.
- `musicindex-ffi` and `musicindex-wasm` export the list function and the plan options (ADR 0117 R-CORE-3).

## Operator Choices

- Operator choice (R-QUERY-22, the open point "kind:playlist with another kind: value"): one request cannot give the
  union of the playlists and a release kind that has a request. The track count filter of that kind removes each
  playlist, because a playlist has `episode_count` 0 (Stophammer ADR 0100 item 9). Thus `kind:album,playlist` and
  `kind:single,playlist` give the skip `no_index_part` and the note "No results".
- Operator choice (R-QUERY-22, continued): `ep` has no request, so
  `kind:ep,playlist love` with `search_medium` gives the playlist request. Without `search_medium`, each `kind:` with
  `playlist` and no other kind that has a request gives `no_index_part`. Two terms such as `kind:playlist kind:single`
  have no kind in common, so they give `no_index_part`.
- Operator choice (note words, proposed in the case file): a plan with `role:` and no `search_role_filter` gives
  the note "Music Index cannot search role: yet" and "Remove the field to search Music Index.". The scope note of
  `kind:` for the track scope is "kind: does not apply to tracks" and "Remove the field to search tracks.".

## Parts That Waited For Stophammer

Stophammer ADR 0124 gives the filter parameters and the capability of `role:`.
[Search task 002](search-task-002.md) does the request of `role:`.

## Files

- Read: `../musicindex/docs/adr/0118-the-field-list-the-notes-the-scope-counts-and-the-examples-of-a-search.md`,
  Stophammer ADR 0100 item 9.
- Change: `search/src/query.rs`, `search/src/kind.rs`, `search/src/plan.rs`, `search/src/request.rs`,
  `search/src/note.rs`, `search/src/field_list.rs`, `search/src/lib.rs`, `search/src/examples.rs` (new),
  `search/web/query-text.mjs`, `search/cases/query-text-cases.json`, `search/tests/query_text_cases.rs`,
  `search/tests/query_text_module.test.mjs`, `ffi/src/search.rs`, `ffi/tests/swift/search/main.swift`,
  `wasm/Cargo.toml`, `wasm/src/lib.rs`, `wasm/tests/search_cases.test.mjs` (new), `wasm/tests/run.sh`,
  `.github/workflows/ci.yml`, `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Field table and value parser | extend | search/src/query.rs | Adds the `role:` row, the value `playlist` and `KindValue::Playlist`. |
| Index plan and options | extend | search/src/plan.rs | Adds `search_role_filter`, `FeedMedium` and the skip `RoleUnavailable`. |
| Request parameters | extend | search/src/request.rs | `medium` comes from `FeedMedium`. |
| Note words | extend | search/src/note.rs | Adds the note of `role_unavailable` and the track scope note. |
| Field list rows | extend | search/src/field_list.rs | `field_list_rows_with` takes the plan options. |
| Release kind pairs | extend | search/src/kind.rs | `from_query_kind` gives no pair for `playlist`. |
| JavaScript module | extend | search/web/query-text.mjs | The same changes as the crate. |
| Case file | extend | search/cases/query-text-cases.json | Adds the plan, note, cursor and example sections. |
| Example query list | new | search/src/examples.rs | Searched search/src, search/web, ffi/src and wasm/src: no list of example queries. ADR 0118 removes the help of each app, which had its own examples. |
| Swift and Kotlin binding | extend | ffi/src/search.rs | Exports `example_queries` and the option `search_role_filter`. |
| WebAssembly binding | extend | wasm/src/lib.rs | Exports `exampleQueries` with the plan options. |

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-search`, `deno test -A search/tests/query_text_module.test.mjs` and
`ffi/tests/swift/run.sh`:

1. The crate and the module pass each section of the case file, with the new plan, note, scope note, cursor and
   example cases.
2. R-QUERY-21 item 7: for each of the 8 sets of plan options, each example that the function gives sends a request,
   and each other example does not.
3. R-QUERY-21 item 5: each example has no field error, has the scope Everything, and has a `-` only before a field
   that the Index can exclude.
4. R-QUERY-22: `kind:playlist love` with `search_medium` gives only the feed request with `medium=musicL`. Without the
   option, it gives `no_index_part`.
5. R-QUERY-23 item 5: without `search_role_filter`, the field list has no `role:` row, and `role:` gives the note of
   `role_unavailable`.
6. The Swift binding gives the plans, the field list rows, the notes and the examples of the case file.

Mechanical, proved only in CI by the job `wasm-js`:

7. `wasm/tests/search_cases.test.mjs`: the WebAssembly binding gives the `example_cases` of the case file. This
   machine has no `wasm32-unknown-unknown` target and no `wasm-bindgen-cli`, so this check is open until CI runs.

Visual: none. Each app owns the visual checks of ADR 0118.

## Correction Of 2026-12-05: `kind:playlist` Needs A Positive Term

The website found this defect in commit 7236f32 with the live node. With `search_medium`, the plan of
`kind:playlist` alone sent `GET /v1/search?medium=musicL` with no `q`. The node gave `400` with
`missing_positive_term`. `medium` is not a positive term and not an exclusion (Stophammer ADR 0100 item 9 and
ADR 0123 §1). Thus the plan was incorrect, and the node was correct.

- `medium=musicL` is not a positive term in the plan. `kind:playlist` and `kind:ep,playlist` with no word and no
  positive filter give the skip `no_index_part` and the note "Music Index needs a word or a field to search for".
- The example `kind:playlist` is now `kind:playlist after:2025-01-01`. It has a positive filter, and it names no
  artist, release, track or playlist.
- A test of the crate checks each request of the case file against the node rule of ADR 0123 §1. A test of the
  crate and a test of the module check each example request with each set of plan options. Before the
  correction, the case file test found only the two `kind:playlist` requests.

Mechanical, proved by `cargo test -p musicindex-search` and the module test:

8. Each request of the case file and each example request has a word, a positive filter, or an exclusion with
   `send_exclusions_only`.

## Correction Of 2026-12-05: Each Example Gives Rows

The orchestrator session found this defect at commit c6ef74a with the live node. The example
`kind:playlist after:2025-01-01` gave 0 rows on `api.musicindex.org`. A `musicL` feed has no `pub_date`, so `after:`
and `before:` remove each playlist. The request `GET /v1/search?type=feed&medium=musicL&after=2025-01-01` gave no
row on 2026-12-05.

- Operator choice (the orchestrator selected it for the operator on 2026-12-05): the playlist example is now
  `kind:playlist songs`. The word `songs` is a positive term, so the request obeys Stophammer ADR 0123 §1. It is a
  common word and not a name, so the example obeys R-QUERY-21 item 6. The live node gave 9 playlist rows for it on
  2026-12-05. A playlist example uses no `after:` and no `before:`.

Manual, done with a script, because the check needs the network and the data of a node:

9. Each example that the module gives with the capabilities of the node gives rows on that node. The script
   `search/scripts/examples-give-rows.mjs` reads the capabilities, sends each request of each example and stops with
   code 1 when an example gives no row. CI does not run it, because the rows come from the live data. Run it after
   each change of the example list:

   ```sh
   deno run --allow-net search/scripts/examples-give-rows.mjs
   ```

   On 2026-12-05 the script passed on `api.musicindex.org` with all three options: `kind:single after:2026-01-01`
   (feed 20, track 20), `kind:album -host:wavlake.com` (feed 20, track 20), `duration:3m..5m -title:remix`
   (track 20), `kind:playlist songs` (feed 9) and `role:label` (publisher 2). With the old example, the script
   stopped with code 1 and named `kind:playlist after:2025-01-01`.
