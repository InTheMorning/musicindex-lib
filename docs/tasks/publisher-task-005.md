# Task 005: The Four Link States

Owner: musicindex ADR 0143 R-LINKSTATE-1 to R-LINKSTATE-4, at musicindex commit `1c10054`. The operator accepted the
four states, the labels, the help texts and the marker on 2026-12-12. Also: ADR 0117 R-CORE-1 and R-CORE-5. The
source is the task of the orchestrator session of 2026-12-12.

## Goal

The crate gives the state of a link as a typed value. Each state has a label, a help text, a marker and a row text.
These values come from one module. The crate also gives what a tap on a link opens.
It divides the links of an entity page into its works and its claims. Studio, Rainbrook and Rainbrook for Android use these values.

## Files

- Read: musicindex ADR 0143, ADR 0132 items 79 to 94, `publisher/src/release_artist.rs` and
  `publisher/src/row_text.rs`.
- Change: `publisher/src/link_state.rs` (new), `publisher/src/release_artist.rs`, `publisher/src/lib.rs`,
  `publisher/cases/publisher-cases.json`, `publisher/tests/publisher_cases.rs`, `ffi/src/publisher.rs`,
  `ffi/tests/swift/publisher/main.swift`, `ffi/tests/kotlin/publisher/PublisherCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Link row of a release | extend | publisher/src/release_artist.rs | `ReleasePublisherRow` holds `two_way_validated` and the role agreement. It gets the method `link_state`. An entity page uses the same row, with the GUID of the work in `feed_guid`. |
| Role agreement | reuse | publisher/src/release_artist.rs | `ReleasePublisherRow::agreement` compares the two `rel` values when the row gives no `role_agreement`. |
| Link state words | new | publisher/src/link_state.rs | Searched `publisher/src/row_text.rs` (`TypeWord`, `RowDot`), `publisher/src/roles.rs`, `api/src/search_list.rs` (`RowTarget`) and `api/src/feed_page.rs` on 2026-12-12. `TypeWord` gives the hollow dot of a search row, not a link state. `RowTarget` is in `musicindex-api`, and `musicindex-publisher` cannot use it. |
| Release link binding | reuse | ffi/src/publisher.rs | `ReleasePublisherLink` is the input of each new binding function. |
| Case file and runners | extend | publisher/cases/publisher-cases.json | Two new sections: `link_states` and `entity_page_works`. |

## Design

- `LinkState`: `Confirmed`, `RoleFromRelease`, `Claim` and `Name`. The methods `label`, `help_text`, `marker`,
  `on_entity_page` and `row_text` give the words of R-LINKSTATE-2 and the marker of R-LINKSTATE-3.
- `ReleasePublisherRow::link_state`:
  - `two_way_validated` false gives `Claim`.
  - Two-way with the agreement `both` gives `Confirmed`.
  - Two-way with the agreement `one_side` or none gives `RoleFromRelease`.
  - Two-way with the agreement `conflict` gives `None`.
- `link_state(None)` gives `Name`, a name with no feed.
- `link_tap`: a link with a feed opens its entity page. A name with no feed starts a search for the name
  (R-LINKSTATE-2 item 4).
- `entity_page_works`: the works of `Confirmed` and `RoleFromRelease` links are listed. The works of claims are in a
  different list. A link with no state is in no list. A work is in a list one time, and a listed work is not a claim.
- The binding gives `LinkState`, `LinkMarker`, `LinkStateView`, `LinkTap` and `EntityPageWorks`, and the functions
  `link_state`, `link_state_view`, `link_row_text`, `link_tap` and `entity_page_works`.

## Acceptance Criteria

Mechanical:

1. The `link_states` cases give each of the four states, its label, its help text, its marker, its row text and its
   tap (ADR 0143 mechanical checks 1 and 2).
2. The `entity_page_works` cases list only the works of states 1 and 2, and give the claims in a different list.
3. The Rust test, the Swift runner and the Kotlin runner run the two sections.
4. The gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none in this repository. ADR 0143 visual checks 1 and 2 belong to the apps.

## Orchestrator Choices, 2026-12-12

The orchestrator session answered on commit `84f7966`.

- Orchestrator choice: a two-way link whose two sides give different roles has no state. It does not count
  (musicindex ADR 0132 item 84), and `entity_page_works` puts it in no list.
- Orchestrator choice: a two-way link with a role from one side only gets `RoleFromRelease` (ADR 0132 item 83).
- Orchestrator choice: a tap on a claim with a feed opens the entity page of that feed. That page shows the claim in
  its claim section (ADR 0143 R-LINKSTATE-1 item 2), as the site does.
- Orchestrator choice, open for the operator: the row text of state 4 follows R-LINKSTATE-2 item 2 literally, thus
  "Artist · name".
