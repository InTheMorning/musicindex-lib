# Task 002: Address Rule And Byte Limits Of The Feed Read And The Download

Owner: musicindex ADR 0136 R-PUBLIC-1 (criteria 2 to 5) and R-SIZE-1 (criteria 6 and 7), musicindex `b10ebe1`.
The feed read and the enclosure download are musicindex ADR 0092 R-STATION-1. The address test is stophammer
ADR 0054 §1 through `musicindex-fetch-guard` (musicindex ADR 0104 R-LYRIC-9 item 2). The source is findings 6 and 7
of the security audit of 2026-12-09, in
`../musicindex-live-publisher/docs/reviews/security-audit-2026-12-09-musicindex-lib-handoff.md` (publisher
`d6752c3`).

Operator choices of 2026-12-09:

- The download and the feed reader refuse an address that is not public, at each hop of a redirect. A client
  setting permits internal addresses. The setting is off by default.
- The feed reader uses the same address rule as the download.
- The default limit of a decoded feed body is 32 MiB. The default limit of an enclosure file is 1 GiB. A caller can
  give a different limit. The limit of a full import stays in the app.

musicindex ADR 0136 records these choices.

## Goal

### The Address Rule

1. Extend `musicindex-fetch-guard` with a public function that does the checks of `check_url` that need no DNS
   lookup: the scheme, the credentials, the host, and a literal address. Use the private `target_of` and
   `is_public_ip`. `check_url` uses the new function for its first step, so the two functions cannot differ.
2. `musicindex-fetch` depends on `musicindex-fetch-guard` with `default-features = false`. It must not turn on the
   feature `fetch`.
3. In `musicindex-fetch`, add one type that implements `reqwest::dns::Resolve`. It resolves a host name and refuses
   the name when one of its addresses is not public (`is_public_ip`). The connection then uses only the checked
   addresses, so a second DNS answer cannot change the address. A refusal is an error type of the crate that the
   caller can find in the source chain of a `reqwest::Error`.
4. One function makes the guarded client builder for the two clients. When the setting permits internal addresses,
   the builder has no resolver and no address check. When the setting is off:
   - The builder has the resolver of item 3.
   - The builder has `no_proxy()`, because a proxy hides the target address from the resolver.
   - The redirect policy examines each hop with the function of item 1. That check also refuses a literal address
     that is not public, because `reqwest` does not call the resolver for a literal address.
   - The first URL gets the same check before the request.
5. A refusal gives a new error variant in each error type, with the URL and the cause text of `GuardError`.

### The Byte Limits

6. `HttpFetch::fetch` reads the decoded body through `std::io::Read` and stops after the limit plus one byte. A body
   larger than the limit gives a new error variant with the URL and the limit. Do not use `Content-Length` as the
   only check. A gzip body that expands past the limit must fail.
7. The enclosure download counts the bytes during the read. When the count is larger than the limit, the download
   stops and removes the temporary file. It gives a new error variant with the URL and the limit. A file at `path`
   before the call stays. When `Content-Length` is larger than the limit, the download stops before the first read.

### The API

8. `ReaderConfig` gets `internal_addresses: bool` (default `false`) and `max_feed_bytes: u64` (default 32 MiB).
   `HttpFetch::new` uses the two fields.
9. Add `EnclosureConfig` with `user_agent: String`, `internal_addresses: bool` (default `false`) and
   `max_bytes: u64` (default 1 GiB), and `EnclosureConfig::new(user_agent)`. Add the type `EnclosureClient`, which
   holds the `reqwest` client and `max_bytes`. Add `enclosure_client_with(&EnclosureConfig)`.
   `enclosure_client(user_agent)` gives `enclosure_client_with(&EnclosureConfig::new(user_agent))`.
   `download_enclosure_with` and `download_enclosure_observed` take `&EnclosureClient`. They do not take
   `&reqwest::blocking::Client` now. Thus a caller that gives the result of `enclosure_client` needs no change.
10. `FeedError` gets `Blocked { url, reason }` and `TooLarge { url, max_bytes }`. `DownloadError` gets
    `Blocked { url, reason }` and `TooLarge { url, max_bytes }`. Put `#[non_exhaustive]` on `DownloadError` and on
    `FeedError`.
11. Name the two default limits as public constants: `DEFAULT_MAX_FEED_BYTES` and `DEFAULT_MAX_ENCLOSURE_BYTES`.
12. The doc comments of the changed public items give the address rule and the limit.

## Files

- Read: `fetch/src/download.rs`, `fetch/src/reader.rs`, `fetch/src/lib.rs`, `fetch/tests/station.rs`,
  `fetch-guard/src/lib.rs`, `fetch-guard/src/fetch.rs` (the per-hop check of the async fetch, as an example), and
  `fetch/Cargo.toml`.
- Change: `fetch-guard/src/lib.rs`, `fetch/Cargo.toml`, `fetch/src/download.rs`, `fetch/src/reader.rs`,
  `fetch/src/lib.rs`, a new module in `fetch/src/` for the resolver and the client builder,
  `fetch/tests/station.rs`, new test files in `fetch/tests/` if necessary, `Cargo.lock` and this file (the section
  "Result").
- Do not change `AGENTS.md`. The main session changes it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Address test | reuse | fetch-guard/src/lib.rs | `is_public_ip` is the test of stophammer ADR 0054 §1. |
| URL check with no DNS lookup | extend | fetch-guard/src/lib.rs | The private `target_of` does the checks. A new public function gives them, and `check_url` calls it. |
| Async guarded fetch | reuse | fetch-guard/src/fetch.rs | It is the example of the per-hop check. `musicindex-fetch` uses blocking `reqwest`, so it cannot call it. |
| Feed body read | extend | fetch/src/reader.rs | `HttpFetch::fetch` gets the limit. |
| Enclosure download | extend | fetch/src/download.rs | The download gets the limit and the guarded client. |
| Bounded body read | reuse | ../musicindex-live-publisher/bounded-read | The publisher example of a bounded `reqwest` read (publisher `9e065d3`). Read it as an example. Do not add a dependency on it. |
| Guarded DNS resolver for blocking reqwest | new | fetch/src/ | Searched fetch/src, fetch-guard/src, api/src, relay-client/src and stream/src. No crate implements `reqwest::dns::Resolve`. |

## Acceptance Criteria

Mechanical:

1. The existing tests of `fetch` and `fetch-guard` pass. Each test that uses a server on `127.0.0.1` turns on the
   internal setting.
2. With the default settings, the download and `HttpFetch::fetch` refuse `http://127.0.0.1:PORT/` of a running test
   server. The test server gets no request.
3. With the default settings, a URL with the host `localhost` gives the refusal through the resolver.
4. A unit test of the redirect check refuses `http://169.254.169.254/latest/meta-data/`, `http://10.0.0.1/`,
   `http://[::1]/` and a URL with a user name, and accepts `https://example.com/`. The test makes no DNS request.
5. With the internal setting, a redirect from a test server to a different test server works. A test with the
   default settings shows that the redirect policy refuses a `Location` to `http://127.0.0.1/`. If no test server
   can be reached with the default settings, test the policy function directly.
6. A feed body of the limit plus one byte gives `FeedError::TooLarge`. A body of exactly the limit is read. A gzip
   body that decodes to more than the limit gives `FeedError::TooLarge`, and its compressed size is less than the
   limit.
7. An enclosure of the limit plus one byte gives `DownloadError::TooLarge`, with no `Content-Length` and with a
   true `Content-Length`. No file is at `path` after the error, and the folder has no temporary file.
8. `cargo tree -p musicindex-fetch -e normal` shows no `tokio` feature that the change adds without need, and
   `musicindex-fetch-guard` has no feature `fetch` in that tree.
9. The gate of `project-baseline` passes in `fetch/` and in `fetch-guard/`: `cargo build && cargo test`,
   `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check`. `cargo build --workspace --all-targets`
   passes.

Visual: none.

## Rules For The Implementer

- Write each comment in ASD-STE100 Simplified Technical English. The skill is
  `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree. The main session reads the diff and commits.
- Do not change files in `tags/`. A different task changes them at the same time.
- If an item of this task cannot be done as written, stop and report the cause. Do not select a different
  design.

## Result

Implemented on 2026-12-09.

- The two clients use one guarded builder. The resolver checks each DNS address and returns only checked addresses.
- The default clients refuse nonpublic addresses and URL credentials at the first URL and each redirect hop.
- The default clients ignore proxies. The internal address configuration removes the address checks and permits proxies.
- `check_url_without_dns` exposes the shared URL checks. `check_url` calls it before the DNS lookup.
- `AddressError` preserves a resolver refusal in the source chain of a `reqwest::Error`.
- `ReaderConfig` defaults to a 32 MiB decoded body limit. `EnclosureConfig` defaults to a 1 GiB file limit.
- The feed read stops after the limit plus one byte. The enclosure download checks `Content-Length` and the bytes read.
- An oversized download removes its temporary file and keeps an existing destination file.
- `EnclosureClient` carries the address rule and byte limit. The two error enums have `Blocked`, `TooLarge` and `#[non_exhaustive]`.

Validation:

- The `fetch/` gate passed: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, and `cargo fmt -- --check`.
- The `fetch-guard/` gate passed with the same commands.
- Fetch tests passed: 4 unit tests, 28 integration tests and 1 documentation test.
- Fetch guard tests passed: 16 address tests and 13 redirect tests.
- `cargo build --workspace --all-targets` passed.
- The dependency tree has no fetch-guard `fetch` feature. The direct Tokio dependency uses only `net`, which reqwest also enables.
- The `check_base_components.py` guard passed.

The change has no commit. `AGENTS.md` and `tags/` were not changed by this task.
