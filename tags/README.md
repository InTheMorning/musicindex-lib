# Audio tags

`musicindex-tags` reads and writes podcast and ID3 tags.
musicindex ADR 0101, ADR 0136 and ADR 0149 own the rules.

## App boundary

The app supplies tag values and remote resources through `ReferenceSource`.
The crate makes no network calls for those resources.
The app supplies the image and funding link of a remote song when it has them.
Each known bad frame needs a test file in `tests/id3v2.rs`.

`contributors_value` writes the text of `TXXX:Podcast Contributors`, and `parse_contributors` reads it.
An app does not join or divide this text.

## Open choice

A funding link with more than 512 characters is not valid (`MAX_FUNDING_URL_CHARS` in `feed/src/funding.rs`).
This choice is open for the operator.

## Check

Run `cargo test -p musicindex-tags` from the repository root.
