# Stream Task 002: The Station Name Is The Fallback Title

Owners: Rainbrook ADR 0028 item 4 and Rainbrook ADR 0058 items 38 to 46 for the title. musicindex ADR 0117 R-CORE-1 for
the functions. The orchestrator session sent the task on 2026-12-23.

Operator choice, 2026-12-23: a station with no track shows the name of the station and not "Rainbrook", because the
name tells the listener what plays.

## Goal

The app gives the fallback title, which is the name of the station. The title sequence does not change: the track, then
the title of the station identity, then the fallback title.

## Rules

1. Remove `DEFAULT_TITLE` from `stream/src/track_lines.rs` and `track_lines_default_title` from `ffi/src/stream.rs`.
   `DEFAULT_NOW_PLAYING_ARTIST` ("Live radio") and its binding function stay.
2. The lines of "no track" are `None`. No code finds "no track" with a comparison of titles.
3. `TrackLines::select(relay: Option<&TrackDisplay>, icy: Option<&IcyTrack>, fallback_title: &str) -> Option<Self>`:
   - With no relay track and no ICY track, the result is `None`.
   - A relay track has priority over the ICY track, as before.
   - A relay track with an empty title and no artist, artwork, album or date is "no track": the result is `None`.
     Before this change its lines were equal to the default lines, so the identity title replaced them. That stays.
   - A relay track with an empty title and one of these values gets `fallback_title`.
4. `TrackLines::with_station(lines: Option<Self>, station: Option<&StationIdentity>, value_ended: bool,
   fallback_title: &str) -> Self` is an associated function:
   - With a station and `value_ended`, the result has only a title: the identity title, else `fallback_title`.
   - Else `Some` lines stay as they are, also when their title is equal to `fallback_title`.
   - `None` lines give only a title: the identity title, else `fallback_title`.
5. `IcySync::lines(&self, fallback_title: &str) -> Option<TrackLines>`.
6. `DisplaySession::view(&self, fallback_title: &str) -> DisplayView`. The constructor does not change. The session
   keeps no name, so a new name of the station applies at the next view. `lines` and `shown` are `None` with no track.
   `update` compares the shown track before and after with one constant empty text, in a private helper.
   Remove each test in `view` that `TrackLines::select` makes superfluous.
7. The binding functions in `ffi/src/stream.rs` have the same arguments and results: `track_lines_select`,
   `track_lines_with_station`, `IcySync::lines` and `DisplaySession::view`. A text argument is `String` or `&str`, as the
   module does now for the same kind of function.
8. Correct each doc comment and each doc example that the change makes incorrect.

## Tests

The case files run in `stream/tests/stream_cases.rs`, `ffi/tests/swift/stream/main.swift` and
`ffi/tests/kotlin/stream/StreamCases.kt`. Change the three runners.

1. `stream/cases/track-lines-cases.json`: each case of `select` and `with_station` gets `fallback_title`. Use the station
   name "Radio Test". A result or an input of "no track" is `null`. The section `defaults` keeps only
   `now_playing_artist`.
2. The cases cover:
   - No track gives `null` in `select`, and the fallback title in `with_station` with no station and with a station that
     has no title.
   - An empty relay title with an artist gives the fallback title and the artist.
   - An empty relay title with no other value gives `null`.
   - An ended value with a station that has no title gives the fallback title.
   - The identity title wins over the fallback title, with no track and with an ended value.
   - A track with no artist whose title is equal to the fallback title stays, when the identity has a different title.
3. `stream/cases/icy-sync-cases.json`: the steps `lines` and `station_lines` get `fallback_title`. Change an expected
   value only where rule 3 or rule 5 requires it.
4. `stream/cases/display-session-cases.json`: each session gets `fallback_title`. Add one session with an empty relay
   title and an artist, and one session with an empty relay title and no other value.
5. Keep the format and the key sequence of each JSON file, so that the diff shows only the changed lines.

## Files

- Change: `stream/src/track_lines.rs`, `stream/src/icy_sync.rs`, `stream/src/display_session.rs`,
  `stream/tests/stream_cases.rs`, the three case files, `ffi/src/stream.rs`, the Swift runner and the Kotlin runner.
- Do not change `AGENTS.md`, this file or a different repository. Do not commit.
- Write comments with the skill `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Put temporary build files only in `target/`.

## Decisions

1. `None` is the form of "no track", and not a flag in `TrackLines`. The compiler then makes each app handle it, and
   `DisplayView.lines` had this form before.
2. An empty relay title with an artist gets the fallback title also when the identity has a title. This is the behavior
   from before the change.
3. A live item keeps its own title, feed title and cover in the app. The crate does not know the live item.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Track lines | extend | `stream/src/track_lines.rs` | The two functions take the fallback title. |
| ICY sync | extend | `stream/src/icy_sync.rs` | `lines` calls `TrackLines::select`. |
| Display session | extend | `stream/src/display_session.rs` | `view` gives the lines. |
| Stream binding | extend | `ffi/src/stream.rs` | The binding exports the functions. |

## Acceptance Criteria

Mechanical: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt -- --check`,
`ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass. No code has `DEFAULT_TITLE` or `track_lines_default_title`.

Visual: none in this repository. Each app examines its own screens.
