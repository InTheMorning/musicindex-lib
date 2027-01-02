# Value Task 010: An Unpaid Part And The Merge Percents

Status: complete.
Owner: musicindex ADR 0114 R-AMOUNT-4 and R-AMOUNT-11. Operator decision of 2027-01-02, through the suite orchestrator:
the part of a recipient that an app cannot pay is not paid, and the show does not get it.

## Goal

A time split whose own recipients are all not payable pays only the show fees. The live publisher gets the percents of a
time split from this repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Payment split | reuse | `value/src/amount.rs` | `split` with `take_percent` already gives each percent of this task. |
| Episode boost | extend | `api/src/boost/episode_songs.rs` | `boost` gets the new result of a local split. |
| Boost parts | reuse | `api/src/boost/plan.rs` | `boost_shares` pays the show fees when the song block is empty. |

## Part 1: A Local Split With No Payable Recipient

1. In `EpisodeSongs::boost`, a `Local` split with no destination no longer calls `episode_boost`.
2. If the episode has a payable fee recipient (`self.value.destinations` has an entry with `fee`), give a target. Its
   payload names the episode, has no destinations of its own and has the episode part with 100 percent. `boost_shares`
   then gives the fee its part and each other show recipient 0.
3. If the episode has no payable fee recipient, give `Ready` with no target, no show and no note.
4. Do not change `on_demand_payload` for its other callers: an empty list gives `None` there.
   If you need a payload with no destinations, extend the code. Do not make a copy of the payload literal.
5. Do not change the `Remote` branch or `BoostUnknownEpisodeSong`. A song that the app cannot pay is an open question.
6. In `api/cases/boost/episode-songs-cases.json`, change position 21 of "Local splits and equal starts limit payment and
   navigation". Add a case with a show fee and a local split whose recipients are all not payable, for 1,000 sats.
   Add a case where one of two own recipients is not payable: the other own recipient gets the full part of the block.
   Keep the format that the Rust, Swift and Kotlin runners read.
7. Correct the documentation of `own_recipients_result` in `value/src/amount.rs`. It says that the boost pays the full
   show block when no recipient is payable. Look for the same statement in the README files and correct it.

## Part 2: The Merge Percents

1. In `value/src/amount.rs`, add:
   - `TimeSplitPercents { pub show: Vec<f64>, pub block: Vec<f64> }`, in input order, with the derives of `SongPartResult`.
   - `song_merge_percents(show: &[Entry], song: &[Entry], remote_percentage: f64) -> Result<TimeSplitPercents, AmountError>`.
   - `own_recipients_percents(show: &[Entry], own: &[Entry]) -> TimeSplitPercents`.
2. The two functions call `split` with an amount of 100.0 and `take_percent`. Write no new arithmetic.
   `own_recipients_result` uses `own_recipients_percents` for its percents.
3. A song with no usable share leaves the song part unpaid. The total is then less than 100. Say this in the documentation.
   Also say that an app divides the full boost by the shares of a live list. A caller must not publish a list with
   such a total.
4. The shares have the rule of `percentages`. One recipient alone gets the full part of its block, whatever its share. In a
   longer list, an entry with no valid share gets 0. The functions do not round and do not scale to 100.
5. Add `value/cases/merge-percents.json` and `value/tests/merge_percents.rs`. Compare with a tolerance of 1e-9. Cases:
   - Show 95 and a fee of 5, song 50 and 50, 90 percent: song 42.75 and 42.75, show 9.5, fee 5.
   - No show recipient, with 0, 50 and 100 percent: the song gets 100.
   - Only fees in the show, one fee and two fees of 5 and 15: the song gets 0.
   - Song shares of 0 and 0, 90 percent, show 95 and a fee of 5: song 0 and 0, show 9.5, fee 5.
   - A fee flag on a song recipient changes nothing.
   - Own shares 1 and 3, show fee 5 and host 95: own 23.75 and 71.25, fee 5, host 0.
   - Own recipients with no valid share and a show fee of 5: own 0, fee 5, host 0.
   - A percent of -1, 101 and NaN gives `AmountError::RemotePercentage` (a Rust test, because JSON has no NaN).
6. Name the functions and the case file in `value/README.md` and in the crate documentation of `value/src/lib.rs`.

## Acceptance criteria

Mechanical: `cargo fmt --all --check`, `cargo clippy -p musicindex-value -p musicindex-api --all-targets -- -D warnings`
and `cargo test -p musicindex-value -p musicindex-api` pass. The main session runs the Swift and Kotlin runners.

Visual: none.

## Rules for the delegate

Write prose in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Do not
change other repositories. Do not put temporary files of more than 100 MB in `/tmp`.
