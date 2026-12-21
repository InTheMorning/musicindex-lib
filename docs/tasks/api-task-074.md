# API Task 074: The Save Of The Follows At A Pause And The Follow Item Of A Release Page

Owner: musicindex ADR 0155 R-NEW-2 item 3 and R-NEW-6, at musicindex commit `3d5cdb6`. The orchestrator session sent
the task on 2026-12-20, after the Android session found two gaps in the binding at musicindex-lib `1113e47`.

Source: [api task 073](api-task-073.md) gives the play time. [api task 031](api-task-031.md) and
[api task 068](api-task-068.md) give `page_actions`.

Status: done.

## Decisions

1. Orchestrator choice, 2026-12-20: `LibraryEvent::AppPaused` gives `LibraryEffect::SaveFollows` when the stored form
   of the follows changed after the last `SaveFollows` or the last load. An example is a `Played` event that adds play
   time and stops no track. With no change, `AppPaused` gives no `SaveFollows`. Do not add a call that gives the
   follows file on demand. This keeps the step function of musicindex ADR 0121 R-IO-1.
   - The model keeps the bytes of the last `SaveFollows` or of the load. At `AppPaused`, it compares them with
     `FollowList::write`. Each `SaveFollows` effect sets the kept bytes.
   - The other effects of `AppPaused` do not change.
2. `PageMenuItem` gets the variant `Follow`. A release page (`PageKind::Release`) has `Follow` in its menu after
   `AddToPlaylist` (R-NEW-2 item 3). It is in the menu also when the page has no playable track, because a person can
   follow a release with no track. Then it is at the position of `AddToPlaylist` in a playable page. Only a release page
   has the item. The artist, public playlist and curator pages keep the right button `Follow`.
3. The function `page_follow_word(following: bool)` gives "Follow" for `false` and "Following" for `true`
   (R-NEW-2 items 1 and 3). The app gets the follow state from `LibraryModel::is_followed` with `FollowKind::Release`
   and the feed GUID, and shows the check mark. The signature of `page_actions` does not change.
4. The binding exports the variant `Follow` (Swift `.follow`, Kotlin `FOLLOW`) and `page_follow_word`. The new variant
   breaks the exhaustive `switch` and `when` of the apps, and that is intended.

## Files

- Change: `api/src/page_header.rs`, `api/src/lib.rs` (export), `api/src/library/mod.rs`,
  `api/cases/page-actions-cases.json`, `api/cases/new-items-cases.json`, their Rust tests, `ffi/src/api.rs`,
  `ffi/src/library.rs` if needed, and the Swift and Kotlin runners of the two case files.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page menu | extend | api/src/page_header.rs | The item `Follow` and the word function. |
| Library model effects | extend | api/src/library/mod.rs | `SaveFollows` at `AppPaused`. |
| Stored follow list | reuse | api/src/library/stored.rs | `FollowList::write` gives the bytes to compare. |

## Case Files

- `api/cases/page-actions-cases.json`: a playable release page with `Follow` after `AddToPlaylist`. A release page with
  no playable track that has `Follow`. An artist page with no `Follow` item. Add the words of `page_follow_word` for
  `false` and `true`.
- `api/cases/new-items-cases.json`: "pause saves the play time": a `Played` event of 10,000 ms gives no save, and
  the next `AppPaused` gives `SaveFollows` with `playedMs` 10000. "pause with no change": a second `AppPaused` gives
  no `SaveFollows`.
- Update each existing case whose expected menu of a release page changes.

The Rust test, the Swift runner and the Kotlin runner run each case (musicindex ADR 0117 R-CORE-5).

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `ffi/tests/swift/run.sh`, and after it `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
