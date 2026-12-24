# Explicit Task 003: Report This Content

This task adds the item **Report This Content** to the action lists of the crate, and it makes the message.

The owner is musicindex ADR 0164 R-EXPLICIT-6
(`/home/citizen/build/musicindex/docs/adr/0164-the-phone-apps-hide-explicit-items-by-default.md`). Read it first.
Musicindex ADR 0162 owns the texts. Start after the commit of explicit task 002.

## Operator choices

These choices of this session fill points that the record leaves open. The operator can change them.

- A curator page does not have the item, because R-EXPLICIT-6 item 1 does not name a curator. A curator row of "New"
  has it, because that row shows a playlist.
- The page of an artist name has the item. Its message has no feed GUID.
- The message uses the language of the reader, because the listener reads it before the send.

## Work

1. `page_actions` in `api/src/page_header.rs` gets a parameter `private_feed: bool`, before `language`.
   `PageMenuItem::Report` is the last item of the menu of a release, an artist and a public playlist when
   `private_feed` is `false`. A curator page and a personal playlist page do not have it. A withheld page of explicit
   task 002 has **Share** and then the report. The feed page model sends `false`.
2. `track_row_actions` in `api/src/download/track_actions.rs`: `TrackRowAction::Report` is the last item of `menu` in
   each `TrackRowPlace` except `Player`, when `private_feed` is `false`. It is never a slide action. `destructive` is
   `false`. The menu of `Player` has only the items of musicindex ADR 0126 R-LIBRARY-6.
3. `NewRow.menu` in `api/src/library/new_items.rs`: the report is the last item for a release, a playlist and a curator
   row. A track continues to have an empty menu, because the app calls `track_row_actions`.
4. A new module `api/src/report.rs`:
   - `ReportKind`: `Release`, `Podcast`, `Artist`, `Playlist`, `Track`, `Episode` and `LiveItem`.
   - `ReportSubject`: the kind, the title, `feed_guid: Option<String>` and `track_guid: Option<String>`.
   - `report_label(language) -> String`: "Report This Content". The menu of a live item uses it, because the crate has no
     action list for that row.
   - `report_message(subject, app_version, language) -> Option<ReportMessage>`. `ReportMessage` has `subject` and
     `text`, with no URL encoding. The result is `None` when the feed GUID is the key of a private feed or of a typed
     station. Use `is_private_key` of `api/src/url.rs`. Find how `api/src/station.rs` identifies a typed station, and
     describe the result in the report.
5. The subject is `Report: <title>`. The text has these lines, with `\n` between them. A line with no value does not
   show:

   ```text
   Release: <title>
   Feed GUID: <guid>
   Track GUID: <guid>
   App version: <version>

   Reason:

   ```

   The first word is the word of the kind. Use an existing message for a word when it has the same meaning. Replace each
   line break or control character in the title and in the GUIDs with one space, so a title cannot add a line.
6. Add the new messages to `language/texts/en.ftl`, with the name style of the file. The French file gets no text.
7. `ffi`: the parameter, the two enum values, the two functions and the three types. Correct the Swift and Kotlin
   runners. No parameter has a default.

The address `privacy@musicindex.org` is a constant of each app (R-EXPLICIT-6 item 4). Do not add it to the crate.
If a rule of the record does not permit an item, stop and report it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page actions | extend | api/src/page_header.rs | It gets the last item. |
| Track row actions | extend | api/src/download/track_actions.rs | It gets the last item. |
| Private key test | reuse | api/src/url.rs | `is_private_key` finds a private feed. |
| Client texts | extend | language/texts/en.ftl | It gets the messages. |
| Report message | new | api/src/report.rs | Searched `api/src/info_menu.rs`, `api/src/boost/` and `value/`. No code makes a message for email. |

## Acceptance criteria (mechanical)

Each criterion is a case in a case file of `api/cases/`, so Swift and Kotlin also run it.

1. The menu of each kind of R-EXPLICIT-6 item 1 that has an action list ends with the report.
2. A private feed page, a private track row, a personal playlist page and a curator page do not have it.
3. No slide action is the report.
4. The message of each kind has the title, each GUID that the subject has, the version and the empty line.
5. A private key gives no message. A title with a line break gives one line.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.
