# Feed Live Row Task 002: The Play Item Of The Live Row

Owner: musicindex ADR 0140 R-LIVEROW-1 items 2, 4 and 8, and musicindex ADR 0172 R-PUSH-11 item 1.

## Goal

The live row of a feed page gives the item that the app plays, and the data that identifies the stream of a **Next**
row. An upcoming row of the Live tab has no **Play**.

Operator choice: none. These are choices of the `lib` session from three review findings:

- The field `stream` goes away. A stream on a **Next** row with the old name would give a button in an app that did not
  change its code. The new names make each app change its code.
- `can_play` has the rule for an upcoming row, so that the two apps do not each have it.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and `/home/citizen/.agents/skills/rust-dev/SKILL.md` first.
- Write each comment and case name in Simplified Technical English.
- Do not commit, push or change a file outside this repository.
- Do not change `docs/`, `AGENTS.md`, `README.md` files, `.claude/` or `.mcp.json`. The main session changes them.
- `/tmp` uses memory. Put large files in `target/`. Delete your temporary files at the end.
- Change only the lines that the task needs. Edit the case files as text. Do not write a case file again with a JSON
  serializer, because that changes the text of the other cases.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Row of a live item | extend | `api/src/live_tab.rs` | `row` makes a `LiveTabRow` from an index item. |
| Live row of the feed page | extend | `api/src/feed_page.rs` | `FeedLiveRow` and `live_row` are here. |
| Media of a live item | reuse | `api/src/station.rs` | `live_item_media` gives the candidates. |
| Live row binding | extend | `ffi/src/api.rs` | It changes only the types. |
| Feed page cases | extend | `api/cases/feed-page-cases.json` | The Rust, Swift and Kotlin runners use this file. |
| Live tab cases | extend | `api/cases/live-tab-cases.json` | The Rust, Swift and Kotlin runners use this file. |

## Change 1: The Fields Of The Live Row

`FeedLiveRow` keeps `state`, `live_item_guid` and `title`. Remove `stream`. Add these fields:

```rust
/// The media candidates of the live item, also for `Next`. The app compares them with the stream of its player.
/// They give no play button.
pub candidates: Vec<MediaCandidate>,
/// The item for the player. `None` gives a row with no play button.
pub play_item: Option<LiveTabRow>,
```

- `candidates` is the first list of `live_item_media` for the item of the row. It can be empty.
- `play_item` is `Some` only for `LiveNow` with one candidate or more.

`play_item` comes from the function `row` of `live_tab.rs`. Do not write its rules again. Add one `pub(crate)` function
in `live_tab.rs` that makes a `LiveItemListResponse` from the `LiveItemResponse` and its feed, and gives it to `row`:

- The feed gives `feed_guid`, `feed_title` and `feed_image_url`.
- `explicit` is true when the item or the feed is explicit. Use `is_explicit` of `list_filter.rs`.
- The section is `LiveNow`, `shows_live_dot` is true (R-LIVEROW-1 item 9 uses the view, not the status), and `group` is
  the route group of the page.
- `added` is false, because the page does not know the station list. Say this in the doc comment of `play_item`.

## Change 2: An Upcoming Row Has No Play

In `row`, `can_play` is true when the row has a candidate and its section is not `StartingSoon`. The fields `stream_url`,
`candidates` and `versions` do not change. Change the doc comment of `can_play` in `api/` and `ffi/`, and name musicindex
ADR 0172 R-PUSH-11 item 1.

## Change 3: The Binding

Make the same change of `FeedLiveRow` in `ffi/src/api.rs`, with the conversions that exist. Update the Rust, Swift and
Kotlin runners. The JSON of `play_item` has the same form as a row in `live-tab-cases.json`: use the existing functions
`liveRow` in Swift and Kotlin. The Rust runner of the feed page cases must also compare `versions`, `live_values`,
`added` and `is_explicit`. If the Swift and Kotlin functions do not give these fields, add them for `play_item` only.
The three runners must compare the same keys.

## Cases

Change each expected `stream` of a live row to `candidates` and `play_item`. Add these cases:

- Feed page: a **Next** row with a stream has its `candidates` and `play_item` `null`.
- Feed page: a **Live now** item with no playable candidate has empty `candidates` and `play_item` `null`.
- Feed page: an explicit item in a feed that is not explicit, and an item with no explicit mark in an explicit feed. Each
  gives `is_explicit` true in `play_item`. The view must not be withheld.
- Feed page: a show page (group `podcast`), with a feed image, a scheduled start, a scheduled end, a live value and an
  alternate enclosure.
- Live tab: a **Starting soon** row with a stream has its `candidates` and `can_play` false, in **Music** and in
  **Podcasts**. In the same case, a **Live now** row with a stream has `can_play` true.

A case that exists can get the new expected value instead of a new case.

## Checks

Mechanical:

1. In `api/`, `ffi/` and each other crate that you change: `cargo build`, `cargo test`,
   `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check`.
2. `git diff` shows no change in an existing case, except where a rule of this file changes its result.

The main session runs the Swift and Kotlin runners, the library size and the lowest Rust version.

Visual: none. The two apps own the look of the row.

## Report

Give the list of the changed files, the result of each check, each existing case that you changed with its reason, and
each rule that you could not obey.

## Review Results With No Change

An Astra review of the diff gave two results. The main session kept the code:

- `play_item` uses the title, the image and the explicit mark of the first feed answer, as the page header does. A live
  read replaces only the live items (task 001, change 3).
- The Swift and Kotlin runners do not compare `rel` of a media candidate. This limit was there before this task.
