# Safe Sequence For The Push Registration

## Goal

Two sequences of the push functions can harm a registration (musicindex ADR 0172 R-PUSH-9). The crate must prevent them,
so that an app needs no guard.

1. Before the first `Target`, `PushRegistrationView.node_has_push` is false. `PushView` then gives an empty
   `notified_feeds` with `feeds_known` true. An app that gives these values to `Target` deletes a good registration.
2. `Start` permits each failed request again, and it uses the target of the time before. When the person turned off the
   system permission in the meantime, `Start` sends the old feeds.

## Files to read

- `~/.agents/skills/asd-ste100/SKILL.md`, for each comment that you write
- `api/src/push.rs`, `api/src/push_registration.rs`, `ffi/src/push.rs`
- `api/tests/push_cases.rs`, `api/tests/push_registration_cases.rs`, the two case files `api/cases/push-cases.json` and
  `api/cases/push-registration-cases.json`
- the runners `ffi/tests/swift/push/`, `ffi/tests/swift/push_registration/`, `ffi/tests/kotlin/push/` and
  `ffi/tests/kotlin/pushregistration/`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Push choices | extend | api/src/push.rs | `feeds_known` depends on the node. |
| Push registration | extend | api/src/push_registration.rs | `Start` gets the target. |
| Binding of the two | extend | ffi/src/push.rs | The event has one more field. |

## Rules

1. `PushView.feeds_known` is false while `PushInputs.node_has_push` is false. The other conditions stay. Say this in the
   doc comment of the field.
2. `PushRegistrationEvent::Start` gets the field `target: Option<PushTarget>` before `now_ms`, in the crate and in the
   binding.
3. `Start` with a target first stores it, as `Target` does, with the same filter of the GUIDs. Then it does the present
   steps of `Start`. Use one function for the two events.
4. `Start` with `None` tells that the app does not know the values yet. The model keeps the last target for the view. It
   sends no request, and it queues no delete from the target, until the next event with a target. This also applies to a
   `Clock`, `Code`, `Response` or `NetworkFailed` event before that event.
5. An answer to an open request still applies during that time.
6. The state of rule 4 is not in the stored text.
7. A doc comment of `Start` gives the rules 3 and 4 in short form.

## Cases

- In `push-registration-cases.json`, each `start` event gets the key `target`. Where a `target` event is before it in the
  same case, use the last target. A step that made a new model from the stored text (`read` or a similar step) clears that
  last target. Otherwise use `null`. Each present expected effect and view must stay equal. When one does not, do not change it.
  Put it in the report.
- Add these registration cases:
  - A `POST` failed with 503. `Start` with an empty list and `feeds_known` true sends no request.
  - A confirmed registration, then `Start` with an empty list and `feeds_known` true sends the delete.
  - A failed `POST`, then `Start` with `null`, then `Clock`: no request. The next `Target` sends the `POST`.
  - A confirmed registration, then `Start` with an empty list and `feeds_known` false: no delete.
- In `push-cases.json`, correct `feeds_known` for the steps with `node_has_push` false.
- The Rust tests, the Swift runners and the Kotlin runners read the new key.

Do the full task. Do not stop for a gap. At the end of the report, give a list of the gaps with the selected behavior.
A different run changes `api/src/boost/`, `api/src/player/`, `language/`, `ffi/src/boost.rs` and `ffi/src/player.rs` in
the same checkout at the same time. Do not change those files. When a build error comes from them, wait one minute and try again.

## Checks

All criteria are mechanical. Run `cargo fmt -p musicindex-api -p musicindex-ffi`,
`cargo clippy -p musicindex-api -p musicindex-ffi --all-targets -- -D warnings` and
`cargo test -p musicindex-api -p musicindex-ffi`, with `CARGO_BUILD_JOBS=4`. Do not run the Swift and Kotlin scripts. The
main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.
