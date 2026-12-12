# Task 031: The Page Header Of The Phone Apps

- Owner: musicindex ADR 0142 R-PAGEHEADER-5 (the crate owns the logic), with R-PAGEHEADER-1, R-PAGEHEADER-3,
  R-PAGEHEADER-4 and R-PAGEHEADER-6. ADR 0142 is in `../musicindex/docs/adr/`, commit `e6affd8`. Commit `2f82252`
  adds R-PAGEHEADER-5 item 4: the app formats each date.
- Source: `research_notes/ui-design/page-header-brief.md` in `../musicindex-research`, commit `a49fda4`, Parts 1 to 5.
- Requester: the orchestrator session, 2026-12-12.
- Orchestrator choices, open for the operator: ADR 0142 "Open Points" items 1 to 3 (shuffle one time, the artist
  play list, only known durations).

## Goal

The crate gives the two phone apps one typed result for the action row and the ⋯ menu of a page. It also gives the
texts of the header and of the area below the list, and the plain description text. It also gives a shuffle sequence
and the play list of an artist page. Thus the two apps show the same buttons and the same words.

## Files

Read:

- `../musicindex/docs/adr/0142-the-page-header-of-the-phone-apps.md`
- `api/src/feed_page.rs`, `api/src/lib.rs`, `api/tests/feed_page_cases.rs`, `api/cases/page-actions-cases.json`,
  `api/cases/feed-page-cases.json`
- `publisher/src/row_text.rs` (`artist_row_line`, `KnownRole::Artist.screen_word()`)
- `ffi/src/api.rs` (the binding of `PageKind`, `PageAction`, `FeedPageHeader`, `FeedPageView`, `FeedPageItem` and
  `page_actions`)
- `ffi/tests/swift/api/main.swift` and `ffi/tests/kotlin/api/ApiCases.kt` (the page action cases and the feed page
  view)
- The function `html::strip_html` of `stophammer-parser` at the rev of `feed/Cargo.toml`

Change:

- `api/src/page_header.rs` (new), `api/src/feed_page.rs`, `api/src/lib.rs`, `api/Cargo.toml`
- `api/cases/page-actions-cases.json`, `api/cases/page-header-cases.json` (new), `api/cases/feed-page-cases.json`
- `api/tests/feed_page_cases.rs`
- `ffi/src/api.rs`
- `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`
- `AGENTS.md` (one paragraph, by the main session)

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page kind and page actions | extend | api/src/feed_page.rs | `page_actions` and `PageAction` give the header actions now. The task changes the result to the row and the menu of ADR 0142. |
| Feed page header and view | extend | api/src/feed_page.rs | `FeedPageHeader` and `FeedPageView` get the metadata line, the description and the text under the list. |
| Release type word | reuse | publisher/src/row_text.rs | `release_type_word` gives "Album", "EP" or "Single" for the metadata line of a release. |
| Release count text | reuse | publisher/src/row_text.rs | `artist_row_line` gives "Artist · 14 releases" (ADR 0085 R-WORD-9). |
| HTML strip and entity decode | reuse | feed/Cargo.toml | `stophammer_parser::html::strip_html` removes the tags and decodes the entities. `musicindex-feed` already depends on the parser at the same rev. |
| Playable track | reuse | api/src/feed_page.rs | `FeedPageItem` is the item of the artist play list. |
| Date and total time text | new | api/src/page_header.rs | Searched `api/src`, `publisher/src`, `relay-client/src` and `api/src/player/play_time.rs` on 2026-12-12: no short month date, no year and no "1 h 32 min" form. `play_time` gives `m:ss` and spoken units only. |
| Shuffle sequence | new | api/src/page_header.rs | Searched `api/src` and `api/Cargo.toml` on 2026-12-12: no random, shuffle or seed code. `rand` and `fastrand` are in `Cargo.lock` only through other crates. |
| Artist play list | new | api/src/page_header.rs | Searched `api/src/artist_browse.rs`, `api/src/recent_feeds.rs` and `api/src/feed_page.rs` on 2026-12-12: no model holds the tracks of all releases of an artist. |
| Binding records | extend | ffi/src/api.rs | The binding of the feed page types gets the new fields and functions. |

## Design

### The New Module (`api/src/page_header.rs`)

Move `PageAction` and `page_actions` from `feed_page.rs` into this module. `PageKind` stays in `feed_page.rs`.
`lib.rs` exports each new public item. Each public item has a doc comment that names its ADR 0142 rule.

### The Action Row And The Menu (R-PAGEHEADER-1 item 3, R-PAGEHEADER-3)

Replace `PageAction` and `Vec<PageAction>` with these types:

```rust
pub enum PagePlay { None, NotAvailable, Available }
pub enum PageRightIcon { Library, Follow }
pub enum PageMenuItem {
    PlayNext, AddToQueue, Download, AddToPlaylist, AutoBoost, SupportLinks, Select, ReverseOrder, Share,
}
pub struct PageActions {
    /// Shuffle and Play. `None` on a page with no tracks.
    pub play: PagePlay,
    /// The circular button at the right of Play.
    pub right: Option<PageRightIcon>,
    /// The items of ⋯ in display sequence.
    pub menu: Vec<PageMenuItem>,
}
pub fn page_actions(kind: PageKind, can_play: bool, has_funding: bool) -> PageActions
```

`play` is `Available` when `can_play` is true, and `NotAvailable` when it is false. A curator page has `None`.

| Kind | `right` | `menu`, in this sequence |
| --- | --- | --- |
| Release | Library | PlayNext*, AddToQueue*, Download*, AddToPlaylist*, AutoBoost, SupportLinks†, Select*, ReverseOrder*, Share |
| Artist | Follow | PlayNext*, AddToQueue*, SupportLinks†, Share |
| Public playlist | Follow | PlayNext*, AddToQueue*, Download*, AddToPlaylist*, SupportLinks†, Select*, ReverseOrder*, Share |
| Personal playlist | None | PlayNext*, AddToQueue*, Download*, AddToPlaylist*, Select*, ReverseOrder* |
| Curator | Follow | SupportLinks†, Share |

\* only when `can_play` is true. † only when `has_funding` is true.

`FeedPageHeader.actions` becomes `PageActions`. Delete the old `More` value. Its menu is now the `menu` field.

### The Texts

The words are English, as each other text of the crate. The crate gives no date text. It gives each date as a Unix
time, and the app formats it in the language and the time zone of the reader (ADR 0142 R-PAGEHEADER-5 item 4, ADR 0085
R-DATE-1 item 1).

- `PageMetadataLine { words: String, date: Option<PageLineDate> }` and
  `PageLineDate { label: Option<String>, unix_secs: i64, part: PageDatePart }`. `PageDatePart` is `Year` or
  `MonthYear` (short month and year). A line has no date when the value is missing.
- `release_metadata_line(type_word: Option<&str>, release_date: Option<i64>) -> Option<PageMetadataLine>`: the words
  are the type word ("" with no type word), and the date is the release date with the part `Year` and no label. When
  the two values are missing, `None`.
- `artist_metadata_line(releases: Option<i64>) -> PageMetadataLine`: the words are
  `artist_row_line(KnownRole::Artist.screen_word(), releases)`, and there is no date. Thus "Artist · 14 releases",
  "Artist · 1 release", or "Artist" with no count above 0.
- `playlist_metadata_line(updated: Option<i64>) -> PageMetadataLine`: the words are `PLAYLIST_WORD`, and the date has
  the label "updated" and the part `MonthYear`. With no date, the words only.
- `page_metadata_text(line: &PageMetadataLine, date_text: Option<&str>) -> String`: the app gives its formatted date,
  and the function joins "words · label date". Thus "Album · 2025" and "Playlist · updated Dec 2025". With no words,
  the date only. With no date text or an empty date text, the words only.
- `page_total_text(durations: &[Option<i64>]) -> Option<String>`:
  - `None` for an empty list.
  - The count counts each entry: "1 track", "12 tracks".
  - The time adds only the known durations of 0 seconds or more (Open Point 3). The minutes are rounded to the
    nearest minute, and 30 seconds go up. A known total above 0 seconds and below 30 seconds gives "1 min".
  - The forms of ADR 0085 R-DATE-1 item 3: "48 min", "1 h 32 min", and "2 h" for an exact hour.
  - Examples: "12 tracks, 48 min", "24 tracks, 1 h 32 min". With no known duration, the count only: "3 tracks".
- `plain_description(text: Option<&str>) -> Option<String>` (R-PAGEHEADER-6 items 3 and 5):
  1. Change each `<br>`, `<br/>`, `<br />`, `</p>`, `</div>` and `</li>`, in any letter case, to a line break.
  2. Call `stophammer_parser::html::strip_html`.
  3. Change each no-break space (U+00A0) to a space. Trim each line. Remove the empty lines at the start and at the
     end. Keep a maximum of one empty line between two lines of text.
  4. Give `None` when the result is empty.

Add `stophammer-parser` to `api/Cargo.toml` with the same `git`, `rev` and `default-features = false` as
`feed/Cargo.toml`.

### Shuffle (Open Point 1)

`shuffle_order(count: u32, seed: u64) -> Vec<u32>` gives each index from 0 to `count - 1` one time, in a random
sequence. The app gives the seed from the random source of the system (ADR 0121 R-IO-1: the crate reads no system
state). The same seed gives the same sequence. Use SplitMix64 for the numbers and the Fisher-Yates shuffle. Do not add
a crate. The app starts the queue one time in this sequence. The crate has no shuffle mode.

### The Artist Play List (Open Point 2)

```rust
pub struct ArtistRelease { pub release_date: Option<i64>, pub items: Vec<FeedPageItem> }
pub fn artist_play_items(releases: Vec<ArtistRelease>) -> Vec<FeedPageItem>
```

The newest `release_date` comes first. A release with no date comes after each release with a date. Releases with the
same date keep their input sequence (stable sort). The items of each release keep their sequence. The app opens one
`FeedPage` for each release, and gives `FeedPageView.release.release_date` and the items of the rows. No new API
call is necessary.

### The Feed Page (`feed_page.rs`)

- `FeedPageHeader` gets `metadata_line: Option<PageMetadataLine>` and `description: Option<String>`.
  - Release: `release_metadata_line(type_word, feed.release_date)`.
  - Public playlist: `Some(playlist_metadata_line(feed.last_build_date.or(feed.newest_item_at)))`.
  - `description`: `plain_description(feed.description)`.
- `FeedPageView` gets `footer: Option<PageFooter>`, with `PageFooter { date: Option<i64>, total: String }`
  (R-PAGEHEADER-4 item 2).
  - `None` before the first feed answer, or when the page has no rows.
  - `date`: the `release_date` (Unix seconds) on a release with a date, else `None`. The app formats it.
  - `total`: `page_total_text` of the `duration_secs` of each row.
- `header.actions`: `page_actions(kind, can_play, has_funding)` as now, with the new type.

### The Binding (`ffi/src/api.rs`)

- Replace the binding enum `PageAction` with `PagePlay`, `PageRightIcon`, `PageMenuItem` and the record
  `PageActions`. `page_actions` gives `PageActions`.
- Add the fields to the binding `FeedPageHeader` and `FeedPageView`, and the record `PageFooter`.
- Add the records `ArtistRelease`, `PageMetadataLine` and `PageLineDate`, the enum `PageDatePart`, and these
  functions: `page_metadata_text`, `release_metadata_line`,
  `artist_metadata_line`, `playlist_metadata_line`, `page_total_text`, `plain_description`, `shuffle_order` and
  `artist_play_items`. Use `#[uniffi::export]`, `#[must_use]`, and the `#[expect(clippy::needless_pass_by_value,
  reason = "...")]` form of `ffi/src/station.rs` where clippy asks for it.

## Cases

- `api/cases/page-actions-cases.json`: write the cases again for the new result. Give one case for each kind with
  each value of `can_play` and `has_funding` (20 cases). Each case has `name`, `owner` ("musicindex ADR 0142
  R-PAGEHEADER-3"), `source` ("api task 031"), `kind`, `can_play`, `has_funding`, `play`, `right` and `menu`.
- `api/cases/page-header-cases.json` (new): one array for each function, with `name`, `owner`, `source`, the input
  and the expected result. It has a minimum of these cases:
  - `page_total_text`: 12 tracks of 240 s ("12 tracks, 48 min"), a total of 5520 s over 24 tracks ("24 tracks,
    1 h 32 min"), 7200 s ("2 h"), one track with no duration in a list of three, a list with no known duration
    ("3 tracks"), one track of 20 s ("1 track, 1 min"), 89 s and 90 s (rounding), and an empty list (null).
  - `page_metadata_text`: a release with a year, a release with no date, a release with no type word, a playlist
    with a date, a playlist with no date, a missing date text, an empty date text, and an artist line.
  - `release_metadata_line`, `artist_metadata_line` and `playlist_metadata_line`: each form above, and each form with
    no value.
  - `plain_description`: `<p>One &amp; two</p><p>Three</p>`, a text with `<br/>` and `&nbsp;`, a plain text, an
    empty text, a text of spaces and tags only, and null.
  - `shuffle_order`: count 0, count 1, and count 10 with two seeds. Give the sequence that the function returns
    as the expected value. The test also checks that each result has each index one time.
  - `artist_play_items`: three releases with the dates 2023, 2025 and none, and two releases with one date. The
    expected value is the track GUID sequence.
- `api/cases/feed-page-cases.json`: change the expected `actions` of each header to the new form, and add
  `metadata_line`, `description` and `footer` where the case compares the view. Add a description with HTML to one
  feed fixture.

## Acceptance Criteria

Mechanical (ADR 0142 "How This Decision Is Checked" items 1 to 5):

1. A crate test: `page_actions` gives `play`, `right` and `menu` for each kind and each flag (page action cases).
2. A crate test: `menu` has `AutoBoost` on a release and `SupportLinks` on each kind except the personal playlist
   when `has_funding` is true, and not as a row value (page action cases).
3. A crate test: `page_total_text` gives "12 tracks, 48 min", "24 tracks, 1 h 32 min" and the text of a list with a
   track with no duration (page header cases).
4. A crate test: `artist_play_items` gives the items of the newest release first (page header cases).
5. A crate test: `plain_description` gives the plain text of a text with HTML, and `None` for an empty text (page
   header cases).
6. The Swift runner and the Kotlin runner run `page-actions-cases.json` and `page-header-cases.json` through the
   binding (musicindex ADR 0117 R-CORE-5).
7. The gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh`.

Visual: none in this repository. ADR 0142 visual items 1 to 4 are app checks.

## Rules For The Delegate

- Write prose in Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree.
- Do not change files in other repositories.
- Use the Cargo target folder of the repository (`target/`) on disk. Do not put build output in `/tmp` or `$TMPDIR`.
- Do not touch the untracked `.claude/` folder.
- Do not make an architecture choice that this file does not give. Stop and report it.

## Report

The delegate reports the changed files, the result of each gate command, and each point where it did not follow
this file.

## Review

ChatGPT `gpt-6.1-sol` did the task. ChatGPT `gpt-6-astra` reviewed the diff (log
`20261212T141241Z-7.jsonl`). The main session read the diff and ran the gate.

1. Corrected. The break pass read `< 3<br>` as one tag, so `2 < 3<br>4` gave `2 4`. Now only a known break tag at a
   `<` changes, and other text stays. The case `less-than-before-break` gives `2 < 3\n4`.
2. Known limit, no change. `strip_html` of `stophammer-parser` stops a tag at the first `>`. Thus
   `<a title="a > b">Text</a>` gives `b">Text`. Stophammer strips its stored description with the same function,
   so the text of the node has the same result. A correction belongs in `stophammer-parser`, not in a changed copy in
   this crate.

Operator decisions, 2026-12-12 (ADR 0142, commit `2f82252`):

- Changed: the crate gives no date text. The footer date and the metadata line date are Unix times. The app
  formats each date in the language and the time zone of the reader (R-PAGEHEADER-5 item 4). The words stay English.
- The playlist update month comes from `last_build_date`, then from `newest_item_at`. `updated_at` is the time of
  the index, so it is not used.
- The total time rounds to the nearest minute. A known total below 30 seconds gives "1 min". Two exact hours give
  "2 h".
- A curator page has no Play and no Shuffle (`PagePlay::None`). ADR 0142 does not name the curator page.
- The menu items that play or select tracks are only in the menu when the page can play.

The four choices after the first are accepted with no change.
