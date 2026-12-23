# Feed Task 007: One Public Rule For The Source URLs Of An Alternate

The orchestrator session asked for this step on 2026-12-23. HitIt has a copy of the rule of `index_sources`
(HitIt commit `8158fe2`, `src/media_sources.rs`). After this step, HitIt can call the crate and delete its copy.
Owner: musicindex ADR 0150 R-SOURCEORDER-3 item 1.

## Work

1. `feed/src/sources.rs`: add this public function next to `media_candidates`, and export it in `feed/src/lib.rs`:

   ```rust
   pub fn alternate_sources<'a>(
       url: Option<&str>,
       sources: impl IntoIterator<Item = &'a str>,
   ) -> Vec<String>
   ```

   It gives the source URLs in their sequence. With no source, it gives the `url`. With no source and no `url`,
   it gives an empty list. It does not trim or filter a URL, because `media_candidates` does that.
2. `ItemMedia::from_enclosures`: call the function in place of the inline rule.
3. `api/src/station.rs` and `api/src/feed_page.rs`: call the function in place of `index_sources`, and delete
   `index_sources`. The results of the callers do not change.
4. `feed/tests/media_sources.rs`: add one test of the function with three inputs: sources and a `url`, a `url` only,
   and no input.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Source rule of an alternate | extend | feed/src/sources.rs | The inline rule and `index_sources` become one function. |
| Candidate sequence | reuse | feed/src/sources.rs | `media_candidates` does not change. |

## Acceptance criteria (mechanical)

1. `musicindex_feed::alternate_sources` gives the expected list for the three inputs.
2. The repository has no function `index_sources`.
3. The current tests of `feed` and `api` pass with no change of an expected result.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.
