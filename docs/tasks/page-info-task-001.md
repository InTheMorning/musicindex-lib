# Page Info Task 001: The Information Sheet Of The Phone Apps

Owners: musicindex ADR 0167 R-INFOSHEET-1 to R-INFOSHEET-7 and ADR 0166 R-PAGEHEADER-1 items 3 and 4, in musicindex
`de80522`. ADR 0072, ADR 0082, ADR 0019, ADR 0100, ADR 0143 and ADR 0144 give the rules that ADR 0167 uses. Read them in
`/home/citizen/build/musicindex/docs/adr/`. When this packet and an ADR disagree, the ADR applies.

## Goal

The crate gives the Information button, the state of the information sheet and its requests. The app draws the state.
The sheet has the sections Links, Payments and Credits.

## Facts

- `source_links`, `source_ids`, `source_contributors` and `value_blocks` are `include` values of a feed read and of a track
  read. The track read also has `value_time_splits` and `local_value_time_splits`.
- For a track with no value of its own, the node gives the blocks of the feed (Stophammer ADR 0098 section 4). The answer
  has no mark that tells this.
- For a track with no people, the node gives the people of the feed. The crate does not apply that rule again.
- `OpenPage::send` in `api/src/feed_page.rs` makes the page reads. A page with a `track_guid` also reads that track.
- `site_feed_url` in `api/src/url.rs` has no group part. The site opens a podcast with `&group=podcast` after the GUID.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page reads | extend | api/src/feed_page.rs | The page read gets the data of the sheet. |
| Page button and menu | extend | api/src/page_header.rs | `page_actions` gives the menu. |
| Menu of a track row | extend | api/src/download/track_actions.rs | It gives each item and its label. |
| Request, retry and 429 pause | reuse | api/src/request.rs | Each page model uses it. |
| Page addresses | extend | api/src/url.rs | The group part of the site address is missing. |
| Support link | reuse | relay-client/src/track_display.rs | `support_link` checks the URL and gives the shown text. |
| Bar, names line and groups | extend | api/src/boost/routes.rs | The rules of ADR 0082 are here, with sats. |
| Percentages and short address | reuse | value/src/lib.rs | It has the shares method. |
| Link state and marker | reuse | publisher/src/link_state.rs | It has the words of ADR 0143. |
| Information sheet | new | api/src/information.rs | Searched `api/src/feed_page.rs`, `api/src/play_feed.rs` and `api/src/info_menu.rs`. None gives credits or value blocks. |

## Work

1. New module `api/src/information.rs`. A pure function makes `Option<InformationSheet>` from the feed answer or the track
   answer. `None` means that no section has data.
   - `InformationSheet` has `title` ("Information"), `subject_title`, `links: Option<InformationLinks>`,
     `payments: Option<InformationPayments>` and `credits: Option<InformationCredits>`. Each section has its title.
2. Links (R-INFOSHEET-4): `rows` with label, URL and copy text, then `support_title` and `support_links`.
   - A feed subject gives its websites, the npub of the feed and the RSS address, in this sequence. A track subject gives
     only its own websites and support links.
   - Apply item 3 to all rows and support links together. An RSS address alone gives `None`.
   - The support links follow ADR 0100 R-FUND-1. Share the code with `funding_links` of the page header.
     The sheet has no maximum of three links.
3. Payments (R-INFOSHEET-5): `note`, `from_release`, `blocks` and `time_splits`.
   - A block has the label of ADR 0072 item 2, a `PaymentRoutes` and the text for a block with no recipient.
   - `PaymentRoutes` has the bar, the accessibility name, the names line and the two groups of ADR 0082, with no sats.
     `BoostRoutes` and `PaymentRoutes` use one shared function. Do not copy code. The output of `BoostRoutes` does not
     change.
   - A row has the name, the full and short address, the type text, the shares text and the percentage text. It also has
     the fraction, the fee flag, the custom key and the custom value.
   - Show each recipient, also one with a route type that the app cannot pay. Each block has its own percentages.
   - `note` has the text of item 4 for a publisher feed. `from_release` has the text of item 3 for a track.
   - A time split has the start time, the range text and the block label of ADR 0072 item 3. A remote split has the title,
     the artist, the image, the percentage and the `RowTarget` of the named release. With no stated percentage, it has
     100 percent. A local split has a `PaymentRoutes`.
   - A remote split or a local split with a recipient makes the section show.
   - With no recipient in each block and no such split, `payments` is `None` (R-INFOSHEET-5 item 6).
4. Credits (R-INFOSHEET-6): one row for each row of `source_contributors`, in the sequence of the answer.
   - A row has the name, the role text of the feed, the image URL and the npub URL (njump). It also has the link state
     with its marker, label and help text. An unknown state and a missing state give `Name`.
   - A `Name` has the target `RowTarget::Search`. A credit that resolves to a publisher feed has the target
     `RowTarget::ArtistPublisher`. A credit that resolves to a person feed has no target, because the apps have no page.
   - Role text: use `LinkState::row_text` for a claim and for a role from the release. A `Name` shows only the role.
5. `api/src/feed_page.rs`:
   - A release page and an artist publisher page ask for `source_ids,source_contributors,value_blocks` also. A playlist
     page and a curator page do not change their requests.
   - A page with a `track_guid` asks its track read for `source_links,source_contributors,value_blocks`,
     `value_time_splits` and `local_value_time_splits` also. The other track reads do not change.
   - `FeedPageHeader` gets `information: Option<InformationSheet>`. The subject is the track on a page with a `track_guid`,
     and the feed on the other pages. It is `None` before the read of the subject ends and after a failed read.
     It is also `None` on a withheld page, a playlist and a curator page. Keep the facts that the sheet needs, and drop the raw lists.
   - The sheet makes no second read.
6. `api/src/page_header.rs`: `page_actions` gets the parameter `has_information`, and `PageActions` gets `information: bool`.
   It is `true` only for a release or an artist with this parameter and with no private feed. `SupportLinks` stays only for a
   public playlist, a curator page and a private feed.
7. New step function `TrackInformation` for the entry of a track row (R-INFOSHEET-2 item 3).
   - `TrackInformationEvent` has `NodeOptions`, `Open { feed_guid, track_guid, group }`, `Response`, `NetworkFailed`,
     `Clock`, `Closed`, `AppPaused` and `AppResumed`. A new `Open` of the same track tries a failed read again.
   - It reads the track. When the answer has a recipient, it also reads the feed with `include=value_blocks` for item 8.
   - The view has the title, the `ListState`, the optional sheet and the text "No information." for a track with no data.
   - A private key gives no request.
8. The line "From the release": the blocks of the track are equal to the blocks of its feed. A page with a `track_guid`
   compares with the feed answer that it holds.
9. `api/src/download/track_actions.rs`: the action `Information`, with its label. `TrackRowInput` gets `has_guids: bool`. The
   item is in the menu directly before `Report`, for a row with the two GUIDs and no private feed. The player icon and the
   slides do not have it.
10. `site_feed_url` gets the group, and the info menu gives it. A podcast listing gets `&group=podcast`.
11. `language/texts/`: use an existing word where one fits. The glossary of musicindex `de80522` has the new words. Then run
    `deno run -A search/scripts/write-module-texts.mjs`.
12. Bind all of it in `ffi/src/api.rs` and `ffi/src/download.rs`. Correct the Swift and Kotlin runners and add the new cases.
13. In the live files, change a citation of ADR 0142 to ADR 0166 with the same rule ID. Do not change old task files.
    Update `api/README.md` and the `api/` paragraph of `AGENTS.md`.

## Session Choices, Open For The Operator

1. The line "From the release" also shows when a track has a copy of the blocks of its release. The node gives no mark
   that separates the two conditions, and the recipients are the same.
2. A remote time split alone makes Payments show. Its recipients are those of the named song.
3. A credit that resolves to a person feed has no tap, because the apps have no person page.
4. The sheet does not use `payment_routes` for a node that gives no `value_blocks`. ADR 0167 names only `value_blocks`.
5. The podcast path gives only the GUIDs of a remote split (Stophammer ADR 0110 section 6 item 6).
   The row shows "Track" or "Release" until the crate reads the song or release from the music path.
   If the node returns 404 for a song, the crate reads its release when the read limit permits it.
   If the release read succeeds, the row gives the release title and the status "Track not indexed".
   See [Page Info Task 002](page-info-task-002.md) and musicindex ADR 0106 R-PODCAST-3 item 6.

## Acceptance criteria (mechanical)

New file `api/cases/information-cases.json`, and more cases in the page, menu and info menu files. Rust, Swift and Kotlin
run them.

1. The checks 1 to 12 of ADR 0167 "How This Decision Is Checked", and the checks 2 and 8 of ADR 0166.
2. The button is absent before the read of the subject ends and after it fails.
3. The request URLs of each page kind and of `TrackInformation`, in the groups music and podcast.
4. `TrackInformation` gives the loading state, the failed state with a new try, the text "No information." and the 429 pause.
5. Two blocks give the labels "Lightning (keysend)" and "USDC (eip3009)", and each block has its own percentages.
6. The bar, names line and groups are equal to those of `BoostRoutes` for the same Lightning shares.
7. Local and remote splits give the range texts "1:00–1:30", "From 1:00" and "0:01–end".
8. The four link states give their markers and targets.
9. The info menu listing of a podcast has `&group=podcast`. A music listing does not change.
10. The existing cases of the boost routes pass with no change of a case.
11. A French case gives the French words.

## Acceptance criteria (visual)

The visual checks of ADR 0166 and ADR 0167 belong to the apps.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and
`deno test -A search/tests/`. The main session runs Swift, Kotlin and Rust 1.93.1. Write comments in Simplified Technical
English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
