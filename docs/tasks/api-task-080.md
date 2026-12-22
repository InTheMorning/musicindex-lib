# API Task 080: The Permission For An On-Demand Auto-Boost

Owner: Rainbrook ADR 0047 §Where auto-boost applies, and Rainbrook ADR 0035 §The sources for "an episode has songs".
The orchestrator session sent the task on 2026-12-22.

Status: the code, the tests and the bindings are complete. No app uses the function at this time.

## Decisions

1. `track_value_url` asks for `value_time_splits` in the podcast group. That field has only the splits with a remote
   item (Stophammer ADR 0073 §4). `TrackValue.has_songs` is `None` when the answer does not have the list.
2. `on_demand_permitted` gives `true` for music. For an episode with no songs, it gives the switch of the listener.
   For an episode with songs or with an unknown state, it gives `false`.
3. Main session choice: the function takes the feed GUID and the medium of a private item. A private feed has the
   group `music` (musicindex ADR 0149), so the group does not tell a track from an episode. A private item with no
   medium is an episode.
4. `PrivateItem` and the Library track have `has_songs`. A stored private track from before this change has no value
   until its feed changes. Thus auto-boost does not pay for a stored private episode with no value.
5. The binding exports `heading_letter`. Its input is the result of `order_key`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Track value read | extend | `api/src/boost/track_value.rs` | It reads the item of the node. |
| Boost overrides | extend | `api/src/boost/overrides.rs` | It takes the permission as an input. |
| Private feed parse | extend | `feed/src/private.rs` | It has the items of the feed. |
| Heading letter | reuse | `search/src/name_order.rs` | The binding only changes the type. |

## Acceptance Criteria

Mechanical: the cases of `api/cases/boost/track-value-cases.json` and `feed/cases/private-feed-cases.json` pass in
Rust, Swift and Kotlin. There is no visual criterion.
