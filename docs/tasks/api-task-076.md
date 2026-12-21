# API Task 076: Keep The Path Of A Base In A Request URL

Owner: musicindex ADR 0157 R-NODE-1 item 3 and R-NODE-2 item 3. The orchestrator session sent the task on
2026-12-21, from a report of the Android session.

Status: done.

## Defect

`url` in `api/src/url.rs` keeps only the scheme and the authority of the base. ADR 0157 R-NODE-1 item 3 permits a
node address with a path, for example `https://example.org/musicindex`. The index base of R-NODE-2 item 3 has the same
form. With that base, a search request goes to `https://example.org/v1/search` and not to
`https://example.org/musicindex/v1/search`.

## Decisions

1. `url(base, path, pairs)` keeps the scheme, the authority and the path of `base`. It removes the query and the
   fragment of `base`. Then it removes each slash at the end of the result, and appends `path`. Thus the URL has no
   double slash between the base and the route path.
2. Examples:
   - `https://example.org/musicindex` and `/v1/search` give `https://example.org/musicindex/v1/search`.
   - `https://example.org/musicindex/` gives the same URL.
   - `https://example.org/musicindex//` gives the same URL.
   - `https://node.example` and `https://node.example/` give `https://node.example/v1/search`.
   - `https://node.example/api/#top` gives `https://node.example/api/v1/search`.
   - `https://node.example?old=1` gives `https://node.example/v1/search`.
3. Change the unit tests in `api/src/url.rs` that expect the old behavior. Their doc comment says that `path`
   replaces the path of `base`. Write the new behavior and cite ADR 0157 R-NODE-1 item 3.
4. Do not change `feed/src/cover.rs`, `feed/web/cover-address.mjs` or `node/`. The cover address removes one slash
   at the end, as ADR 0137 R-COVER-1 states.

## Cases

1. `api/cases/search-list-cases.json` has a file-level `base_url`. Add an optional case-level `base_url`. When a case
   has it, the runner uses it in place of the file-level value. Each of the three runners reads it:
   `api/tests/search_list_cases.rs`, `ffi/tests/swift/api/main.swift` and `ffi/tests/kotlin/api/ApiCases.kt`.
2. Add these cases. Each case has `owner` "musicindex ADR 0157 R-NODE-1 item 3" and `source`
   "docs/tasks/api-task-076.md". Each case has one step with the event `query` (copy the form of an existing case)
   and the expected effects:
   - base `https://example.org/musicindex`: each request URL starts with `https://example.org/musicindex/v1/`.
   - base `https://example.org/musicindex/`: the same URLs.
   - base `https://example.org/musicindex//`: the same URLs.
3. If the Swift or Kotlin runner checks the effect URLs of a step, the cases run there with no other change. Make sure
   that they do.

## Files

- Change: `api/src/url.rs`, `api/cases/search-list-cases.json`, `api/tests/search_list_cases.rs`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`.
- Change other case files in `api/cases/` only if a case there expects the old URL. Tell which ones in the report.
- Do not change `AGENTS.md`, `node/`, `feed/`, `ffi/src/node.rs` or the node runners.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request URL | extend | api/src/url.rs | The one URL function of the API client. |
| Search list case runner | extend | api/tests/search_list_cases.rs | A case can give its own base. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `ffi/tests/swift/run.sh`, and after it `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
