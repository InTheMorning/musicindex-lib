# Boost Skip Log Names And Stream Error Texts

## Goal

The two phone apps have copies of the log names of the boost skip reasons. They also have copies or different texts for
a stream that does not start. Give each name and each text from one place (musicindex ADR 0117 R-CORE-1).

## Files to read

- `~/.agents/skills/asd-ste100/SKILL.md`, for each comment that you write
- `api/src/boost/plan.rs`, `api/src/boost/status_text.rs`, `api/src/player/limits.rs`, `api/src/player/transport.rs`
- `ffi/src/boost.rs`, `ffi/src/player.rs`
- `language/src/lib.rs`, `language/texts/en.ftl`, `language/texts/fr.ftl` and `language/tests/texts.rs`
- `api/tests/boost_cases.rs`, `api/tests/player_cases.rs`, the case files that they read, and the runners in
  `ffi/tests/swift/` and `ffi/tests/kotlin/`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Boost skip reason | extend | api/src/boost/plan.rs | It gets the log name. |
| Shared texts | extend | language/texts/en.ftl | Two new messages. |
| Text for a stream with no answer | reuse | language/texts/en.ftl | `player-stall-budget` has the same words. |
| Playback state | reuse | api/src/player/transport.rs | `Failed` holds the message. It gets no new case. |
| Stream start error | new | api/src/player/start_error.rs | Searched `api/src/player/`. No type names the cause of a failed start. |

## Part 1: the log names

1. Add `BoostSkipReason::log_name(&self) -> &'static str` in `api/src/boost/plan.rs`. The names are `disabled`, `noTrack`,
   `noPayload`, `alreadyPaid`, `outOfScope`, `songPaidToday`, `tooShort`, `overDailyLimit`, `nothingToPay` and `never`.
2. The match has no wildcard arm. The names are not translated, and they contain no value of the reason.
3. Add `boost_skip_log_name(reason: BoostSkipReason) -> String` in `ffi/src/boost.rs`, beside `boost_skip_text`.

## Part 2: the texts

1. Add `StreamStartError` in `api/src/player/start_error.rs`, with serde tag `type` and snake case names:
   `CouldNotPlay`, `NoResponse { seconds: u32 }` and `Ended`.
2. Add `StreamStartError::message(self, language: Language) -> String`.
3. `CouldNotPlay` gives the new message `player-could-not-play`:
   - English: `The stream could not play. Check the URL, network connection, and stream format.`
   - French: `Impossible de lire le flux audio. Vérifiez l’URL, la connexion réseau et le format du flux audio.`
4. `Ended` gives the new message `player-stream-ended`:
   - English: `The live stream ended. Tap Play to connect again.`
   - French: `Le flux en direct est terminé. Touchez Lire pour vous reconnecter.`
5. `NoResponse` gives the present message `player-stall-budget` with its `seconds`. Change that message to a plural form
   as the other messages of the file do. The singular is `second` in English and `seconde` in French. The text for 60
   seconds does not change.
6. Add the type and `stream_start_error_message(error: StreamStartError, language: String) -> String` in
   `ffi/src/player.rs`, beside `playback_error_message`.

## Cases

- Add a case for each of the ten log names to a boost case file. Use an `op` with the name `skip_log_name`.
- Add cases for the three errors to a player case file, with 1 and 20 seconds, in English and in French.
- The Rust test, the Swift runner and the Kotlin runner run each case.

Do the full task. Do not stop for a gap. At the end of the report, give a list of the gaps with the selected behavior.
The library size is near its limit, so prefer small code. A different run changes `api/src/push.rs`,
`api/src/push_registration.rs`, `ffi/src/push.rs` and the push cases in the same checkout at the same time. Do not change
those files. When a build error comes from them, wait one minute and try again.

## Checks

All criteria are mechanical. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-language -p musicindex-api -p musicindex-ffi`, with `CARGO_BUILD_JOBS=4`. Do not run the Swift
and Kotlin scripts. The main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.
