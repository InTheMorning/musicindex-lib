# Task 001: One Repeat After A Transport Error, And A Read Again At App Resumed

Owner: musicindex ADR 0125 R-API-4 items 1, 2 and 4 (musicindex commit `21563bf`).
musicindex ADR 0117 R-CORE-1 puts the rule in this crate.

A "transport error" is a read with no HTTP status. The app reports it with the event `NetworkFailed`. The two apps send
no `NetworkFailed` for a read that they cancel, and a closed model has no open request.

## Goal

1. After a transport error, the model sends the same read one more time. A second transport error gives the failed
   state. The rule applies to each GET, and to the POST of the track batch.
2. An HTTP status, a decode failure and a closed model give no such repeat. The 429 rule does not change.
3. At `AppResumed`, a model sends again a read that failed from a transport error. That read has its own one repeat.
   A read that failed for a different cause stays failed.
4. The failed state tells a transport error from an answer that the model cannot use. No text changes.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request state | extend | `api/src/request.rs` | `PagedRequest` has the 429 repeats and `retry`. |
| List and page models | extend | `api/src/feed_page.rs` | Each model calls `page.fail` for `NetworkFailed` now. |
| Split reads of the sheet | extend | `api/src/information.rs` | `SplitReads::network_failed` drops the read now. |
| Library reads | extend | `api/src/library/remote.rs` | The Library drops a failed read now. |
| Followed reads | extend | `api/src/library/followed.rs` | The follow goes in `failed` and `done` now. |
| Song reads of an episode | extend | `api/src/boost/episode_songs.rs` | It drops the active request now. |
| Binding of the state | extend | `ffi/src/api.rs` | It gives `ListState` to the apps. |
| `ReadFailure` | new | `api/src/request.rs` | Searched `api/src`, `feed/src` and `ffi/src`. `ListFailure` selects a text, and `SourceFailure` is for a media source. |

## Read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for the prose of the comments.
- The files of the table, and each `NetworkFailed` and `AppResumed` branch in `api/src`.

## Change

### `api/src/request.rs`

- Add a public enum, and export it from the crate root where `ListState` is exported:

  ```rust
  /// The cause of a failed read
  pub enum ReadFailure {
      /// The read got no HTTP status, also after one repeat.
      Transport,
      /// The node gave an answer that the model cannot use.
      Answer,
  }
  ```

- `ListState::Failed` becomes `Failed { text: String, failure: ReadFailure }`.
- `ListFailure` gets the value `Transport`, with the text of `Unavailable`. `RequestState::view` sets `failure`.
- `PagedRequest` gets the field `transport_repeated: bool`. A page answer and `retry` set it to `false`.
- `PagedRequest::network_failed(&mut self)`: with an open request and `transport_repeated == false`, it sets the field
  and puts the same cursor in `Load::Waiting`. Otherwise it calls `fail(ListFailure::Transport)`.
- `PagedRequest::retry_transport(&mut self)`: calls `retry` only when the load failed with `ListFailure::Transport`.
- The repeat goes out through the usual `send`, so a paused app and a 429 pause hold it. When the repeat waits for a 429
  pause, give the wake effect with `Requests::wake`.

### Each model

- `NetworkFailed` calls `network_failed` on the page and then gets to the usual `send`. Remove each early `return` that
  stops the repeat. An unknown request ID gives no effect.
- `AppResumed` calls `retry_transport` on each page of the model before it calculates `waiting` and calls `resume`.
- Lists: `recent_feeds.rs`, `artist_names.rs`, `artist_browse.rs` (two sides), `recent_tracks.rs` and `search_list.rs`
  (each entity).
- `feed_page.rs`: `feed_page`, `track_page`, `live_read` and `split_reads`. The batch keeps its `group`.
- `information.rs`, `OpenTrack`: `request` and `split_reads`.
- `SplitReads`: the first transport error repeats the read. After the second one, the model keeps the dropped tracks or
  release in a list, and it continues with the next read as now. At resume it puts the kept items at the end of `tracks`
  and `releases` and starts the reads. While a request is open, do not change `tracks` or `releases`, because the answer
  uses them. Put the items back when that request ends.
- `live_tab.rs`: a page of an open read calls `retry_transport`. `complete` keeps `ListFailure::Transport` when a section
  failed with it. At resume, a segment that failed with `Transport` and has no open read becomes `pending`, also when it
  is not the shown segment. Podcasts with `Availability::Absent` stays out.
- `station.rs`: only the repeat, because the model has no resume event. `play` stays on the read during the repeat.
- `boost/episode_songs.rs`: the first transport error keeps the active request with its keys. After the second one, the
  keys fail as now, and the model records them. At resume it puts these keys in the queue again as `Reading`. `retry`
  also removes a key from the record. No key can be in the queue two times.
- `library/remote.rs`: facts, curators, recent and filtered playlists get the repeat. Do not lose the effects that
  `self.recent.update` and `self.filtered.update` give for `NetworkFailed`. Record a facts read, a public data read and a
  filtered read that ended with a transport failure. At resume, start each recorded read again from its first page, if
  the node options still permit it. A new start, a successful read, a stop and `Closed` clear the record.
- `library/followed.rs`: the repeat, and a record of each follow that failed with a transport failure, with its scope. At
  resume, remove these follows from `failed` and from `done` or `push_done`, and set `active` so that `drive` reads them.
  `Scope::Full` replaces `Scope::PushOnly`. The other follows of the finished read stay done. `closed`, `start` and
  `retain` keep the record correct. `state` gives `Transport` when a follow failed with it.
- `library/new_items.rs`: the add page gets the repeat through `FeedPage`. Its failed add stays for the next read of the
  followed feeds, so write no more code there.
- `library/mod.rs`: a repeated request gets a new route, as each other request.

Do not change `push_registration.rs`, `library/private_feed.rs` or the feed and media fetches.

### Binding and tests

- `ffi/src/api.rs`: bind `ReadFailure` as a `uniffi::Enum`, and add the field `failure` to `ListState::Failed`. Correct
  each other place that makes or matches this value, also in `wasm/` if it uses it.
- Give each expected failed state in `api/cases` the key `failure` with `transport` or `answer`, and read it in the
  Rust, Swift and Kotlin runners.
- Existing cases that expect a failure after one `network_failed` get the repeat and a second `network_failed`. Do not
  make a check weaker.
- Add shared cases for these conditions, with the number of `Send` effects and their URLs:
  - one transport error and then a good answer gives the loaded state with two requests: for each list model, the feed
    page, the track batch POST with the same body, the track information, the Live tab, a station and the Library;
  - two transport errors give the failed state with `transport`, and a third request does not go out;
  - a 404 and a 200 with an incorrect body give one request and `answer`;
  - `Closed` after the first request, and then a late `NetworkFailed`, gives no request;
  - resume after a transport failure sends the read, and resume after a 404 sends no read;
  - a transport error in the background sends the repeat only at resume;
  - a transport error on the second page repeats the cursor of that page and keeps the rows.
- Add Rust tests for the records: `SplitReads` with an open request at resume, a follow in the Full scope and in the
  PushOnly scope, the facts read, and the songs of an episode.

Do not change other files. Do not commit. Put no file of more than 100 MB in `/tmp`.

## Checks

Mechanical:

- In `api`, `ffi` and each other changed crate: `cargo fmt --all --check`,
  `cargo clippy --all-targets -- -D warnings` and `cargo test`.
- `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`, if the sandbox can run them. Report each check that did not run.

Visual: none in this repository. The phone app sessions do the check on a phone.
