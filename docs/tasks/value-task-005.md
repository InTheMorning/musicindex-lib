# Value Task 005: The Rows Of The Song Part Options

Status: complete. Studio and HitIt confirmed the API on 2027-01-02.
Owners: musicindex ADR 0114 R-AMOUNT-8 to R-AMOUNT-10, and Studio ADR 0389 items 31 and 32 for the screen. The operator
decision of 2027-01-02 puts the presets and the previews into this repository.
Base: `song_part_result` of `docs/tasks/value-task-004.md`.

## Goal

An app makes one call and gets each row of the screen that compares the song part options. Studio and HitIt have no
list of options and no calculation of their own.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Result of one option | reuse | `value/src/amount.rs` | `song_part_result` gives the parts and the smallest boosts. |
| Recipient | reuse | `value/src/amount.rs` | `Entry` has the share and the fee flag. |
| Percent of a fee | reuse | `value/src/lib.rs` | `percentages` or its private part gives the share of the total before rounding. |
| Label texts | extend | `language/texts/en.ftl` | The French files have the same keys. `language/tests/texts.rs` has the checks. |
| Option rows | new | `value/src/song_options.rs` | Searched `value/src` and `api/src`. No code has a list of song part options. |

## Files

Add `value/src/song_options.rs`, `value/src/song_apps.rs` and `value/tests/song_options.rs`. Change `value/Cargo.toml`, `Cargo.lock`,
`value/src/lib.rs`, `value/src/amount.rs` (only the `Serialize` derives), `value/README.md`, `language/texts/en.ftl`,
`language/texts/fr.ftl` and, when it is necessary, `language/tests/texts.rs`. Change no other file.

## API

The module is `musicindex_value::song_options`.

```rust
pub enum SongContext { Episode, Live }

/// A group of apps that pay in the same way.
pub enum AppGroup { FeesFirst, SongPartFirst, NoSongPayments }

pub enum OptionId { InUse, Song99, Song99Fee, Song100Fee, Song95, Song95Fee, Other }

impl OptionId { pub const fn key(self) -> &'static str }
impl AppGroup { pub const fn key(self) -> &'static str }

pub struct GroupResult {
    pub group: AppGroup,
    /// The song percent, and for each recipient its percent and its smallest boost or none.
    pub result: SongPartResult,
    /// True when the percent of the song is different from the first group of the row.
    pub song_differs: bool,
    /// The same flag for each recipient, in the sequence of the input.
    pub recipients_differ: Vec<bool>,
    /// The position of the tracker that needs the largest boost. `None` when there is no recipient.
    pub largest_tracker: Option<usize>,
}

pub struct SongOption {
    pub id: OptionId,
    pub song_part: f64,
    /// One flag for each recipient, in the sequence of the input.
    pub fees: Vec<bool>,
    /// True for each recipient that tracks the boosts, in the same sequence.
    pub tracks: Vec<bool>,
    pub in_use: bool,
    /// True when the fees take the full boost, so that a song part of 100 gives the song nothing.
    /// An app must refuse a save of these values.
    pub fees_take_all: bool,
    /// The first group is the main value of the row.
    pub groups: Vec<GroupResult>,
}

pub struct SongSettings { pub song_part: f64, pub fees: Vec<bool> }

/// All rows of the table. `trackers` has the positions of the recipients that track the boosts.
pub fn song_options(recipients: &[Entry], song_part: f64, trackers: &[usize], context: SongContext)
    -> Result<Vec<SongOption>, AmountError>;

/// One row for values that the user types. The fee flags are in `recipients`.
pub fn song_option(recipients: &[Entry], song_part: f64, trackers: &[usize], context: SongContext)
    -> Result<SongOption, AmountError>;

impl SongOption { pub fn settings(&self) -> SongSettings }
```

- `song_options` gets the values in use: the fee flags in `recipients`, and `song_part`.
- `song_option` gives a row with the identifier `Other`. The app calls it again after each change of a field. The
  "Now" card of Studio uses the row with `in_use`, and the "New" card uses this row.
- `settings` is the apply step. The app writes the two values to its own model. An app can set more than one fee.
- `tracks` lets an app dim the other recipients. When `trackers` has no usable position, each recipient tracks the boosts.
- The groups of `Episode` are `FeesFirst`, `SongPartFirst` and `NoSongPayments`.
- The groups of `Live` are `FeesFirst` (apps that follow the live song) and `NoSongPayments` (apps that do not).
- "Other apps: ..." of Studio shows the group `SongPartFirst`, and only in a cell whose flag is true. The flags compare the
  exact percents with a tolerance of 1e-9, because two methods can give different last digits.
- `largest_tracker`: a tracker with no smallest boost comes before all numbers. When two are equal, the first one applies.
- Each result type has `serde::Serialize`, also `SongPartResult` and `RecipientResult`. `OptionId` and `AppGroup` give
  their keys. The field names stay as in Rust. The crate gets the dependency `serde`.
- An empty recipient list gives empty recipient results and no error.
- `fees_take_all` is a flag and not an error. The compare table must open for a show that has this fault now, because its
  other rows are the correction. Calculate it from the `FeesFirst` result with a song part of 100: the flag is true when
  the song percent is 0 with the tolerance of 1e-9. It is thus independent of `song_part`, and also true when the only
  recipient that is not a fee has the share 0. It is false for an empty list.

## The apps of each group

The module `musicindex_value::song_apps` has the list as data. An app holds no list of app names.

```rust
pub enum FactSource { Test, Code, Operator }   // keys: test, code, operator
pub struct AppCut { pub percent: f64, pub on_top: bool }
pub enum AppNote { NoOwnValueBlock }           // key: no-own-value-block

pub struct AppFact {
    pub context: SongContext,                  // keys: episode, live
    pub group: AppGroup,
    pub app: &'static str,
    pub source: FactSource,
    /// The date of the test, of the examined code or of the statement, as YYYY-MM-DD.
    pub date: &'static str,
    /// The part that the app takes. `on_top` is true when the listener pays it in addition to the boost.
    pub cut: Option<AppCut>,
    pub note: Option<AppNote>,
}

pub const APP_FACTS: &[AppFact];
pub fn group_apps(context: SongContext, group: AppGroup) -> impl Iterator<Item = &'static AppFact>;
```

| Context | Group | App | Source | Date | Cut | Note |
| --- | --- | --- | --- | --- | --- | --- |
| episode | fees-first | Rainbrook | code | 2027-01-02 | | |
| episode | fees-first | Podcast Guru | test | 2026-12-04 | 5, in the boost | |
| episode | fees-first | Castamatic | test | 2026-12-04 | 3, on top | |
| episode | fees-first | podverse-rn | code | 2025-04-14 | | |
| episode | song-part-first | Boost Me Bitch | code | 2026-11-03 | | |
| episode | song-part-first | v4vmusic.com | operator | 2027-01-02 | | |
| episode | no-song-payments | Podverse v5 | test | 2026-12-04 | | |
| live | fees-first | Podcast Guru | test | 2026-12-04 | 5, in the boost | |
| live | fees-first | Rainbrook | code | 2026-12-03 | | |
| live | fees-first | Boost Me Bitch | code | 2026-11-03 | | |
| live | no-song-payments | Castamatic | test | 2026-12-04 | | no-own-value-block |

The sources are `research_notes/music-feeds/host-out-of-song-share.md` and
`research_notes/podcast-apps/live-value-app-tests.md` in `../musicindex-research`. The live entry of Boost Me Bitch comes
from its file `lib/v4v/live-block.ts` at `a860021`. Put the sources in the module documentation. The note of Castamatic
means that the live item of the test had no value block of its own. The results of the rows include no app cut.

## Rule for the presets

The presets are one constant table with a song part and a fee mark in each line. The two contexts use the same table.

1. The first row has the values in use.
2. The other rows follow in this sequence: 99 with no fee, 99 with a fee, 100 with a fee, 95 with no fee, 95 with a fee.
3. When a preset is equal to the values in use, there is one row. It is the first row, it has the identifier of the
   preset, and `in_use` is true. In all other cases the first row has the identifier `InUse`.
4. A preset with a fee marks one recipient: the smallest share above 0 of the recipients in `trackers`. When `trackers`
   has no usable position, all recipients are candidates (R-AMOUNT-10 item 3).
5. There is no row with a fee in these cases:
   - No candidate has a share above 0.
   - Two or more candidates have the smallest share (R-AMOUNT-10 item 3).
   - The fee takes more than 5 % of the full boost. The percent is the share divided by the total of the shares, before
     rounding. It is not the share number (R-AMOUNT-10 item 2).
6. A position in `trackers` that no recipient has is ignored.

## Cases that the tests must have

- An empty recipient list, and a list with one recipient.
- The shares 50, 49 and 1: all trackers give fee rows. With only the two hosts as trackers, there is no row with a fee.
- Shares that do not total 100: 500, 490 and 10 give fee rows, and 1, 1 and 1 give none.
- A fee of 5 % gives fee rows, and a fee of more than 5 % gives none.
- Values in use that are equal to a preset, and values that are not.
- For "99 with a fee", the song and the bot differ, and the two hosts do not.
- The JSON form of one row and of one app fact, with the keys. Each key in the JSON is equal to the result of `key`.
- `fees_take_all`: each recipient is a fee, one recipient is a fee, a fee with a recipient of the share 0, one fee of two,
  and an empty list. `song_options` gives all its rows for a show whose recipients are all fees.
- `largest_tracker`: a tracker with no smallest boost, two equal trackers, and an empty recipient list.
- The app list: each line of the table above, and no live entry with `song-part-first`.
- Both contexts give the same rows, with the groups of the context.
- A song part that is not valid gives `AmountError::RemotePercentage` in the two functions.

## Choices

The orchestrator session made these choices on 2027-01-02. They are open for the operator, who can change them.

1. The limit for a fee and the rule for two equal shares. R-AMOUNT-10 owns the two.
2. A preset sets all fee flags. It can remove the fee of a recipient that the user did not select. The first row has the
   values in use, so the user can go back. The alternative is a preset that keeps the other fees.
3. The sequence of the presets is the sequence of Studio, as the rule above gives it.
4. There is no reason line, such as "The hosts track the boosts". HitIt removes it.

## Open points

1. The percent form below 0.1 waits for the operator. The rows give exact values.
2. The song part in use of an episode with no song payment. Each app gives it as input, and this crate has no default.

## Words

The labels go into `language/texts`. The `value` crate uses `language` only in its tests. Each label has a `Message`
in `language/src/lib.rs`. The words come from
`../musicindex/docs/glossary.md`, section "Show Payment Options". Use its English and French words without a change, with
a comment that names the section. `fr-CA.ftl` has no change when the glossary gives no different word.

- `song-option-` and the key of `OptionId`: `in-use`, `song-99`, `song-99-fee`, `song-100-fee`, `song-95`,
  `song-95-fee` and `other`. The texts with a fee have the value `$name`, the name of the fee recipient.
- `song-apps-episode-` with `fees-first`, `song-part-first` and `no-song-payments`.
- `song-apps-live-` with `fees-first` and `no-song-payments`.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-value -p musicindex-language`. The crates must build with Rust 1.93. If the code gives a value
that does not agree with this packet, stop and report it.

Write all prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files
in `target/` and delete them. Report each choice that this packet does not give.
