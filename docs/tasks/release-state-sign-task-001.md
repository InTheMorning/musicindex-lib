# Task 001: The Sign Of The Menu Button In The Release State Text

Owner: musicindex ADR 0126 R-LIBRARY-7 items 3 and 5 (musicindex commit `2b26e95`).

## Goal

`release_state_text` gets the sign of the menu button as an input. Rainbrook shows `⋯`, and Rainbrook for Android shows
`⋮`. An app must not replace a character in a finished text.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text of the state icon | extend | `api/src/page_header.rs` | It writes the sign `⋯` as a constant. |
| Binding of the text | extend | `ffi/src/api.rs` | It gets the new input. |
| Shared cases | extend | `api/cases/page-actions-cases.json` | The three runners read them. |
| `MoreSign` | new | `api/src/page_header.rs` | Searched `api/src`, `ffi/src` and `language/src`. `PushPlatform` holds the bundle identifier of the push sender, so it does not fit. |

## Read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for the prose of the comments.
- `release_state_text` in the files of the table.
- The code that reads `release_state_text_cases` in the three runners below.

## Change

1. `api/src/page_header.rs`: add this enum near `ReleaseStateText`, and export it in `api/src/lib.rs`:

   ```rust
   /// The sign of the menu button on the phone
   #[derive(Clone, Copy, Debug, Eq, PartialEq)]
   pub enum MoreSign {
       /// The sign `⋯` of Rainbrook.
       Horizontal,
       /// The sign `⋮` of Rainbrook for Android.
       Vertical,
   }
   ```

2. The new signature is `release_state_text(state, track_count, menu, sign: MoreSign, language)`. The field `text` has
   the sign. The field `spoken` does not change. Correct the documentation example.
3. `ffi/src/api.rs`: add the `uniffi::Enum` `MoreSign` with a `From` conversion, in the form of the other enums of the
   file. Put `sign` between `menu` and `language`.
4. `api/cases/page-actions-cases.json`: give each case of `release_state_text_cases` the key `sign` with the value
   `horizontal`. Then add these cases with the value `vertical`: one English and one French case for each of the seven
   states with its full menu, and one English case with an empty menu. Write the expected text in full. Keep one case on
   one line.
5. Read `sign` in `api/tests/feed_page_cases.rs`, `ffi/tests/swift/api/main.swift` and `ffi/tests/kotlin/api/ApiCases.kt`.
   An unknown value stops the test.

Do not change other files. Do not commit.

## Checks

Mechanical:

- In `api` and in `ffi`: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.
- `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`, if the sandbox can run them. Report each check that did not run.

Visual: none in this repository. The phone app sessions own the visual check of ADR 0126.
