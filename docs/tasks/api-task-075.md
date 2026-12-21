# API Task 075: The Backstage Search Scope And Browse List

Owner: musicindex ADR 0158 R-AGREED-1 and R-AGREED-3, at musicindex commit `581a334`. The orchestrator session sent
the task on 2026-12-21.

Status: done.

Operator choice, 2026-12-21, relayed by the orchestrator session: Backstage is a browse tab and a search scope in the
client apps, and the two phone apps are the same. The website session changes ADR 0158 R-AGREED-3 item 6 to agree.

## Decisions

1. One membership rule (R-AGREED-3 items 1 to 3). Add to `publisher/src/kind.rs`:
   ```rust
   pub fn is_backstage(row: &PublisherRow) -> bool
   ```
   It is `true` when `agreed_roles` has a word that is not `artist`, with no difference between capital and small
   letters (R-AGREED-1 item 3). The word can be a known role or an other role (R-AGREED-1 item 1). An empty word is
   no role. A row with `artist` and a different role is also a Backstage row (R-AGREED-3 item 3). A curator feed
   with an agreed role is a Backstage row (R-AGREED-3 item 2). The search scope and the browse list both use this
   function. Do not write a second copy of the rule.
2. The search scope. `SearchScope::Labels` becomes `SearchScope::Backstage`. `SearchScope::ALL` keeps its sequence:
   Releases, Tracks, Artists, Backstage, Podcasts. The scope "All" is first in the view, as now.
   - In `api/src/search_list.rs`, the store of each publisher row keeps the scope membership from one call of
     `publisher_scope_roles` for Artists and one call of `is_backstage` for Backstage. Replace the `KnownRole::Label`
     filter near line 776.
   - Add `SearchScope::title()`, which gives "Releases", "Tracks", "Artists", "Backstage" or "Podcasts". If the crate
     has a title function for the scopes, change it, and do not add a second one.
   - Rename each key `labels` in the case files and the runners to `backstage`. Add cases: a label, a studio (other
     role only), a feed with `artist` and `label` (in the two scopes), a feed with `Label` in capital letters, and a
     feed with only `artist` (not in Backstage).
3. The browse list (R-AGREED-3 item 4). Extend `ArtistBrowseList` in `api/src/artist_browse.rs`. Do not copy it.
   - Add `pub enum PublisherBrowseGroup { Artists, Backstage }`. Add the constructor `ArtistBrowseList::backstage(base,
     newest)` with the same parameters as `new`. `new` stays the Artists list.
   - The Backstage list reads the same route `GET /v1/artist-names` with `include=link_facts`. That list has one row
     for each publisher feed (stophammer ADR 0070), so it is the full publisher list.
   - The Backstage list keeps a row of kind `publisher` when `is_backstage` gives `true`. It keeps no `name` row.
     The paging, the letter jump, `LoadEarlier`, the sort and the saved filter do not change.
   - The row of a Backstage row: the type word is the `role_label` of the known agreed roles of the row, as a
     publisher search row gives it (`search_row_type_word` or the function that it uses). The target is
     `RowTarget::ArtistPublisher`, and the link state is the state that a publisher search row with the same facts
     gets. Do not write a new text rule. A row with only other roles gets the word that the existing function gives.
     The main session reports this as an open point (R-AGREED-2 is not in the crate).
   - Add cases to the browse case file of `ArtistBrowseList`: a label, a studio, an artist and label, an artist only
     (not in Backstage) and a `name` row (not in Backstage).
4. The browse tabs. Add to the crate:
   ```rust
   pub enum BrowseTab { Releases, Artists, Tracks, Podcasts, Backstage }
   impl BrowseTab { pub const ALL: [BrowseTab; 5]; pub fn title(self) -> &'static str }
   ```
   `ALL` has this sequence. The titles are "Releases", "Artists", "Tracks", "Podcasts" and "Backstage". The app
   still hides Tracks without `NodeOptions.recent_tracks` and Podcasts as now. Write this in the doc comment.
5. The binding `ffi/src/api.rs`:
   - `SearchListScope::Labels` becomes `SearchListScope::Backstage`. Export `search_scope_title(scope)`.
   - `ArtistBrowseList` gets the constructor `backstage` with the parameters of its constructor `new`.
   - Export `BrowseTab` as an enum, `browse_tabs()` (the list `ALL`) and `browse_tab_title(tab)`.
   - The Swift runner `ffi/tests/swift/api/main.swift` and the Kotlin runner `ffi/tests/kotlin/api/ApiCases.kt` run
     the new cases and check `browse_tabs()` and each title.
6. `musicindex-wasm` does not export the subject.

## Files

- Change: `publisher/src/kind.rs`, `api/src/search_list.rs`, `api/src/artist_browse.rs`, `api/src/lib.rs`, the
  search list and artist browse case files in `api/cases/`, their Rust tests, `ffi/src/api.rs`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`. Add a new file for `BrowseTab` if it does
  not fit in an existing module.
- Do not change `AGENTS.md`, `node/`, `feed/` or `fetch-guard/`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Search scope membership | extend | api/src/search_list.rs | The Backstage scope replaces Labels. |
| Publisher role data | extend | publisher/src/kind.rs | The one Backstage rule. |
| Artist browse list | extend | api/src/artist_browse.rs | The Backstage list uses the same paging and route. |
| Publisher type word | reuse | publisher/src/row_text.rs | The word of a Backstage row. |
| Binding of the list | extend | ffi/src/api.rs | The scope, the constructor and the tabs. |
| Browse tab list | new | api/src/lib.rs | Searched api/src, ffi/src and publisher/src. No code gives the browse tabs. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `ffi/tests/swift/run.sh`, and after it `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
