# Publisher Credit Placeholder Task 001: A Credit With No Content Is Not A Name

Status: complete.
Owner: musicindex ADR 0180 R-CLIENT-3 for the credit lines. The orchestrator session selected the text rule for lib on
2027-01-02, and no ADR of the suite states it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Credit line | extend | `publisher/src/row_text.rs` | `CreditLine::of_author` and `CreditLine::of` ignore only an empty text now. |
| Named artist line | extend | `api/src/search_list.rs` | `named_artist_line` has the same filter for a playlist row and a publisher row. |
| Row parts | extend | `api/src/row_lines.rs` | `RowItem::credit_part` also gets the raw artist text of a track row. |

## Design

1. In the three locations, a credit is absent when `musicindex_publisher::names::is_placeholder_text` is true for its
   text. This replaces the test for an empty text. The result is then the same as for an absent artist: the fallback
   "Unknown artist" in a music row, and no credit in the other rows.
2. A real name keeps its text without a change. Do not trim it.
3. The filter of the source `placeholder` stays.
4. Change no other text. A title and a feed name keep their text.

## Cases

- `publisher/cases/publisher-cases.json`: add "..." to `track_credit_lines` and `release_credit_lines`, one music case
  and one podcast case in each. Add one case with the artist "...And You Will Know Us", which stays.
- `api`: a test for each of these rows with the artist "...": a search track, a search release, a playlist, a show, an
  episode, a Browse release, a Browse track, a track of a release page, the header of a release page, and a new release
  and a new track in **New**. Use the existing test files and case files of each list. The header has no target.

## Files

Change the three files, the case files and tests above, and the README text that states the credit rule. Change no
other file. Report each existing case that changes.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-publisher -p musicindex-api`. Write all prose in ASD-STE100
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Delete your temporary files.
