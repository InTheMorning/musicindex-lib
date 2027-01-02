# Spoken Part Task 001: Select A Live Spoken Part

Status: complete. The visual check is open.
Owners: publisher ADR 0057 R-PART-11 items 6 to 8 for the display state, and the Rainbrook record for the display.

The rainbrook session proposed the end of a part (Part 2, items 3 and 4) on 2027-01-02. The orchestrator chose the
`kind` field on the same day. The display and the field are open for the operator.

## Goal

During a live spoken part, `DisplaySession` gives the part as the shown track and as the boost track. A manual boost then
pays the recipients of the part and never the last song.

Facts from the publisher, which the rule must accept:

- The state of a part can directly replace the state of a song, with no `{"track": null}` between them. During a relay
  outage, the state of the song stays.
- The ICY text during a part is not reliable. It can be empty, or it can be the title of an old song at any time.

Terms: a **spoken part** is a talk break or a live set of a live show (publisher ADR 0057).

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Display session | extend | `stream/src/display_session.rs` | It owns the waits and the view. It gets the selected part. |
| ICY sync | extend | `stream/src/icy_sync.rs` | It gets the removal of the older states. Its selection of a song does not change. |
| Display state | extend | `relay-client/src/track_display.rs` | `TrackDisplay` gets the kind. |
| Auto-boost trigger | extend | `api/src/boost/trigger.rs` | It ignores a part. |
| Binding | extend | `ffi/src/relay.rs` | It gives the new field to the apps. |

## Part 1: Recognition

1. The display state has the optional key `track.kind` with the value `talk` or `live_set`. `TrackDisplay` gets
   `kind: Option<SpokenPartKind>`, and the enum `SpokenPartKind` has `Talk` and `LiveSet`. A song has no kind. An unknown
   value and a value that is not text give `None` and no error. The binding gives the same field and enum to the apps.
   Add decode cases to `relay-client/cases/track-display-cases.json`.
2. A state with a kind is a **part**. Nothing else makes a state a part.
3. A state with no kind, an empty artist, no song line and no play ID is an **unnamed state**. An old publisher sends
   it during speech, and a track with no artist can have the same form. It is not a part. Part 3 gives its rule.

## Part 2: The Selection In `DisplaySession`

1. Start: an event with a part gives a wait with the delay of `display_delay_milliseconds`, also after the first ICY
   text. The part applies when the wait fires. A snapshot applies at once. A replay is history that is older than the
   snapshot. It removes the older states as in item 2, but it does not start or end a part.
2. When a part applies, `IcySync` removes each state that it received before the part. A state that it received after the
   part stays. `IcySync` keeps the keys of the removed
   songs that had a value. If the publisher sends such a song again with no value, `value_ended` is `true`. Thus a boost
   does not find the old payload by the song key. A new state of the song with a value removes the key. A part is not in the list of `IcySync`. Thus no ICY
   text can select the last song again, during the part or after it. A new state of that song can select it.
3. End by a state: each newer state ends the part at its own play time, also `{"track": null}`. Thus an event with a song
   gives a wait when a part is selected or waits. A snapshot with a song ends the part at once. When the
   wait of a newer state fires, the earlier waits of this type go, as for `Pending::Track`.
4. An ICY text never ends a part, whatever the text is. The session stores the text and `IcySync` receives it, but the
   view stays the part. Choice of the lib and rainbrook sessions, open for the operator: if the relay has an outage when the part ends, the part stays until the
   next snapshot or stop.
5. The first ICY text does not end a part. It must not remove a wait for a part or for the end of a part.
6. After the end, the last ICY text selects the track as it does now, from the states that are in the list.
7. `EventChanged` and the stop reasons `NotFound` and `NotReserved` remove the part. `AlternateStream` and
   `Waiting` after the first ICY text keep it.
   `Waiting` before the first ICY text removes the timed track as it does now.
8. While a part is selected, `view.lines`, `view.shown` and `view.relay_track` give the part. `view.value_ended` is
   `false`, because two parts can have the same title. An empty artist gives no artist. An empty title gives the
   fallback title. The artwork is the artwork of the part or nothing, and never that of the last song.
9. A part with no value gives a `relay_track` with no value. A manual boost then has no target.
10. The app reads the boost target only after `changed`. Thus `changed` is also `true` when `relay_track` changes in one
    of these conditions, with the same shown track:
    - `relay_track` was a part before the update, or it is a part after the update.
    - The update removed older states (item 2, and Part 3 items 2 and 4).

    In each other condition, `changed` stays as it is now. The result of each present case stays the same.

## Part 3: An Old Publisher That Sends No `kind`

1. The app does not show a part, because the state does not tell that it is one. The ICY text gives the lines as it does
   now.
2. After the first ICY text, an unnamed state also gives a wait. When the wait fires, `IcySync` removes each state that
   it received before the unnamed state. The unnamed state stays in the list. A snapshot and a replay do this at once.
3. Thus the title of the last song selects no state, and a manual boost has no target. When the ICY text selects the
   unnamed state itself, the result is the same as now, because it can be a track with no artist.
4. Before the first ICY text, nothing changes: the timed state is the unnamed state with its own value. At the first ICY
   text, the states before the unnamed state that applied are also removed.

## Part 4: The Auto-Boost Trigger

1. `BoostTrigger::selected_track` ignores a part. The candidate, the present block and the song line do not change.
2. `BoostTrigger::receive_text` uses a part as no track.

## Part 5: The Cases

Add cases to `stream/cases/display-session-cases.json` and `api/cases/boost/trigger-cases.json`. The Rust, Swift and
Kotlin runners must run them.

- The decode of `talk`, `live_set`, no kind, an unknown text and a number.
- A part with a kind and no value after a song with a value: the track has no value, and the last song is no target.
- A part after the text of a song: the wait, then the title and the value of the part.
- A part with an empty ICY text, and a part before the first ICY text.
- A snapshot with a part, then the first ICY text with the last song: the part stays.
- A state of a part that directly replaces the state of a song, while the ICY text of that song does not change.
- The end by a song state and by `{"track": null}`, each after its wait, while the ICY text does not change.
- An empty text, an unknown text and the title of an old song: none of them ends the part.
- A part that starts with an empty text, then the title of the last song: the part stays, and the last song is no target.
- The title of the last song after the end of the part: no `relay_track`.
- A song state that arrives before the wait of the part fires, with a later wait: that song shows after the part.
- The last song again after the part, with a new state: its value is the target.
- Two parts with the title "Talk", the first with a value and the second with none: the second shows its title, and
  `value_ended` is `false`.
- A part with no artwork after a song with artwork.
- An unnamed state after a song with a value, while the ICY text stays the last song: no `relay_track`. Also with an empty
  text and then the title of the last song.
- An unnamed state that the ICY text selects: the same result as now.
- A change of the event, and the alternate stream.
- `changed` is `true` when a part or a removal changes only `relay_track`.
- Trigger: a part during the candidate of a song. The completed candidate has the track of the song. A part alone
  completes no candidate.

## Acceptance criteria

Mechanical:

- Each case of Part 5 passes in the three runners.
- No present case changes its expected result.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.

Visual, for the apps after their pin: the title, the cover and the boost sheet during a live spoken part.

## Rules

- Write prose and comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- Do not commit. Do not change `.claude/` or `.mcp.json`. Do not edit a different repository.
- Put temporary files of more than 100 MB in `target/`.
- If a step is not possible, stop and report.
