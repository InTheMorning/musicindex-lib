# Value

`musicindex-value` gives value shares, payment splits and short addresses.
musicindex ADR 0075, ADR 0076 and ADR 0114 own the rules.
Research: `research_notes/podcast-apps/value-split-fee-2026-11-15.md` in `../musicindex-research`.

## Recipient Addresses

The `address` module checks recipient addresses (Rainbrook ADR 0047 §Payable destinations).
Use `address::payable_address` before you calculate the percents.
The cases are in `value/cases/payable-addresses.json`.

## Song Part

`amount::song_part_result` gives the boost percents for the song and each show recipient.
It gives the sum of the show recipient percents.
It also gives the smallest boost in full sats that pays the song or each show recipient 1 sat.
The function uses the millisat division of `split_amount` to find that boost.
musicindex ADR 0114 R-AMOUNT-8 and R-AMOUNT-9 own the rules.
Studio and HitIt can use the result to show the effect of each method.
The cases are in `value/cases/song-part.json`.

For a spoken chapter with no time split, use a song part of 0 and `SongMethod::NoSongPayments`.
For a time split with its own recipients, use `amount::own_recipients_result`.
It gives the percents and minimum boosts for its own recipients and the show recipients.
The app must prevent a write of these recipients when `fees_take_all` is set.
The result is for payable recipients only. An app that pays uses `EpisodeSongs::boost` and `boost_shares` of `api/`.

If no own recipient is payable, the boost pays only the show fees. The remainder stays unpaid.
The cases are in `value/cases/own-recipients.json`. musicindex ADR 0114 R-AMOUNT-11 and R-AMOUNT-12 own the rules.

A manual boost during a song that the app cannot pay sends only the show part.
The song part stays unpaid (musicindex ADR 0114 R-AMOUNT-12).
See `value/cases/amounts.json` for an example.

`amount::song_merge_percents` gives the unrounded percents for a song time split.
`amount::own_recipients_percents` gives the unrounded percents for a time split with its own recipients.
The cases are in `value/cases/merge-percents.json`.
An app divides the full boost by the shares of a live list.
Do not publish a live list when the total of the calculated percents is below 100.

`song_options::song_options` gives the rows that Studio and HitIt use to compare song parts.
`song_options::song_option` gives one preview for the values the user enters.
`SongOption::settings` gives the song part and fee flags to put in the editor.
The app must prevent a write of these settings when `fees_take_all` is set.
musicindex ADR 0114 R-AMOUNT-8 to R-AMOUNT-10 own the rules.

Use `musicindex_language::song_option::values_text` for the values of each row.
Give it `SongOption::song_part` and the recipient names for the set flags in `SongOption::fees`.
Give the names in recipient sequence.
The keys `song-option-in-use` and `song-option-other` give the labels above the values.

`song_apps::group_apps` gives the apps for each context and payment group.
The label of a group has the key `song-apps-` plus `SongContext::key`, a hyphen and `AppGroup::key`.
`musicindex_language::Message::from_key` gives the message.

`song_apps::OWN_RECIPIENTS_FACTS` gives the app facts for time splits with their own recipients.
The label of a group has the key `own-recipients-apps-` plus `OwnRecipientsGroup::key`.
`OwnRecipientsFact::notes` has the cases where an app does not pay these recipients.
The app cuts are data for display. The row calculations exclude the app cuts.

The rows give exact percents. `musicindex_language::number::percent` gives the text of each percent, and an app does not
format it.

For each app fact, use the key `song-fact-source-` plus `FactSource::key`.
Use `musicindex_language::date::short_date` to format the date, then give it as `date` with `Value::Text`.
For an app cut, use `song-fact-cut-` plus `AppCut::key`.
Use `musicindex_language::number::cut_percent` to format the cut, then give it as `percent` with `Value::Text`.
For a note, use `song-fact-note-` plus `AppNote::key`.

## Copies

Studio keeps a JavaScript copy of the percentage function.
The decision to move that copy stays open in musicindex ADR 0075.
The website keeps a JavaScript copy of the percentage function in `search.html`.
These copies must pass `value/cases/percentages-cases.json`. A copy that differs is a defect of the copy.

A half in the percent text rounds up. A JavaScript copy rounds the digits of `String(percent)`, the shortest decimal
text, because `toFixed(1)` rounds the binary value.

Apps with a JavaScript short-address function test it against the shared vectors.
Rainbrook keeps a byte-identical copy of the amount cases.

## Check

Run `cargo test -p musicindex-value` from the repository root.
