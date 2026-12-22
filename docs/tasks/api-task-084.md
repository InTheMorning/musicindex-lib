# API Task 084: The Second Part Of The Audit Corrections

Owner: the rule that each decision names. The orchestrator session asked for this work on 2026-12-22.

Status: the code and the tests are complete.

## Decisions

1. `FeedReader` follows each redirect hop itself (musicindex ADR 0092 R-STATION-1 item 2). Before each hop, it
   examines the stopped hosts and waits for the minimum interval of the hop host.
   - The trait `FetchDocument` gets the method `fetch_hop`. It gives the enum `FetchHop`: `Body(Vec<u8>)` or
     `Redirect(String)` with the absolute URL. The default calls `fetch` and gives `Body`, so a closure operates as
     before.
   - `HttpFetch::fetch_hop` sends one request with a client that follows no redirect. It does the address check of
     musicindex ADR 0136 R-PUBLIC-1 at each hop. `HttpFetch::fetch` follows the hops with no host limits.
   - The two loops use one function. The function follows a maximum of 10 redirects, and then gives
     `FeedError::Transport` with the text "too many redirects".
   - The statuses 301, 302, 303, 307 and 308 with a good `Location` are a redirect. A relative `Location` joins the
     URL of the hop. A `Location` with a raw space or with raw UTF-8 text operates as before. Each other 3xx answer
     gives `FeedError::Status`.
   - An error names the URL of the hop that failed. The host of an HTTP 429 answer stops, and the host that
     redirected to it does not stop.
   - The time limit of 30 seconds applies to each hop.
   - `GuardAdapter` of `runner-common/` also gives `fetch_hop`, through `GuardedFetch::hop`. The `Throttled` error of
     the hop has the `Retry-After` value.
   - The enclosure download keeps its automatic redirect, because item 2 has no rule for it.
2. A release row or a track row of the Library segment New with an empty release artist shows "Unknown artist"
   (musicindex ADR 0122 R-CLIENT-3 item 2). `private_release_row` uses `release_credit_line` for each release. A
   release of the group podcast with no author has no credit text.
3. `transcode_wav_to_flac` has direct tests (musicindex ADR 0094 R-CONVERT-5 item 2).
4. `parse_share` gives `None` for a number that is not finite, for example `NaN`, `inf` or `1e999`. A total of the
   shares that is not finite has the same result as the total 0 (musicindex ADR 0075 R-VALUE-5 items 2 to 5). Each
   item of `percentages` is `None`, and each part of `split_amount` is 0.
5. `fetch-guard/` has the one parser of `Retry-After`. `RetryAfter::parse(text)` gives `After(Duration)` for a number of
   seconds, or `At(SystemTime)` for one of the three HTTP date forms. `RetryAfter::wait(now)` gives the wait, and a
   past date gives zero.
   - The parser trims the text. Only ASCII digits are a number. A number with a sign is not a valid value.
   - `parse_retry_after` of `musicindex-fetch` keeps its signature and calls the parser with the current time.
   - `retry_after_secs` of `musicindex-api` calls the parser. The `now_ms` of the crate is a monotonic clock, and the
     crate reads no clock (musicindex ADR 0121 R-IO-1). Thus a date gives the default of 30 seconds, as before.
   - A negative integer gives 0 seconds in `musicindex-api`, as before. The case files have this result.
6. `norm_name` uses `fold_marks` of `musicindex-search` as its first step, so "Beyoncé" matches "Beyonce"
   (musicindex ADR 0067 items 79 and 80). The website gets the same change from the orchestrator session.

## Files

- Item 1: `fetch/src/reader.rs`, `fetch/src/client.rs`, `fetch/src/lib.rs`, `fetch/tests/station.rs`,
  `runner-common/src/fetch.rs` and its tests.
- Item 2: `api/src/library/new_items.rs`, `api/src/library/private_feed.rs`, `api/tests/playlists_private_cases.rs` and
  one case in `api/cases/new-items-cases.json`.
- Item 3: the test module of `convert/src/lib.rs`.
- Item 4: `value/src/lib.rs` and `value/tests/percentages.rs`. Do not change `value/cases/amounts.json`, because
  Rainbrook has a copy with the same bytes.
- Item 5: a new file `fetch-guard/src/retry_after.rs`, `fetch-guard/src/lib.rs`, `api/src/paging.rs`,
  `fetch/src/reader.rs` and the `Cargo.toml` files. Use `httpdate`. The parser compiles without the feature `fetch`.
  `musicindex-api` uses `default-features = false`. Remove `chrono` from `fetch/Cargo.toml`.
- Item 6: `publisher/src/names.rs` and new cases in the section `names` of `publisher/cases/publisher-cases.json`. Keep
  the format of the file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed reader | extend | `fetch/src/reader.rs` | It has the host limits. |
| Address check | reuse | `fetch/src/client.rs` | `client_builder` and `check_url` have the public address rule. |
| One request of the runners | reuse | `fetch-guard/src/fetch.rs` | `GuardedFetch::hop` follows no redirect. |
| Release credit line | reuse | `publisher/src/row_text.rs` | `release_credit_line` has the fallback text. |
| Diacritic fold | reuse | `search/src/name_order.rs` | `fold_marks` is the fold of the Library match. |
| `Retry-After` parser | new | `fetch-guard/src/retry_after.rs` | Searched `api/`, `fetch/`, `fetch-guard/` and musicindex-covers. Each one had its own parser. |

## Acceptance Criteria

Mechanical:

- A reader test proves each of these conditions of a redirect target host:
  - The interval applies between the hop and the subsequent request to that host.
  - A stopped host gets no request, and the error is `HostStopped` with that host.
  - A 429 answer at the hop stops only the hop host.
- A test proves that an eleventh redirect gives an error, and that a relative `Location` operates.
- A test proves that `HttpFetch::fetch_hop` with the default configuration refuses an internal address.
- A test of the parser covers seconds, spaces, the three date forms, a past date, `-4`, `+4`, empty text and other text.
- The tests of `transcode_wav_to_flac` prove two conditions. A good conversion gives the FLAC path and deletes the
  WAV. A failed conversion keeps the WAV and leaves no FLAC file.
- The tests of `value/` cover `NaN`, `inf`, `-inf`, `1e999` and the shares `1e308` and `1e308`, also in `split_amount`.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
  Write the notices file again with `UPDATE_NOTICES=1 cargo test -p musicindex-ffi --test third_party_notices`.

There is no visual criterion.

## Rules For The Delegate

Do not commit. Do not edit a different repository. Write each comment in the style of
`/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Put a build file only in `target/`. Do not change `AGENTS.md` or this
file.
