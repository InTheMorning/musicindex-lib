# Station Row Task 001: The State Of A Station Row

Owner: musicindex ADR 0140 R-STATION-2 items 2 and 4, and R-STATION-5 items 3, 4, 6, 8, 9 and 10 (musicindex commit
`d134cf1`). The field for the show page has the owner musicindex ADR 0172 R-PUSH-11 item 11.

## Goal

The station list gives the second line of each station row. It reads the feeds again each 60 s while the list shows.
The feed page tells if its feed has a live item.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and `/home/citizen/.agents/skills/rust-dev/SKILL.md` first.
- Write each comment and case name in Simplified Technical English.
- Do not commit, push or change a file outside this repository.
- Do not change `docs/`, `AGENTS.md`, `.claude/` or `.mcp.json`. The main session changes them.
- `/tmp` uses memory. Put large files in `target/`. Delete your temporary files at the end.
- Change only the lines that the task needs. Do not move or format other code.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Station list | extend | `api/src/station.rs` | It owns the rows and the reads. |
| Start time text | reuse | `api/src/start_time.rs` | It gives the forms of ADR 0172 R-PUSH-11 item 2. |
| Read interval | reuse | `api/src/live_tab.rs` | `READ_INTERVAL_MS` is the 60 s of R-LIVETAB-2 item 2. |
| Request state | reuse | `api/src/request.rs` | It has the pause, the wake time and the failures. |
| Feed page | extend | `api/src/feed_page.rs` | It has the feed answer. |
| Texts | extend | `language/src/lib.rs` | It has the message list and the two Fluent files. |
| Station binding | extend | `ffi/src/station.rs` | It changes only the types. |
| Station cases | extend | `api/cases/station-cases.json` | The Rust, Swift and Kotlin runners use this file. |
| Feed page cases | extend | `api/cases/feed-page-cases.json` | The three runners use this file. |

## Change 1: The Selection (R-STATION-2 item 4)

In `feed_station_state`, select the saved item. There are two exceptions:

- The saved item has the status `ended` and a different item has the status `live`. Use the `live` item.
- The feed does not have the saved item. Use the first `live` item, then the first `pending` item.

A saved item with the status `pending` stays selected when a different item is `live`. Put the selection in one
private function, because change 2 also uses it.

## Change 2: The Row State (R-STATION-5 items 3, 6 and 9)

Add this public enum in `api/src/station.rs`, and export it from the crate as the other station types:

```rust
pub enum StationRowState {
    LiveNow,
    Next { start_unix: i64 },
    Stream,
    OffAir,
}
```

Add two fields to `StationRow`:

- `row_state: Option<StationRowState>`: the state of the second line. `None` is a row with no second line. The app
  gives **Playing** itself.
- `live_item_guid: Option<String>`: the GUID of the live item that `candidates` belongs to. `None` for a typed station
  and for a feed station with no candidates.

`row_state` of a typed station is always `Stream`. For a feed station, use the first line that applies:

1. No good answer came: `None`. An answer with the status 404 is an answer with no live item.
2. The selected item of change 1 has `in_now_view`: `LiveNow`. This applies also when the item has no stream.
3. One item or more of the feed has `in_upcoming_view` and a `scheduled_start` that is later than the current Unix
   time: `Next` with the earliest of these starts. This applies also when no item has a stream.
4. The station has one candidate or more: `Stream`.
5. `OffAir`.

Keep all starts that a feed answer gives, and compare them with the current time in `row()`. A start that passes thus
goes away at the next clock event with no new answer.

The current Unix time comes from the events. Add `unix_secs: i64` to `StationEvent::Open`, `StationEvent::Play` and
`StationEvent::Clock`, as `LiveTabEvent` has. Do not read a system clock.

A new read and a failed read keep the earlier values of the row. During a new read and after a failure, these fields
keep the values of the last good answer: `row_state`, `live_item_guid`, `candidates`, `versions`, `live_values`,
`can_play` and `shows_live_dot`.

The field `state` does not change its meaning. It is the state of the last read: `Loading` during a read, and `Failed`
after a failure. The two apps use it to end the wait for a play. Write this in its doc comment. A failed read with a
play does not give `StationResult::play`.

Keep the last good answer and the last failure of a station apart. A good answer removes the failure. `Delete` removes
both.

## Change 3: The Read Each 60 s (R-STATION-2 item 2)

- `Open` starts a read of each feed station, as now. It also starts the refresh: it keeps the time of this round and
  gives `ListEffect::WakeAt` with the time of the round plus `READ_INTERVAL_MS`.
- A `Clock` while the list shows, at that time or later, starts a new round: a read of each feed station with no read
  in progress, the new time and a new `WakeAt`. A `Clock` before that time starts no read and gives no refresh wake.
  Each `WakeAt` of the app is a separate timer, so one round gives one refresh wake.
- `Close` ends the refresh. A `Clock` after `Close` starts no read and gives no refresh wake.
- `Play` with a closed list reads only its station. It does not start the refresh.
- With no feed station in the list, `Open` and `Clock` give no refresh wake and start no read. When the first feed
  station comes while the list shows, `AddFeed` or `Restore` gives the refresh wake. Its time is the last round time
  plus the interval. Without this wake, the app sends no `Clock` and the refresh does not start.
- While the list shows, `AddFeed` and `Restore` of a feed station start its read immediately.
- A 429 pause keeps its own wake time and its own rules.

## Change 4: The Texts (R-STATION-5 items 4 and 8)

Add to `language/`:

| Key | English | French |
| --- | --- | --- |
| `station-next` | `Next: { $start }` | `Prochaine diffusion : { $start }` |
| `station-stream` | `Stream` | `Flux audio` |

Use the space before the colon that the other French texts use. Add two public functions in `api/src/station.rs`:

- `station_next_text(start: &StartTime, language: Language) -> String`: the text with `start_time_text` in `$start`.
- `station_stream_text(language: Language) -> String`.

## Change 5: The Show Page (ADR 0172 R-PUSH-11 item 11)

Add `has_live_item: bool` to `FeedPageView`. It is `true` when the first feed answer has one entry or more in
`live_items`, with each status. It is `false` before the first answer. It does not depend on the explicit filter. The
feed route gives `live_items` with no `include`, so the request does not change.

## Change 6: The Binding

In `ffi/`, add `StationRowState`, the two row fields, the three `unix_secs` fields, `station_next_text`,
`station_stream_text` and `FeedPageView.has_live_item`. The functions take the language as the other functions of the
file do. Give the two row fields `#[uniffi(default = None)]` and `has_live_item` `#[uniffi(default = false)]`. Update
`add_page` in `ffi/src/library.rs`. Add doc comments. If `wasm/` or a different crate uses a changed type, update it.

## Cases

Add the new fields to the Rust, Swift and Kotlin runners. The JSON names are `row_state` (`null`, or an object with
`type` = `live_now`, `next`, `stream` or `off_air`, and `start_unix` for `next`), `live_item_guid`, `unix_secs` and
`has_live_item`. Correct an existing case only where a rule of this file changes its result.

Add cases in `api/cases/station-cases.json` for:

- Check 10: a saved `ended` item with a different `live` item, a saved `pending` item with a different `live` item, and
  a saved `ended` item with no `live` item.
- Check 11: no item has a stream and no next show, with no play action and `off_air`.
- Check 17: `live_now` with a stream, `live_now` with no stream and `can_play` false, `live_now` not given when only a
  different item has `in_now_view`, `next` with the earliest of two starts, a start in the past, a start equal to the
  current time, a next show with no stream, an item with no `scheduled_start`, a start that passes at a `clock`, an
  `ended` item with a stream, a typed station, no first read, a first read that fails, a read in progress after a good
  one, a failed read after a good one, and a 404 after a good one.
- The refresh: the wake of `open`, a `clock` before the time, a `clock` at the time with the new requests and the new
  wake, a `clock` after `close`, `play` with a closed list, a second `open` before the first wake, a 429 pause during a
  round, and `restore` while the list shows.
- A play that joins a refresh read, and a play whose read fails after a good answer.

Add cases in `api/cases/feed-page-cases.json` for a feed with an `ended` live item, an empty `live_items` and an absent
`live_items`. Add text cases for `Next:` and `Stream` in English and French, in the place where the start time texts
have their cases, through the Rust, Swift and Kotlin runners.

## Checks

Mechanical:

1. In `language/`, `api/`, `ffi/` and each other crate that you change: `cargo build`, `cargo test`,
   `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check`.
2. The case files are valid, and `cargo test` runs each new case.

The main session runs the Swift and Kotlin runners, the library size and the lowest Rust version.

Visual: none. The two apps own the look of the row.

## Report

Give the list of the changed files, the result of each check, each existing case that you changed with its reason, and
each rule that you could not obey.
