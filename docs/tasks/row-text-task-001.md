# Row Text Task 001: The Release Row Of An Artist Page Gives Its Type, Year And Link State

A release row of an artist page shows the word "Artist". It must show "● Album · 2024".
The owners are musicindex ADR 0169 R-SINGLES-5 items 10 to 12 and ADR 0180 R-ROWTEXT-1 to R-ROWTEXT-4.

This task makes the types of a row line. The subsequent tasks use the same types for the other lists.

## Work

1. Make `api/src/row_lines.rs`, and export its types from `api/src/lib.rs`:
   - `RowLine { dot: Option<RowLineDot>, parts: Vec<RowPart> }`. The dot is always before the first part.
   - `RowLineDot { color: RowDot, hollow: bool }`. `RowDot` comes from `musicindex_publisher::row_text`.
   - `RowPart`, an enum with these variants: `Type { word: String }`, `Date { unix_secs: i64, part: RowDatePart }`
     and `State { word: String }`.
   - `RowDatePart`, an enum with `Year` and `Day`. `Day` is the day, the short month name and the year (ADR 0163
     R-DATE-1 item 1). The app writes the date in the language of the labels and in the time zone of the reader.
   - Derive `Clone, Debug, Eq, PartialEq` for each type.
   - The module documentation says: the app draws the dot, writes each value and puts " · " between the parts. It
     does not add, remove or change the sequence of a part (R-ROWTEXT-1 item 1).
2. In the same module, make one `pub(crate)` function that gives the line of a work on an entity page. A line with no dot
   and no part is `None` (R-ROWTEXT-3 item 1).
   - Artist page and Backstage page (`FeedPageKind::ArtistPublisher`), listed works and claims: the dot has the color
     `RowDot::Feed`. It is hollow for each state but `Confirmed`. The dot shows also when there is no type word. The parts
     are the type word, the date `newest_item_at` with the part `Year`, and the state word. A part with no value is
     absent. The type word is the label of the resolved kind. A work with a medium that is not music and not a playlist or
     a publisher has the word of `release_type_word`. A playlist or a publisher feed has no type word.
   - Curator page: a confirmed link gives `None`. Each other state gives a hollow dot and the state word. The color of the
     dot is the color that `work_type_word` gives.
   - The state word of a confirmed link is absent. When a part is before the state word, use the row words
     `LinkRowRoleFromRelease` and `LinkRowClaim`. When the state word is the first part, use `LinkState::label`, so that
     the line starts with a capital letter, as "Claim" does now. Make this rule one helper, because the other lists use
     it. `LinkState::row_text("", language)` gives the row words.
3. `api/src/feed_page.rs`: `PageWork` gets `line: Option<RowLine>`. Remove `row_text`, `dot` and `hollow`, because the line
   replaces them. `kind`, `state`, `newest_item_at` and the other fields do not change. Correct the documentation.
4. `ffi/src/api.rs`: make the bindings of the new types in the style of `PageMetadataLine`, and change `PageWork` in the same
   way. Use `crate::publisher::RowDotColor` for the color. Put the new binding types in a new file `ffi/src/row_lines.rs`,
   because the subsequent tasks add more types. Declare the module in `ffi/src/lib.rs`.
5. Runners: `work` in `api/tests/feed_page_cases.rs`, `workJSON` in `ffi/tests/swift/api/main.swift` and `workJSON` in
   `ffi/tests/kotlin/api/ApiCases.kt` give `line` in place of the three removed values. Use one helper for a line in each
   runner. The JSON form is:

   ```json
   {"dot": {"color": "feed", "hollow": false}, "parts": [{"type": "type", "word": "Album"}, {"type": "date", "unix_secs": 1700000000, "part": "year"}]}
   ```

   A work with no line has `"line": null`.
6. `api/cases/feed-page-cases.json`: change only the works. Do not format the file again. Work out each expected line from
   the rules above, not from the output of the code. Make sure that the cases have each of these rows, and add the ones
   that are absent:
   - an artist page with a confirmed album and a date, a confirmed link with no date, a role from the release with a date,
     a claim with a date, a claim with no kind and no date
   - a curator page with a confirmed link, a role from the release and a claim.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Row line types | new | api/src/row_lines.rs | Searched api/src/page_header.rs, publisher/src/row_text.rs and api/src/release_sections.rs. The metadata line has joined words and no dot, and a type word has no date. |
| Type word of a release | reuse | publisher/src/row_text.rs | `resolve_release_kind` and `release_type_word` give the word. |
| Link state words | reuse | publisher/src/link_state.rs | `label` and `row_text` give the words. |
| Work on an entity page | extend | api/src/feed_page.rs | `page_work` makes each work. |
| Page cases | extend | api/cases/feed-page-cases.json | The Rust, Swift and Kotlin runners read it. |

## Acceptance criteria (mechanical)

1. The Rust runner passes with each case of item 6.
2. No `PageWork` line has the word "Artist".
3. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
4. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass. If a tool is not available, say so in the report.

## Constraints

Do not commit. Do not change a file that "Work" does not name. Do not change `publisher/`.
Each new public item has documentation. Do not name musicindex ADR 0122 in new text, because ADR 0180 replaces it.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
