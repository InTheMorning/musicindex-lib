# Feed Task 004: The Address Of A Cover Copy

Owner: musicindex ADR 0137 R-COVER-1 and R-COVER-12 items 1, 2 and 4, at musicindex commit `9748249`. The
orchestrator session sent the task on 2026-12-21.

Status: done.

## Decisions

1. Main session choice, 2026-12-21: the Rust function is in `musicindex-feed`, in the new module `feed/src/cover.rs`.
   This crate has no network call and already gives the image URL of an item. The binding already depends on it.
2. The Rust function:
   ```rust
   pub enum CoverSide { Px192, Px512 }
   pub fn cover_address(base: &str, cover_url: &str, side: CoverSide) -> Result<String, CoverAddressError>
   ```
   It gives `BASE/v1/KEY/SIDE.webp` (R-COVER-1 item 1). `CoverSide::pixels()` gives 192 or 512.
   - `KEY` is the first 32 hexadecimal digits, in lower case, of the SHA-256 of the UTF-8 bytes of `cover_url`. The
     function does not change `cover_url` before the hash: no trim, no parse, no normalization (R-COVER-1 items 2 and
     3).
   - `BASE` (R-COVER-1 item 6): the function removes one `/` at the end. It does not remove a second one. It then
     refuses `BASE` with `CoverAddressError::Base` when one of these is true. The check is on the text, so that the
     JavaScript function gives the same result:
     - The text does not start with `https://` (lower case).
     - Nothing follows `https://`.
     - The text has `?` or `#`.
   - `BASE` is not an input of the hash.
   - `pub const DEFAULT_COVER_BASE: &str = "https://musicindex.org/art";` (R-COVER-1 item 1).
   - Use the crate `sha2` 0.10, as `musicindex-fetch` does.
3. The JavaScript module `feed/web/cover-address.mjs` (R-COVER-12 items 2 and 4). It exports `coverAddress(base,
   coverUrl, side)`, `DEFAULT_COVER_BASE` and `coverKey(coverUrl)`. It is synchronous, it has its own SHA-256 code, and
   it uses no `crypto.subtle` and no import. `side` is the number 192 or 512. A bad `BASE` or a bad side throws an
   `Error`. It encodes the text to UTF-8 with `TextEncoder`. The module has the license header of
   `search/web/query-text.mjs`.
4. The binding (`ffi/src/feed.rs`) exports `cover_address`, `cover_key`, `CoverSide` and the error, and the constant
   as the function `default_cover_base()`. Rust also exports `cover_key(cover_url) -> String`.
   `musicindex-wasm` does not export the function in this task.
5. The case file `feed/cases/cover-address-cases.json` (ADR 0137 §How This Decision Is Checked item 1). Each case has
   `name`, `base`, `cover_url`, `side` and `address` or `error: "base"`. Write the format in the key `"format"`.
   Cases:
   - The default `BASE` with sides 192 and 512.
   - A `BASE` with one slash at the end, and the same `BASE` with no slash: the same address.
   - A `BASE` with two slashes at the end: only one goes.
   - A cover URL that `new URL(text).href` changes, for example `https://Example.com/a b.jpg` and
     `https://example.com/a/../b.jpg`. The key is the hash of the original text.
   - A cover URL with non-ASCII text, for example `https://example.com/ü.jpg`, and a URL with a space at the end.
   - An empty cover URL. Its key is the hash of the empty text: `e3b0c44298fc1c149afbf4c8996fb924`.
   - A long cover URL of more than 64 bytes and one of exactly 55 and 56 bytes (the SHA-256 padding limits).
   - Refused `BASE` values: `http://musicindex.org/art`, `https://`, `https://a.example/art?x=1`,
     `https://a.example/art#x`.
   Make each expected key with a SHA-256 tool that is not the code of this task, for example `sha256sum` or Python
   `hashlib`.
6. Runners. `feed/tests/cover_address_cases.rs` runs the file in Rust. `feed/tests/cover_address_module.test.mjs`
   runs it in Node.js 22 with `node --test`. Add a `run:` line for it in the CI job that runs
   `search/tests/query_text_module.test.mjs`. `ffi/tests/swift/feed/main.swift` and
   `ffi/tests/kotlin/feed/FeedCases.kt` run it, and `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` give them
   the file.

## Files

- Add: `feed/src/cover.rs`, `feed/web/cover-address.mjs`, `feed/cases/cover-address-cases.json`,
  `feed/tests/cover_address_cases.rs`, `feed/tests/cover_address_module.test.mjs`.
- Change: `feed/src/lib.rs`, `feed/Cargo.toml`, `Cargo.lock`, `ffi/src/feed.rs`, `ffi/tests/swift/feed/main.swift`,
  `ffi/tests/kotlin/feed/FeedCases.kt`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh`,
  `.github/workflows/ci.yml`.
- Do not change `fetch-guard/`. A different task changes it at the same time.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed crate with no network call | extend | feed/src/lib.rs | The module `cover`. |
| Feed binding | extend | ffi/src/feed.rs | The function and its types. |
| Shared JavaScript module with a case file | reuse | search/web/query-text.mjs | The same pattern: one module, one case file, a `node --test` runner. |
| Cover address | new | feed/src/cover.rs | Searched feed/src, api/src and fetch/src. No code makes a cache address of a cover. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `node --test feed/tests/cover_address_module.test.mjs`
- `ffi/tests/swift/run.sh`, and after it `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
