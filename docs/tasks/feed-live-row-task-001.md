# Feed Live Row Task 001: The Live Row Of The Feed Page

Owner: musicindex ADR 0140 R-LIVEROW-1 and its mechanical check 18 (musicindex commit `d7621ec`). The bell field has
the owner musicindex ADR 0172 R-PUSH-11 item 11.

## Goal

The feed page gives one live row: its state, its title, its live item GUID, its stream and its texts. The page reads
the live items again each 60 s.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and `/home/citizen/.agents/skills/rust-dev/SKILL.md` first.
- Write each comment and case name in Simplified Technical English.
- Do not commit, push or change a file outside this repository.
- Do not change `docs/`, `AGENTS.md`, `.claude/` or `.mcp.json`. The main session changes them.
- `/tmp` uses memory. Put large files in `target/`. Delete your temporary files at the end.
- Change only the lines that the task needs. Do not move or format other code or other cases. Do not write a case file
  again with a JSON serializer, because that changes the text of the other cases.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed page | extend | `api/src/feed_page.rs` | It has the feed answer and the page requests. |
| Row state and stream of a live item | extend | `api/src/station.rs` | `StationRowState`, `FeedAnswer`, `station_playback` and `FeedStationState` have the rules. |
| Start time text | reuse | `api/src/start_time.rs` | `station_next_text` uses it. |
| Read interval | reuse | `api/src/live_tab.rs` | `READ_INTERVAL_MS` is the 60 s. |
| Request state | reuse | `api/src/request.rs` | It has the pause, the wake time and the failures. |
| Texts | extend | `language/src/lib.rs` | It has the message list and the two Fluent files. |
| Feed page binding | extend | `ffi/src/api.rs` | It changes only the types. |
| Station binding | extend | `ffi/src/station.rs` | It has the text functions and `FeedStationState`. |
| Feed page cases | extend | `api/cases/feed-page-cases.json` | The Rust, Swift and Kotlin runners use this file. |

## Change 1: The Row

Add this type and the field `live_row: Option<FeedLiveRow>` of `FeedPageView`:

```rust
pub struct FeedLiveRow {
    /// `LiveNow` or `Next`. The app gives **Playing** from its player.
    pub state: StationRowState,
    pub live_item_guid: String,
    pub title: String,
    /// The stream that the app plays. `None` gives a row with no button.
    pub stream: Option<FeedStationState>,
}
```

Use the first line that applies:

1. One item or more has `in_now_view`: the first of them in node order, with `LiveNow`.
2. One item or more has `in_upcoming_view` and a `scheduled_start` later than the current Unix time: the item with the
   earliest start, with `Next`. For equal starts, use the first in node order.
3. No row.

`stream` is the result of `station_playback` for a `LiveNow` item with one candidate or more. It is `None` for a
`LiveNow` item with no candidate and for each `Next` item.

`live_row` is `None` in these conditions:

- The page kind is not `Release`. A show page also has the kind `Release`.
- The page has a `track_guid`.
- The page is withheld.
- No good feed answer came.

Do not write the rule for the next show two times. Put it in one `pub(crate)` function in `station.rs`, and use that
function also in `FeedAnswer::row_state`. The behavior of the station list does not change.

`has_live_item` keeps its rule. It now uses the last good answer for the live items.

## Change 2: The Current Time

Add `unix_secs: i64` to `FeedPageEvent::Response`, `FeedPageEvent::Clock` and `FeedPageEvent::AppResumed`. The page
keeps the last value. Do not read a system clock. `Open` does not change, because row targets make it with no clock.

A start that passes thus goes away at the next event with a time, and no new answer is necessary.

The Library uses `FeedPage::without_information` in `api/src/library/new_items.rs`. That page needs no live row and
starts no live read. Give it `unix_secs: 0` with a short comment that gives the reason.

## Change 3: The Read Each 60 s

The page needs a live read when all these conditions are true:

- The page can have a live row (change 1) and `read_information` is `true`.
- The last good answer has an item with `in_now_view`, or an item with `in_upcoming_view` and a `scheduled_start`. A
  start that passed also counts here. The node keeps such an item in the view for a time, and the show can then become
  live.

Rules:

- The first feed answer that gives this condition gives one `ListEffect::WakeAt` with the time of the answer plus
  `READ_INTERVAL_MS`.
- A `Clock` or an `AppResumed` at that time or later starts a live read and gives one new `WakeAt` with its own time
  plus the interval. If the earlier live read did not end, do not start a second one, but give the new `WakeAt`.
- A `Clock` before that time gives no refresh wake and starts no live read.
- A `Clock` while the app is paused starts no live read and gives no refresh wake. `AppResumed` then finds the read due.
- Each `WakeAt` is a separate timer in the app. Thus one round gives one refresh wake.
- The live read uses its own `PagedRequest`. Its URL is the feed route of the page group with no `include` and no
  other parameter. It replaces only the live items. It does not change the rows, the header, the Information data or
  the other requests, and it does not change `FeedPageView::state`.
- A status 404 is an answer with no live item, as for a station.
- A failure, an unreadable body and a network failure keep the earlier live items. The next round reads again.
- A 429 pause uses the rules of `Requests`. The live read counts as a waiting request, so it gets the pause wake.
- When a good answer no longer gives the condition, the refresh ends: the next `Clock` gives no wake and no read.
- `Closed` and an `Open` of a different page end the refresh. A late response of the old page does nothing.
- A change of `show` in `ExplicitItems` makes a new page, as now. Its first feed answer starts the refresh again.

The live read can run at the same time as a track request. `sending` thus must find the correct request.

## Change 4: The Texts

Add the key `station-live-now` to `language/`: `Live now` in English and `En direct` in French. Add
`station_live_now_text(language: Language) -> String` in `api/src/station.rs`, adjacent to `station_stream_text`. The text
of `Next` is `station_next_text`, with no change.

## Change 5: The Binding

In `ffi/`, add the record `FeedLiveRow`, the field `FeedPageView.live_row` with `#[uniffi(default = None)]`, the three
`unix_secs` fields and `station_live_now_text`. Update `add_page` in `ffi/src/library.rs`. Add doc comments. If `wasm/`
or a different crate uses a changed type, update it.

## Cases

The JSON names are `live_row` (`null`, or an object with `state`, `live_item_guid`, `title` and `stream`) and
`unix_secs`. Use the JSON form of `row_state` in the station cases for `state`, and the form of the station playback
cases for `stream`. A runner compares `live_row` only when the expected view has the key. A response, clock or resume
event with no `unix_secs` has the value 0, so the existing cases do not change. Update the Rust, Swift and Kotlin
runners. The Swift and Kotlin runners need `body` or `body_text` in each response event.

Add cases in `api/cases/feed-page-cases.json`:

- Check 18: a live item, a pending item with a future start, a pending item with a past start, and no live item. The
  last two give no row.
- A live item with no playable stream, and a live item with an alternate enclosure.
- Two live items, a live item with a pending item, two future starts with the earliest second, and a start that is
  equal to the current time.
- An item with the status `live` and `in_now_view` `false`: no row, but `has_live_item` is `true`.
- A withheld page, a page with a `track_guid`, and a page of each other kind that can have live items: no row and no
  refresh wake.
- A show page (group podcast).
- The refresh: the first wake, a `clock` before the time, a `clock` at the time with the URL and one wake, an answer
  that changes `Next` to `LiveNow` after the start passed, an answer that ends the refresh, a network failure, a 500,
  a 404, a 429 with its pause, a `clock` during an app pause and the resume after it, a `clock` after `closed`, and a
  live read during a track request. Prove that the page rows and `state` stay the same.

Add the text of `station_live_now_text` in English and French where `station_stream_text` has its cases, for the three
runners.

## Checks

Mechanical:

1. In `language/`, `api/`, `ffi/` and each other crate that you change: `cargo build`, `cargo test`,
   `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check`.
2. The case files are valid, and `cargo test` runs each new case.
3. `git diff` shows no change in an existing case, except where a rule of this file changes its result.

The main session runs the Swift and Kotlin runners, the library size and the lowest Rust version.

Visual: none. The two apps own the look of the row.

## Report

Give the list of the changed files, the result of each check, each existing case that you changed with its reason, and
each rule that you could not obey.
