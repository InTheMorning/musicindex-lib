# Value Task 004: The Results Of A Song Part Option

Status: complete.
Owner of the rules: musicindex ADR 0114 R-AMOUNT-8 and R-AMOUNT-9 (`../musicindex/docs/adr/`).
Background: `../musicindex-research/research_notes/music-feeds/host-out-of-song-share.md`, section "Options For A Show
That Keeps 1%".

## Goal

One function gives the part of the song and of each show recipient for one song part and one method. It also gives the
smallest boost that pays each recipient 1 full sat. Studio and HitIt show these values.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Split of a payment | extend | `value/src/amount.rs` | `split_amount` has the division. The new function uses the same code. |
| Shares method | reuse | `value/src/lib.rs` | `fractions` gives each share of a block. |
| Case runner | new | `value/tests/song_part.rs` | Searched `value/tests/amounts.rs`. Its cases have a payment and parts in millisats, and Rainbrook keeps a byte-identical copy of its case file. |

## Files

Change `value/src/amount.rs`, `value/src/lib.rs` (module documentation only) and `value/README.md`.
Add `value/cases/song-part.json` and `value/tests/song_part.rs`. Change no other file.
Do not change `value/cases/amounts.json` or `value/tests/amounts.rs`.

## Design

Add this public API to `value/src/amount.rs`:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SongMethod { FeesFirst, SongPartFirst, NoSongPayments }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecipientResult { pub percent: f64, pub smallest_boost_sats: Option<u64> }

#[derive(Clone, Debug, PartialEq)]
pub struct SongPartResult { pub song_percent: f64, pub recipients: Vec<RecipientResult> }

pub fn song_part_result(recipients: &[Entry], song_part: f64, method: SongMethod)
    -> Result<SongPartResult, AmountError>
```

1. Keep one division. Move the body of `split_amount` into one private generic function. It takes the amount and a `take`
   function. `split_amount` gives a `u64` amount and the current `take`, which rounds down. The percents use an `f64`
   amount of 100 and a `take` with no rounding. The results of `split_amount` must not change.
2. Each method makes a `Payment` with no app percent:
   - `FeesFirst`: the recipients as given, and one song block with `song_part` and one entry.
   - `SongPartFirst`: the same, with `fee: false` for each recipient.
   - `NoSongPayments`: `fee: false` for each recipient, and no song block. `song_percent` is 0.
3. `song_part` must be finite and from 0 to 100 for each method. If not, give `AmountError::RemotePercentage`.
4. `smallest_boost_sats` is the smallest number of full sats for which the millisat division gives the recipient 1,000
   millisats or more. Find it with the millisat division, not with `100 / percent`, so that it agrees with a payment.
   The part does not decrease when the boost increases, so a doubling search and then a binary search find it.
   It is `None` when the percent is 0. It is also `None` above 2^53 millisats, where the arithmetic is not exact.
5. The documentation of the function states that `SongPartFirst` and `NoSongPayments` describe other apps, and that no
   suite app pays with them. It gives one example as a doctest (option 3 below, `FeesFirst`).

## Cases

`value/cases/song-part.json` has an `about` text and `cases`. Each case has `name`, `recipients` (`share` text or `null`,
and `fee`), `song_part`, `method` (`fees_first`, `song_part_first`, `no_song_payments`), `song_percent` and `expected`
(`percent` and `smallest_boost_sats` for each recipient). Compare percents with a tolerance of 1e-9.
HH is the shares 50, 49 and 1. "Bot fee" marks the recipient with the share 1 as a fee.

| Recipients | Song part | Method | Song % | Recipients % | Smallest boost |
| --- | --- | --- | --- | --- | --- |
| HH | 99 | fees first, and song part first | 99 | 0.5, 0.49, 0.01 | 200, 205, 10000 |
| HH, bot fee | 100 | fees first | 99 | 0, 0, 1 | null, null, 100 |
| HH, bot fee | 100 | song part first | 100 | 0, 0, 0 | null, null, null |
| HH, bot fee | 99 | fees first | 98.01 | 0.5, 0.49, 1 | 200, 205, 100 |
| HH, bot fee | 99 | song part first | 99 | 0.5, 0.49, 0.01 | 200, 205, 10000 |
| HH | 95 | fees first, and song part first | 95 | 2.5, 2.45, 0.05 | 40, 41, 2000 |
| HH, bot fee | 95 | fees first | 94.05 | 2.5, 2.45, 1 | 40, 41, 100 |
| HH, and HH with bot fee | 99 | no song payments | 0 | 50, 49, 1 | 2, 3, 100 |
| HH | 0 | fees first | 0 | 50, 49, 1 | 2, 3, 100 |
| 1, 1, 2 (fee) | 50 | fees first | 25 | 12.5, 12.5, 50 | 8, 8, 2 |
| 1, 1, 1 | 0 | fees first | 0 | 100/3 each | 3, 3, 3 |
| One recipient, share 0 | 90 | fees first | 90 | 10 | 10 |
| One recipient, a fee | 90 | fees first | 0 | 100 | 1 |
| One recipient, a fee | 90 | song part first | 90 | 10 | 10 |
| 100, 0 | 50 | fees first | 50 | 50, 0 | 2, null |
| 100, null | 50 | fees first | 50 | 50, 0 | 2, null |
| 0, 0 | 50 | fees first, and song part first | 100 | 0, 0 | null, null |
| 0, 0 | 50 | no song payments | 0 | 0, 0 | null, null |

If the code gives a different value, do not change the table. Stop and report it.

Also test in Rust:

- A song part of -1, 101 and NaN gives `AmountError::RemotePercentage` for each method.
- For each `fees_first` case, `split_amount` gives 1,000 millisats or more at the smallest boost, and less at 1 sat less.

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-value --all-targets -- -D warnings` and
`cargo test -p musicindex-value`. The crate must build with Rust 1.93.

Write all prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Delete your temporary
files. Report each choice that this packet does not give.
