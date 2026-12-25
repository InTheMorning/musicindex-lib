# Page Info Task 003: The Header Of A Publisher Page Gives The Agreed Roles

The header of a label page says "Artist · 4 releases", and the Backstage row of the same feed says "Label · 4 releases".
The header must give the role label of the feed. The owners are musicindex ADR 0158 R-AGREED-2 and ADR 0166
R-PAGEHEADER-2 item 1.

Read `~/.agents/skills/asd-ste100/SKILL.md` before you write prose. Do not commit. Do not change a file that this task
does not name.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Role label | reuse | `publisher/src/roles.rs` | `agreed_values_label` gives the text of the Backstage row |
| Link state and agreed roles of a link | reuse | `publisher/src/link_state.rs` | `link_state` and `agreed_roles` exist |
| Line with a word and a count | reuse | `publisher/src/row_text.rs` | `artist_row_line` gives the text of the Backstage row |
| Page header | extend | `api/src/page_header.rs` | The line gets its word from the caller |

## Work

1. `publisher/src/row_text.rs`: add `pub fn publisher_page_word(rows: &[ReleasePublisherRow], page_role: KnownRole,
   language: Language) -> String`. It joins the agreed roles of each row with the state `LinkState::Confirmed`. With one
   or more roles, it gives the text of `agreed_values_label`. With no role, it gives the screen word of `page_role`.
   A claim, a conflict and a link with a role on one side give no role.
2. `api/src/feed_page.rs`: move the code that makes the `ReleasePublisherRow` list out of `works` into one private
   method, so that `works` and the header use it. For `FeedPageKind::ArtistPublisher`, `type_word` gives
   `publisher_page_word` with `KnownRole::Artist`. A hidden explicit release still gives its role, because the role is a
   fact of the feed. The curator page does not change.
3. `api/src/page_header.rs`: add `pub(crate) fn publisher_metadata_line(word: &str, releases: Option<i64>, language)`,
   which uses `artist_row_line`. The header of the publisher page uses it with its type word. `artist_metadata_line`
   keeps its signature and calls it with `KnownRole::Artist.screen_word(language)`.
4. Delete the message `PageArtistReleases` from `language/src/lib.rs`, `language/texts/en.ftl` and
   `language/texts/fr.ftl`. `count-release` has the same plural text. Keep `PageArtist`, because `api/src/report.rs`
   uses it.
5. Correct the doc comments that the change makes incorrect.

## Tests

- `publisher/src/row_text.rs`: unit tests for these rows: `label` on the two sides; `label, artist` on the two sides;
  two rows with different agreed roles; an other role such as `studio`; a one-side role; a conflict; a claim; no row.
- `api/cases/feed-page-cases.json`: correct the expected header of the cases whose links have an agreed role. Add one case
  `label-page-header-gives-the-label`, with links that agree on `label` only. The expected `type_word` is "Label" and
  the words are "Label · 2 releases". Give `owner` as musicindex ADR 0158 R-AGREED-2.
- Do not change an expected value outside `type_word` and `metadata_line`.
- Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.

## Acceptance criteria

Mechanical: the tests above pass. The workspace has no reference to `PageArtistReleases` or `page-artist-releases`.

Visual, for the operator: the header of a label page on a phone gives the same role words as its Backstage row.
