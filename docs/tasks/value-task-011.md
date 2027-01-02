# Value Task 011: A Song That The App Cannot Pay

Status: complete. The operator confirmed the rule and the
amount of the Send button on 2027-01-02, through the suite orchestrator.
Owner: musicindex ADR 0114 R-AMOUNT-12. An operator decision of 2027-01-02, through the suite orchestrator, applies the
rule also to a song that the app cannot find. It replaces Rainbrook ADR 0047, section "The value of an on-demand item",
item 7, for a manual boost.

## Goal

A manual boost during a song that the app cannot pay sends only the part of the show. The song part is not paid, and the
app can show its amount before the send.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Episode boost | extend | `api/src/boost/episode_songs.rs` | The `Unknown` branch gets the same result as a local split with no payable recipient. |
| Boost preview | extend | `api/src/boost/sheet.rs` | `ManualBoostPreview` gets the amount that is not paid. |
| Button and footer text | extend | `api/src/boost/sheet.rs` | The two functions read the sent amount from the preview. |
| Texts | extend | `language/texts/en.ftl` | The note changes, and three messages are new. |
| Preview binding | extend | `ffi/src/boost.rs` | The record gets the same field, and the text gets a function. |

## Design

1. In `EpisodeSongs::boost`, the `EpisodeSongPayment::Unknown` branch no longer pays the full show block. Use the code of
   Task 010 for a local split with no payable recipient, with the `percentage` of the split in place of 100. Write one
   private function for the two branches.
2. The payload names the episode. Its own destinations are empty. Its episode part has the percentage of the split and the
   show recipients. The show fees and the other show recipients then get the same parts as with a known song.
3. Give a target only when the show gets a part: it has a payable fee recipient, or the percentage is below 100 and it
   has a payable recipient. In the other case, give no target.
4. The notes are:
   - A song, with a target: `BoostUnknownEpisodeSong`.
   - A local split with no payable recipient, with a target: the new `BoostUnpaidOwnRecipients`.
   - The two cases with no target: the new `BoostNothingToPay`. This also applies when no show recipient is payable.
5. Auto-boost does not change: an unknown song gets none.
6. Add `unpaid_sats: i64` to `ManualBoostPreview`. It is the amount that no recipient gets because the app cannot pay
   the block. Calculate it from 100 minus the total of the share percents, rounded to the nearest full sat. The sats that
   the rounding of each part leaves are not in it. It is 0 when there is no episode part, and when the total is 100
   within 1e-6. The amount minus the total of the shares
   is a different value, and the documentation must say so.
   Also add `amount_sats: i64`, the full amount that the listener typed, and `sent_sats: i64`, which is
   `amount_sats - unpaid_sats` (R-AMOUNT-12 item 9). The sent amount has no routing fee, and the millisats that the
   rounding removes stay in it. The sum of `sent_sats` and `unpaid_sats` is thus always `amount_sats`. The Send button
   and the footer name the sent amount:
   - `sheet::send_button(preview: &ManualBoostPreview, language: Language)` and
     `sheet::payments_footer(target: &ManualBoostTarget, preview: &ManualBoostPreview, language: Language)` replace the
     parameter `amount_sats`. They give `sent_sats`. Change the two binding functions in
     the same way. The words and the keys `boost-send-button` and `boost-payments-footer` do not change.
   - The documentation says that an app shows no Send button when there is no target.
7. Add `sheet::unpaid_part(preview: &ManualBoostPreview, language: Language) -> Option<String>`: `None` for 0, and else
   the message `boost-unpaid-part`.
8. Messages. The website session confirmed the words (musicindex `0f21397`). `fr-CA.ftl` gets no text of its own for the
   four messages. Remove its line for `boost-unknown-episode-song`, and correct the expected text of the `fr-CA` case.
   - `boost-unknown-episode-song`: "The app cannot pay this song. The boost pays only the part of the show." /
     "L’application ne peut pas payer ce morceau. Le boost paie seulement la part de l’émission."
   - `boost-unpaid-own-recipients`: "The app cannot pay the recipients of this chapter. The boost pays only the fees of
     the show." / "L’application ne peut pas payer les destinataires de ce chapitre. Le boost paie seulement les frais de
     l’émission."
   - `boost-nothing-to-pay`: "The app cannot pay any recipient at this time of the episode." / "L’application ne peut
     payer aucun destinataire à ce moment de l’épisode."
   - `boost-unpaid-part`: "Not paid: 1 sat", "Not paid: 855 sats" / "Non payé : 1 sat", "Non payé : 855 sats". Use the
     number and plural form of the other sats messages. The space before the French colon is U+00A0.
9. Update each case of `api/cases/boost/episode-songs-cases.json` that has the old note, and the cases of Task 010 with no note. Make no change to a case for
   another reason. Add a case for an unknown song with 90 percent, the show host 95 and a fee of 5, for 1,000 sats:
   fee 50 sats, host 95 sats, and 855 sats not paid. The three runners (Rust, Swift and Kotlin) must check
   `unpaid_sats`, `amount_sats` and `sent_sats` in this case.
   Add a case where the rounding of the parts removes millisats, with an unpaid song: `sent_sats` plus `unpaid_sats` is
   the typed amount. Add a case for an absent fee recipient (R-AMOUNT-12 item 8): the show has the host and two fee
   recipients, and the address of one fee recipient is not valid. The other recipients divide its part by their shares.
10. Add a case to `value/cases/amounts.json`, named "R-AMOUNT-12 item 2: a song with no valid recipient stays unpaid, and
    the show gets the same parts.", with the example of R-AMOUNT-12 item 4: a song of 90 percent with two entries of
    share 0, host 95 and fee 5. The parts are 95,000 and 50,000 msat, and the song entries get 0.
11. Update the API documentation and each README that gives the old behavior.

## Acceptance criteria

Mechanical: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-value -p musicindex-language -p musicindex-api -p musicindex-ffi` pass. The main session runs
the Swift and Kotlin runners.

Visual: none here. The two phone apps show the line for the amount that is not paid.

## Rules for the delegate

Write prose in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Do not change other repositories. Do not put
temporary files of more than 100 MB in `/tmp`.
