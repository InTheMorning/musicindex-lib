# Page Button Task 002: The Button That Is Not Available And The Button That Removes Downloads

The button of a release page gets two more results. The owner is
`/home/citizen/build/musicindex/docs/adr/0179-the-state-icon-has-a-library-sign-and-a-check-mark-means-played.md`,
R-LIBRARY-7 items 10 and 11 with their checks. It replaces ADR 0126 and keeps the rule IDs, so name ADR 0179 in the
code that you change. Read also ADR 0166 R-PAGEHEADER-1 item 3 and R-PAGEHEADER-3 item 9, and ADR 0153 R-GROUPDL-1
to R-GROUPDL-3, in the same folder. The two reasons are in `/home/citizen/build/musicindex/docs/glossary.md`.

## Work

1. `api/src/library/add.rs`: change `can_add_release` to a function that gives the first condition of item 10 that
   applies, in the sequence of the table. Its result is a crate-private enum. `can_add_release` of `FeedPageView` stays
   and is `true` when no condition applies. The result for each existing page does not change.
   - "The page still reads the release" is the state `Loading`, a release that is not there yet, or a pending row.
   - "The read of the page failed" is a state that is not `Idle` and not a read in progress.
   - "The page hides explicit tracks" is `hidden_count` of more than zero while no shown row has audio. This condition
     comes before the condition of the track count.
   - A page that shows one track of a release (`track_guid`) does not have each track of the release.
2. `FeedPageView` gets `add_release_reason: Option<String>`. It has the text of the last two conditions of the table.
   It is `None` for each other condition and when the app can add the release.
3. `api/src/page_header.rs`: `PageButtonState::Release` gets the fields `library: PageLibrary`,
   `add_reason: Option<String>` and `track_count: u32`. `PageButtonAction` gets `NotAvailable` and `RemoveDownloads`.
   `PageButton` gets `reason: Option<String>`.
   - State `NotInLibrary` and `can_add`: `AddToLibrary`, as now.
   - State `NotInLibrary` and not `can_add`: `NotAvailable`, with no hint and with the reason of the page.
   - State `InLibrary`, and each other state with `in_library`: `RemoveFromLibrary`, as now.
   - Each of the five download states with no `in_library`: `RemoveDownloads`. The hint is the word of the remove entry of
     `page_actions`. Give the word from one function that the two callers use.
   - `reason` is `None` for each action that is not `NotAvailable`.
4. The menu of `page_actions` already obeys the rules. Add cases, and change the code only when a case fails.
5. Texts in `en.ftl` and `fr.ftl`, with messages in `language/src/lib.rs`: the two reasons of the glossary.
6. `ffi/`: bind the changes. Run the shared cases in the Rust, Swift and Kotlin runners. Do not write a rule in the
   binding.
7. `api/README.md`: change the sentence about `page_button`. Do not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Add condition | extend | api/src/library/add.rs | It gives the condition and not only a yes or a no. |
| Page button | extend | api/src/page_header.rs | It gets two actions and the reason. |
| Feed page view | extend | api/src/feed_page.rs | It gives the reason to the app. |
| Undo pill | reuse | api/src/pill.rs | `RemovedItem::AllDownloads` and `RemovedItem::Download` give the pill. |
| Removal of downloads | reuse | api/src/download/model.rs | `MarkForDeletion`, `Keep` and `Commit` stop, restore and delete. |
| Texts | extend | language/src/lib.rs | The two reasons get messages. |

## Acceptance criteria (mechanical)

1. A case for each of the five conditions of item 10 gives `NotAvailable`. The reason agrees with the table, in English
   and French. Two conditions at the same time give the reason of the first one.
2. A page with hidden explicit tracks and one track that can play gives `AddToLibrary`.
3. Each of the five download states with no `in_library` gives `RemoveDownloads`. The hint is "Remove Download" for one
   track and "Remove All Downloads" for more than one track. With `in_library`, each state gives `RemoveFromLibrary`.
4. A download model case: a release that is not in the Library has one saved track with a file, one running job and one
   failed job. `mark_for_deletion` of its tracks gives the release state `not_in_library`. The saved track has the state
   `in_library`. `keep` brings back the file, the job and the failed state. `commit` deletes the files and clears the
   failed job.
5. For a release that is not in the Library, the menu has no **Remove from Library**. It has **Add to Library** only with
   `can_add`. When each download failed, it has no remove entry.
6. The pill for `AllDownloads` shows "Undo remove all", and the pill for one download shows the usual text. Reuse the
   existing pill cases when they already prove this.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` in
`language/`, `api/` and `ffi/`. The main session runs the Swift and Kotlin runners. Obey the skill
`/home/citizen/.agents/skills/rust-dev/SKILL.md`. Write comments and documents in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.
If two rules disagree, stop and report.
