# Live Push Task 002: The Medium Group And The Known Feeds

Owner: musicindex ADR 0172 R-PUSH-7 and R-PUSH-10 item 9. This task extends the uncommitted code of
`docs/tasks/live-push-task-001.md`. The rules of that task stay, with the changes below.

## Present condition

The run of task 001 stopped before its end. The working tree has its Rust code and part of the binding. The cases of all
parts, the library and push runners and the checks do not exist. Compare the diff with each rule of task 001, correct
the differences, and complete task 001 with the changes of this task. Keep the good code, and do not start again.

## Goal

A push message has no medium group. The app takes the group from its own list of the notified feeds. Thus each notified
feed gets its group. The app must also know if the list is complete, so that it does not delete a registration before the
first read of the followed artists.

## Files to read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for each comment and text
- `docs/tasks/live-push-task-001.md` and the uncommitted diff
- `api/src/push.rs`, `api/src/library/followed.rs`, `api/src/station.rs`, `api/src/recent_feeds.rs` (`FeedRowKind`)

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Medium group | reuse | api/src/station.rs | `MediumGroup`. |
| Feed row kind | reuse | api/src/recent_feeds.rs | `FeedRowKind::of` reads the medium. |
| Station feeds | reuse | api/src/station.rs | `StationRow.kind` has the group and the GUID of a feed station. |

## Changes

1. `LibraryPushFeed` gets `group: MediumGroup`. `FeedRowKind::Podcast` gives `Podcast`, and each other kind gives `Music`. The
   follow file keeps it. When a GUID occurs two times, the first group stays.
2. A new record `PushFeed { feed_guid: String, group: MediumGroup }`. `PushInputs.station_feeds` and
   `PushView.notified_feeds` are `Vec<PushFeed>`. `SetBell` gets `group: MediumGroup`. The JSON of a bell is
   `"GUID":{"on":true,"group":"music"}`. No released app has the earlier form, so do not read it.
3. A feed in more than one source has the group of the station, then of the artist feed, then of the bell choice.
4. `pub fn push_station_feeds(rows: &[StationRow]) -> Vec<PushFeed>` gives the feed stations in sequence. It gives no
   typed station. The binding has the same function.
5. `PushInputs` gets `artist_feeds_known: bool` (`LibraryView.artist_push_feeds_known`). `PushView` gets
   `feeds_known: bool`. It is `false` before the first `Inputs`. After that, it is `false` only when the node has a push
   sender, the permission is on, the artist switch is on and `artist_feeds_known` is `false`.
6. `PushChoices::group(&self, feed_guid: &str) -> Option<MediumGroup>` gives the group of a feed in any source, with the
   sequence of item 3. It does not examine the switches, the permission or the bell state. An unknown feed gives `None`.

Update the cases and the runners of task 001. Add cases for each item, with a podcast station, a podcast artist feed and
a feed with two groups.

## Checks

All criteria are mechanical. The checks and the limits are those of task 001.
