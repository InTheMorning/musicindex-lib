# Fetch Guard Task 001: One Hop Of A Redirect Chain

Owner: musicindex ADR 0137 R-COVER-5 item 1, at musicindex commit `9748249`. The orchestrator session sent the task on
2026-12-21. The cover runner of the website uses the hop. It follows the redirects itself, because it keeps the
`ETag` and `Last-Modified` of the last hop and sends a condition only to that URL (R-COVER-5 items 5 and 6).

Status: done.

## Decisions

1. `GuardedFetch` gets one public method. Do not make a second fetch path:
   ```rust
   pub async fn hop(&self, url: &Url, request: &HopRequest) -> Result<Hop, GuardError>
   ```
   `fetch` uses `hop` for each of its hops, and its behavior and its tests do not change.
2. `HopRequest` (with `Default`): `if_none_match: Option<String>`, `if_modified_since: Option<String>` and
   `timeout: Option<Duration>`. The hop sends `If-None-Match` and `If-Modified-Since` when they are present. The time
   limit of the hop is the lower of `timeout` and the hop limit of `with_timeouts`. Thus the caller keeps the chain
   limit. `fetch` gives the remaining chain time in `timeout`.
3. `Hop`: `url: Url` (the URL of this hop), `status: u16`, `body: Vec<u8>`, `etag: Option<String>`,
   `last_modified: Option<String>`, `retry_after: Option<String>` and `location: Option<Url>`.
   - The hop does the address check of the URL and the DNS pin, as each hop of `fetch` does now (R-COVER-5 item 1).
   - The hop does not follow a redirect. `location` is the `Location` header joined to the hop URL. A `Location`
     that is not UTF-8 text or that does not join gives `GuardError::BadLocation`. The hop reads `Location` only for
     a redirect. The hop does not check the address of `location`. The next hop checks it.
   - A status that is not a success is not an error of the hop. The caller reads `status`. `fetch` keeps
     `GuardError::Status` for its own result.
   - The hop reads the body for each status that is not a redirect, with the limit of `with_max_body_bytes`. For a
     success status, a larger body gives `GuardError::TooLarge`, and an incomplete body gives its error. For an error
     status, the hop then keeps the status and the headers and gives an empty body. Thus the caller sees each 429 and
     each 503. The body of a redirect and of a 304 is empty.
   - A header value that is not visible ASCII text gives `None` for that value.
4. Export `Hop` and `HopRequest` from the crate root with the feature `fetch`.
5. Tests in `fetch-guard/tests/redirects.rs` or a new file `fetch-guard/tests/hop.rs`, with `wiremock`:
   - A 200 hop gives the body, `ETag`, `Last-Modified` and no `location`.
   - A 301 hop with a relative `Location` gives the joined URL, an empty body and does not request the target.
   - A 304 answer to `If-None-Match` gives the status 304. The test checks that the server got the header.
   - A 429 hop gives `Retry-After` and the status, with no error.
   - A hop to an address that is not public gives `GuardError::Address`, with no request.
   - A body over the limit gives `GuardError::TooLarge`.
   - A `timeout` of 50 ms on a slow answer gives `GuardError::Timeout`.

## Files

- Change: `fetch-guard/src/fetch.rs`, `fetch-guard/src/lib.rs`, `fetch-guard/tests/`.
- Do not change other folders. A different task changes `feed/`, `ffi/` and `Cargo.lock` at the same time.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Guarded fetch | extend | fetch-guard/src/fetch.rs | The method `hop`, and `fetch` uses it. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy -p musicindex-fetch-guard --all-targets -- -D warnings`
- `cargo test -p musicindex-fetch-guard` and `cargo test -p musicindex-fetch`
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
