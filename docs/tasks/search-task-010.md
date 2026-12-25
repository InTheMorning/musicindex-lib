# Search Task 010: The List "Albums And EPs" Shows Each Release That Is Not A Single

The phone list "Albums and EPs" does not show a release with no tracks, or a release that states the kind album or EP. The
node now has the filter `not_tracks=N` (`f.episode_count <> N`), at stophammer `f75caa8`. The owner is musicindex ADR 0169
R-SINGLES-4 items 3 and 10. The operator accepted the filter on 2026-12-25.

Read `~/.agents/skills/asd-ste100/SKILL.md` before you write prose. Do not commit. Do not edit a different repository.
Change only the files that this task names.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Count rule of a kind | extend | `search/src/kind.rs` | It is the one place of the rule (ADR 0049 R-QUERY-6 item 3) |
| Merge of the saved filter | reuse | `api/src/list_filter.rs` | `filtered_request` gives the filters |
| Recent feeds list | extend | `api/src/recent_feeds.rs` | It makes the request of the kind row |
| Client types | reuse | `api-codegen/src/lib.rs` | The generator writes `api/src/generated.rs` |

## Work

1. Client types: put the output of `git -C ../stophammer show f75caa8:docs/openapi.json` in `api/openapi/openapi.json`. Set
   `STOPHAMMER_REVISION` in `api-codegen/src/lib.rs` to `f75caa8`, in the form that it has now. Run
   `cargo run -p musicindex-api-codegen`. Do not edit `api/src/generated.rs` by hand.
2. `search/src/kind.rs`: add `pub fn not_single_pairs() -> Vec<(&'static str, String)>`. It gives
   `kind=unknown,album,ep` and `not_tracks=1`. The number comes from the count rule of `ReleaseKind::Single`. The
   function does not change `index_kind_pairs`, because the search field `kind:` keeps its requests.
3. `api/src/recent_feeds.rs`, `with_filter`: the list sends `not_single_pairs` in place of the pairs of
   `index_kind_pairs` when each of these conditions is true:
   - The choice is `ReleaseFilter::AlbumsAndEps`.
   - `list_fields` for the route `FeedsRecent` and the medium of the query holds `not_tracks`.
   - The saved filter has no `kind:` value. A saved `kind:` keeps its own request, so the list keeps
     `kind=unknown&min_tracks=2`.
   - The merged filter has fewer than 10 exclusions. `not_tracks` is one more exclusion, and the node accepts a maximum
     of 10.
   Else the request does not change. The condition for the kind row (`kind`, `tracks` and `min_tracks`) does not change.
   Each other saved field and `not_explicit` still go into the request.

## Tests

- `search/src/kind.rs`: a unit test of `not_single_pairs`. A second test compares it with
  `ReleaseKind::resolve(None, count)` for the counts 0 to 200: the request holds a count when the kind is not Single.
- `api/cases/recent-feeds-cases.json`: keep the present cases, which give the state with no `not_tracks`. Add one case with
  `owner` musicindex ADR 0169 R-SINGLES-4 item 10. In it, the capabilities list `not_tracks`. Its steps give the request of
  "albums_and_eps", of "singles" and of "all", the request with the saved text `artist:band`, and the request with the
  saved text `kind:album`. Add one step where only the row type `track` lists `not_tracks`: the present request goes out.
- Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.

## Acceptance criteria

Mechanical: the tests above pass, and no present case changes its expected value.

Visual, for the operator, after the node has stophammer `f75caa8`: "Albums and EPs" shows a release with no tracks.
