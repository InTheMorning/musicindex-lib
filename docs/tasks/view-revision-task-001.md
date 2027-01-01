# View Revision Task 001: The Library Model Tells If Its View Changed

`LibraryModel::view` builds each row of the Library again. The two phone apps call it after each event, and most answers of a read
change no row. With 1024 tracks and 20 follows, one view takes 4.3 ms in the crate and 1.0 ms in the binding on a computer. The app then
reads 1.7 MB. The app must be able to know, at a low cost, that the view did not change.

The owner is musicindex ADR 0117 R-CORE-1: client logic for two apps is in the crate. Read `AGENTS.md`, then `api/src/library/mod.rs`,
`followed.rs`, `remote.rs`, `new_items.rs`, `show_reads.rs` and `lists.rs` in `api/src/library/`.

## Work

1. `LibraryModel` gets `pub fn view_revision(&self) -> u64`. The value starts at 0 and only `update` changes it. The rules are:
   - If `view` gives a different value for a language after an event, the revision is different after that event.
   - If an event changes no value of `view`, the revision stays the same. The exceptions are in item 4.
   - The method does not build a view, and `update` does not build a view for the revision.
2. `view` depends only on the state of the model. A value that depends on the clock changes only with an event that gives the time.
   Examples are `followed_feeds_is_due` and the day of the rows in **New**. Such a change also changes the revision.
3. At the end of `update`, compare the inputs of `view` before and after the event. Use this form:
   - Small inputs: one private struct with `PartialEq` that holds the values that `view` reads. Examples are the sorts, the podcast view,
     the search text, the message IDs, the read states, the read times, the due flag, the start of the day, the filter state,
     the follows, the feeds of the follows and the push feeds. Keep the struct of the last `update` in the model.
   - Large inputs: the contents, the new items, the artist facts, the saved row facts and the public rows. Do not clone them for
     the comparison. Give each of them a counter that changes only when its value changes, at the locations that change it.
     A completed read that gives equal rows changes no counter. The comparison of the old and the new value at that location is correct.
   - `apply` already compares the contents before and after an event. Use that result.
   - Do not derive a change from the effects of the app.
4. An event can change the revision with an equal view only in these conditions: `Load`, and a change of a value that `view` reads but that
   gives the same rows. `Played` occurs each 5 seconds. It must not change the revision while the item keeps its place in **New** and
   its dot.
5. Export `view_revision` in `ffi/src/library.rs`. Say in its documentation how an app uses it: the app keeps the revision and the language
   of its last view, and it makes a new view only when one of the two is different.
6. Add a test in `api/tests/` with the present case files of the Library. For each step of each case, keep the view in English and in
   French before and after `update`:
   - A different view with the same revision is a failure. The message gives the case, the step and this task's rule.
   - Count the steps with an equal view and a different revision. The test gives the names of the events in this group, and it
     permits only the events that item 4 permits.
   Do the same for the case files that drive a `LibraryModel` in `api/tests/new_items_cases.rs`, `phone_lists_cases.rs` and
   `playlists_private_cases.rs`. Put the shared check in `api/tests/common`.
7. Add direct tests for these conditions:
   - A read of 20 followed artists starts, and each answer gives the feeds that the model already has. State the number of
     revisions in the test. Only the first event, a change of the read state and the last answer can change the revision.
   - A `Clock` event with the same day and no due read does not change the revision. A `Clock` event for the next day, or one that makes a
     read due, changes it.
   - `Played` below the limit does not change the revision. `Played` that removes the New dot changes it.
   - A failed and a repeated request, an app pause and an app resume.
8. The Swift and the Kotlin library runners check that the revision stays the same after an equal `Sort` event, and that it is different after
   a new sort.

Do not change `view`, an event, an effect or another model. If a rule of item 1 needs a change of one of these, stop and report.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library model | extend | api/src/library/mod.rs | It owns the view and the events. |
| Followed feeds | extend | api/src/library/followed.rs | It holds the feeds and the read state. |
| Remote rows | extend | api/src/library/remote.rs | It holds the facts and the public rows. |
| New items | extend | api/src/library/new_items.rs | It holds the rows of New and the played time. |
| Library cases | reuse | api/tests/library_cases.rs | Its case files give each event sequence. |
| Test helpers | extend | api/tests/common | More than one test file uses the check. |
| Library binding | extend | ffi/src/library.rs | It exports the model. |

## Acceptance criteria (mechanical)

1. The tests of items 6 and 7 pass in Rust. The checks of item 8 pass in Swift and Kotlin.
2. No present case file changes.
3. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
4. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass. If a tool is not available, say so in the report.
5. `scripts/check-library-size.sh` passes.

There is no visual criterion.

## Rules for the delegate

- Do not commit, push or change other repositories.
- Write comments and documentation in Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Put temporary files in `target/`, and delete them at the end.
- In the report, give the locations that change each counter, the events with an equal view and a different revision, and each open point.
