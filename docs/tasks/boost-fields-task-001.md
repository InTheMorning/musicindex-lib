# Boost Fields Task 001: The Position, The Feed URL And The App Version

Owners: Rainbrook ADR 0047 §The payment (the list of record keys), Rainbrook ADR 0023 §The boost record and
musicindex ADR 0146. The operator approved the three new keys on 2026-12-26. musicindex ADR 0124 R-PRIVATE-3 item 2
says that the URL of a private feed is never in a boost record.

## Goal

`boost_record_json` writes three more keys of bLIP-10. bLIP-10 gives these types: `ts` is an integer (the playback
position in the episode, in seconds), `url` is a text (the RSS feed URL), and `app_version` is a text. The present keys
and their values do not change.

## Files to read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for each comment and text
- `api/src/boost/record.rs`, `api/src/url.rs` (`is_private_key`), and the boost types in `ffi/src/boost.rs`
- `api/tests/boost_cases.rs` and `api/cases/boost/record-cases.json`
- The record code of `ffi/tests/swift/boost/main.swift` and `ffi/tests/kotlin/boost/BoostCases.kt`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Boost record | extend | api/src/boost/record.rs | It makes the record of the two apps. |
| Private key test | reuse | api/src/url.rs | `is_private_key`. |
| Blank text test | reuse | api/src/boost/record.rs | `nonblank`. |
| Record cases | extend | api/cases/boost/record-cases.json | New cases for the three keys. |

## Rust API

```rust
/// The feed that the record names
pub struct BoostFeed {
    /// The feed key of the phone. A private feed has a private key.
    pub key: String,
    /// The RSS URL of the feed.
    pub url: String,
}
```

- `BoostSender` gets `app_version: Option<String>`.
- `BoostContext` gets `feed: Option<BoostFeed>` and `position_seconds: Option<f64>`.
- `BoostContext` and its binding type lose the derive `Eq`, because `f64` has no `Eq`. Keep `PartialEq`.
- Data that has no new field still deserializes. The new values are then `None`.

Rules:

1. `app_version` is in the record when the text is not blank.
2. `url` is in the record when the text is not blank and `is_private_key(key)` is false. A URL with a user name or a
   password, or a URL that is not HTTP or HTTPS, is not in the record.
3. `ts` is the position without its fraction, as a JSON integer. A position of 0 gives `ts` 0. A negative or not finite
   position gives no `ts`.
4. A live source gives no `ts`, also when the app gives a position. The live sources are `LiveItem`, `ShowPayload` and
   `Station` of `BoostShowSource`.
5. A song payload with the show source `Episode` gives no `ts`. The record then names the song, and the position is the
   position in the episode.

Use the present `url` crate for rule 2. Write the text of the app and do not change it.

## Binding

The binding gets the record `BoostFeed` and the three new fields. It changes only types.

## Cases

Add these cases to `record-cases.json`. The keys of a case are the names of the fields. A case without the new keys
stays as it is and must pass, so the runners read each new key as optional.

1. An episode with the three keys. The position 754.9 gives `ts` 754.
2. A track with a position of 0 gives `ts` 0.
3. A live item with a position, a feed URL and a version has no `ts`, and it has the two other keys.
4. A station and a show payload, each with a position, have no `ts`.
5. A song payload in an episode has no `ts`.
6. A blank URL and a blank version are not in the record.
7. A private feed key with a URL has no `url`, and the URL is not in the record text.
8. A URL with a password and a URL with the scheme `file` are not in the record.
9. A negative position gives no `ts`.

Add a Rust unit test for a position that is not finite, because JSON has no such number. The existing check that a
record has no remote key stays. Add a check that no record has `sender_id` or `boost_link`.

## Checks

All criteria are mechanical. Run `cargo fmt --all`, `cargo clippy -p musicindex-api -p musicindex-ffi --all-targets --
-D warnings` and `cargo test -p musicindex-api -p musicindex-ffi`, with `CARGO_BUILD_JOBS=4`. Do not run the Swift and
Kotlin scripts. The main session runs them. Write the necessary changes for each construction of the two types in the
Swift and Kotlin runners.

- Do not commit. Do not change `docs/tasks/`, `.claude/` or a different repository.
- Put temporary files of more than 100 MB in `target/`.
- Do not change the text of a present case.

## Main session changes

The first version wrote `ts` with a text edit after the serializer, for a position larger than `u64::MAX`. The main
session replaced that edit with a usual integer value. The keys are thus in the usual sequence.

## Review

Astra examined the diff on 2026-12-26. The main session decided these items:

- A song in an episode with a blank feed title has no show, so the crate cannot find that the position is in the
  episode. The text of `position_seconds` now tells the app to give no position for a song in an episode.
- The private URL check and the cases for an HTTP URL had gaps. The main session corrected the check and added one case.
- `ts` has the limit `u64::MAX`. This limit has no effect on a real position, so the code stays.
- The item GUID of a private feed can hold a private URL, and `episode_guid` then contains it. This is older than this
  change. It is open for the owner of musicindex ADR 0124.

## Sender texts

The orchestrator added this rule on 2026-12-26. An auto-boost sent the message `autoboost from Rainbrook ` with a space
at its end. The record now has `message` and `sender_name` without the white space at the start and the end. Spaces in
the text stay. The case `sender_text_keeps_spaces` asserted the old result. It has the new result and the name
`sender_text_loses_outer_spaces`.

A subsequent commit applies the same rule to the comment and the payer name of a Lightning address payment
(orchestrator choice, 2026-12-26). The case for a comment with outer spaces has the new result, and a new case shows
the payer name. A retry from the boost history sends the stored texts, and it does not change them.
