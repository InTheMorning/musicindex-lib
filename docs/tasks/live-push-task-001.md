# Live Push Task 001: The Service, The Notified Feeds And The Bells

Owner: musicindex ADR 0172 R-PUSH-2 items 2 to 4, R-PUSH-7 items 1 to 10 and R-PUSH-9. The registration steps are not a
part of this task, because their contract is not ready.

## Goal

1. The service list has the optional field `push`.
2. The Library gives the feeds of the followed artists for the push, also after a restart and with a saved filter.
3. One new object keeps the choices of the person. It gives the state of each bell and switch and the notified feeds.

## Files to read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for each comment and text
- `/home/citizen/build/musicindex/docs/adr/0172-a-node-service-sends-the-live-now-push.md`, R-PUSH-2, R-PUSH-7 and R-PUSH-9
- `node/src/lib.rs`, `node/tests/node_cases.rs`, `node/cases/node-cases.json`, `ffi/src/node.rs`
- `api/src/library/followed.rs`, `api/src/library/stored.rs`, `api/src/library/mod.rs`, `ffi/src/library.rs`
- `api/src/station.rs` (`StationList::read`, `to_json`, `StationListView.feed_guids`) and `ffi/src/station.rs`
- `api/tests/library_cases.rs`, `api/cases/library-public-cases.json`
- the runners in `ffi/tests/swift` and `ffi/tests/kotlin` for `node`, `library` and `api`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Service list | extend | node/src/lib.rs | One more optional base. |
| Followed feed read | extend | api/src/library/followed.rs | It has the feeds of each follow. It gets a read with no saved filter. |
| Follow list and its file | extend | api/src/library/stored.rs | R-PUSH-9 item 2 permits no second list of follows. |
| Station feeds | reuse | api/src/station.rs | `StationListView.feed_guids` has no typed station. |
| Private key test | reuse | api/src/url.rs | `is_private_key`. |
| Push choices | new | api/src/push.rs | Searched `api/src/station.rs`, `api/src/live_tab.rs` and `api/src/library`. No component keeps a choice for each feed. |

## Part 1: `node/`

Add `Service::Push`, `ServiceList.push: Option<String>` and `Services.push: Option<String>`, and the same in
`ffi/src/node.rs`. The base `push` uses the check of the other bases, so a bad value gives a bad list. `Overrides` does
not change. A comment at `Services.push` says that ADR 0172 R-PUSH-2 item 4 gives no override. A node with no list
gives `None`.

Cases in `node/cases/node-cases.json`: a list with `push` and a slash at the end, a list with `push` null, a list with a
bad `push` text, a list with a number as `push`, and services with `push`. One services case overrides each other
service, and `push` stays the value of the list. Update the three case runners.

## Part 2: the feeds of the followed artists

In `api/src/library`:

```rust
/// One feed of a followed artist for the push (musicindex ADR 0172 R-PUSH-7)
pub struct LibraryPushFeed { pub feed_guid: String, pub explicit: Option<bool> }

LibraryEvent::PushArtists { on: bool, now_ms: u64, unix_secs: i64 }

LibraryView.artist_push_feeds: Vec<LibraryPushFeed>
LibraryView.artist_push_feeds_known: bool
```

Rules:

1. Only `ArtistName` and `ArtistPublisher` follows give push feeds. A release, playlist or curator follow gives none.
2. The feeds are the feeds that `live_feeds` collects for the follow (`followed_feeds_by_follow`), but with no saved
   filter. The flag comes from `explicit` of a by-name row, from `remote_explicit` of a publisher link, and from
   `explicit` of the publisher feed for its own GUID. A null flag stays `None`. When a GUID occurs two times,
   `Some(true)` has priority, and then `Some(false)`.
3. The follow file keeps the push feeds of each follow, beside `knownGuids`, with the key `pushFeeds`. A file without the
   key reads as "not known". An unreadable value also reads as "not known", and the other fields stay. A follow with no
   push feeds writes no key. The present file texts stay equal when no push feeds exist.
4. A complete unfiltered read of a follow replaces its push feeds and gives `SaveFollows` when they change. A failed or
   incomplete read keeps the earlier push feeds. An unfollow removes them.
5. The normal read of an `ArtistPublisher` follow uses no saved filter, so it always gives the push feeds. The normal
   by-name read of an `ArtistName` follow gives them only when it had no filter parameter.
6. When `PushArtists` is on, each `ArtistName` follow whose normal read had a filter gets a second by-name read
   with only `artist_key`. This read starts after the normal read of that follow is complete and recorded. It also
   starts when the saved filter lets no row through and the normal read sends no request. The second read changes only the push
   feeds. It does not change `followed_feeds`, `followed_feeds_by_follow`, the new items or `knownGuids`.
   When the second read fails, the follow counts as failed, but the result of the normal read stays.
7. With `PushArtists` off, there is no second read.
8. When `PushArtists` changes to on, the crate reads immediately only what is missing. If no full read is done, it starts a
   full read. If a read is open, that read gets the second reads that are missing. If the last read is done, only the
   second reads run, and the normal reads do not run again. The same value again does nothing. When no push feed read is
   missing, no request starts. A paused app sends no request before `AppResumed`, as at present.
9. A follow with a private key (`is_private_key`) sends no read and gives no push feed. A private feed GUID is
   never in `artist_push_feeds`.
10. `artist_push_feeds` has the sequence of the follows, with no duplicate GUID (the flag rule of item 2 applies).
    `artist_push_feeds_known` is `true` when each artist follow with no private key has known push feeds. No artist
    follow gives `true`.

A clean form for item 6 is a list `push_done` of the follows that have an unfiltered result of this read. `start` clears
it. `drive` examines it after `done`.

## Part 3: `api/src/push.rs`

```rust
//! The bells and switches of the live push (musicindex ADR 0172 R-PUSH-7).

/// The data that the other models and the phone give
pub struct PushInputs {
    /// The node has a push sender (`Services.push`).
    pub node_has_push: bool,
    /// The system permission for notifications is on.
    pub is_allowed: bool,
    pub show_explicit: bool,
    /// `StationListView.feed_guids`.
    pub station_feeds: Vec<String>,
    /// `LibraryView.artist_push_feeds`.
    pub artist_feeds: Vec<LibraryPushFeed>,
}

pub enum PushEvent {
    Inputs { inputs: PushInputs },
    SetStations { on: bool },
    SetArtists { on: bool },
    SetBell { feed_guid: String, on: bool },
}

pub struct PushView {
    pub node_has_push: bool,
    pub stations_on: bool,
    pub artists_on: bool,
    /// The GUIDs for the push sender, with no duplicate.
    pub notified_feeds: Vec<String>,
}

pub struct PushReadError;

impl PushChoices {
    pub fn new() -> Self;                                  // Two switches off, no bell choice
    pub fn read(json: &str) -> Result<Self, PushReadError>;
    pub fn to_json(&self) -> String;                       // {"stations":false,"artists":false,"bells":{}}
    pub fn update(&mut self, event: PushEvent) -> bool;    // true: the app saves to_json
    pub fn view(&self) -> PushView;
    pub fn bell(&self, feed_guid: &str) -> Option<bool>;   // None: the row shows no bell
}
```

Rules:

1. The JSON keeps the two switches and the choice of each bell. It does not keep the inputs. A missing key is its
   default value. Bells are sorted by GUID.
2. `update` gives `true` only when the stored choices change. `Inputs` always gives `false`.
3. The notified feeds have this sequence: each feed with its bell choice on, then the station feeds when the station
   switch is on, then the artist feeds when the artist switch is on. A feed with its bell choice off is never there.
4. With `show_explicit` off, an artist feed with the flag `Some(true)` is not there. A feed that is also a station feed
   stays, also when the station switch is off, because the person added that station. `None` and `Some(false)` stay.
   The setting does not change the other two groups.
5. A private GUID (`is_private_key`) and an empty GUID have no bell, and they are never in the notified feeds.
   `SetBell` for such a GUID changes nothing.
6. With `node_has_push` off, `bell` gives `None`. With `node_has_push` or `is_allowed` off, `stations_on` and
   `artists_on` are `false` and `notified_feeds` is empty. With only `is_allowed` off, `bell` gives `Some(false)`.
   The stored choices stay in both conditions.
7. `bell` gives `Some(true)` when the feed is in the notified feeds, and `Some(false)` for each other feed.
8. Before the first `Inputs`, each input is `false` or empty.

The documentation of `SetStations`, `SetArtists` and `SetBell` says that the app asks for the system permission first and
sends no event after a refusal (R-PUSH-7 items 11 and 12). The documentation of `artists_on` says that the app gives it to
`LibraryEvent::PushArtists`. Do not add a text for the person. The words are open in the ADR.

Use the usual re-exports in `api/src/lib.rs`. If the names `PushInputs`, `PushEvent` or `PushView` exist already, stop and
report.

## Binding

`ffi/src/push.rs` gives the same types and the object `PushChoices` with `new`, `read`, `to_json`, `update`, `view` and
`bell`. Use the form of `StationList` in `ffi/src/station.rs`. `ffi/src/library.rs` gets the event, the record and the two
view fields. A binding changes only types.

## Cases

The Rust test, the Swift runner and the Kotlin runner run each case.

- `api/cases/push-cases.json`, a new file. Each case has an optional stored JSON text, events, and the expected results,
  view, bells and JSON text. Cover each rule of Part 3. Include an unreadable JSON text, a bell off with its switch on,
  a bell on with its switch off, a bell on for an explicit artist feed, a feed in the three groups, a private station
  feed, a private artist feed, and each combination of the node and the permission.
- `api/cases/library-public-cases.json`: cases for each rule of Part 2. Compare the view fields only when the case has
  them, as the present code does for `followed_feeds_by_follow`.
  Include a restart with a stored file, a filter that lets no row through, a switch
  that changes to on during a read and after a read, a failed second read, and a second page of the second read.
- One Rust test connects the parts: a `StationList` with one typed station and one feed station gives its
  `feed_guids` to `PushChoices`, and only the feed station is a notified feed.

The case files can have mixed formatting. Insert text, and do not write a full present file again.

## Checks

All criteria are mechanical. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-node -p musicindex-api -p musicindex-ffi`, with `CARGO_BUILD_JOBS=4`. Do not run the Swift and
Kotlin scripts. The main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.
- Do not change the text of a present case.
- Correct each present test that makes one of the changed structs. Do not weaken a test.
