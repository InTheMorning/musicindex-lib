# Publisher Task 006: No Name Match When A Feed Has An Agreed Role

Owner: musicindex ADR 0156 item 79 and musicindex ADR 0158 R-AGREED-1. The orchestrator session sent the task on
2026-12-21, from an Astra review of api task 075.

Status: done.

## Defect

`publisher_kind` in `publisher/src/kind.rs` reads only the known roles of `agreed_roles`. A feed with one confirmed
link and only an other agreed role, for example `["studio"]`, has no known role. Then the function infers an artist
from the name match of a confirmed release artist. ADR 0156 item 79 permits this inference only when no link has an
agreed role. So the feed shows in the Artists scope and in Backstage.

## Decisions

1. When the row has one or more agreed role words (each word of `rel_set` of each `agreed_roles` value, known or
   other), `publisher_kind` does not infer an artist. With no known role, the kind is `Kind::Feed` and `inferred` is
   `false`.
2. With no agreed role word, the inference stays as it is.
3. `publisher_scope_roles` uses `publisher_kind`, so it needs no change. Make sure that a studio-only row has no
   `KnownRole::Artist` in its scope roles.

## Cases

Add to the section `kinds` of `publisher/cases/publisher-cases.json`, with `owner` "musicindex ADR 0156 item 79":

- A row with `agreed_roles: ["studio"]`, `two_way_link_count: 1`, and a confirmed release artist with the title of
  the feed. The expected kind is `feed`, `inferred` is `false` and `roles` is empty. Copy the form of the existing
  name match case for the other fields, and give the expected `group` that the crate gives for a feed.
- The same row with `agreed_roles: ["Studio", "hosting"]`, with the same result.
- Keep the existing name match case with no agreed role. It must still give an inferred artist.

If a case of a different section (for example `search_row_type_words`) or of `api/cases/` expected the old result,
change it and tell which one in the report.

## Files

- Change: `publisher/src/kind.rs`, `publisher/cases/publisher-cases.json`, and `publisher/tests/publisher_cases.rs`
  only if the runner needs it.
- Do not change `AGENTS.md`, `api/src/url.rs`, `node/`, `ffi/src/node.rs` or the runners in `ffi/tests/`. A different
  run changes `api/src/url.rs`, `api/cases/search-list-cases.json`, `api/tests/search_list_cases.rs` and the api
  runners at this time.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Publisher kind | extend | publisher/src/kind.rs | The one kind function. |
| Agreed role words | reuse | publisher/src/roles.rs | `rel_set` gives the words. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- Do not run `ffi/tests/swift/run.sh` or `ffi/tests/kotlin/run.sh`. The main session runs them after the other run.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
