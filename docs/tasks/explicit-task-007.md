# Explicit Task 007: An Open Page Uses The Current Saved Items

An open feed page keeps the saved items of the time when it opened. After Add to Library, the page thus continues to
hide its explicit tracks until the person closes it. This task gives the current saved items to the open page.

The owner is musicindex ADR 0164 R-EXPLICIT-3 items 4 and 5
(`/home/citizen/build/musicindex/docs/adr/0164-the-phone-apps-hide-explicit-items-by-default.md`).
This task replaces the choice of Explicit Task 002 that an open page keeps its earlier saved items.

## Operator choices

These choices of this session are open for the operator.

- A removal from the Library has the same rule as an addition. The open page hides the explicit items again, and the
  page of an explicit feed becomes a withheld page. Undo shows them again.
- A page that becomes withheld, or that is no longer withheld, opens again from its first request.

## Work

All code is in `api/src/feed_page.rs`, in the arm `FeedPageEvent::ExplicitItems` and in `OpenPage`.

1. A change of `show` stays as it is: the page opens again from its first request.
2. An event with the same `show` and the same saved items changes nothing and gives no effect.
3. With the same `show` and different saved items, the model gives the new set to the open page. Compare the state of
   the page before and after the change:
   - If `is_withheld()` changes, use `reopen`.
   - If the page has a `track_guid` and its selected entry changes between hidden and shown, use `reopen`. The model
     dropped the information of a hidden track, so the page must read it again. Use the same flag rule as `rows()`, with
     the flag of the entry and the flag of the track answer. Put that rule in one function that `rows()` also uses.
   - In each other case, the page keeps its answers and does not read the feed again.
4. In the last case, if `feed_done()` is true, the page must read the tracks that it did not request because they were
   hidden. `tracks.len()` is the index of the next key in `keys`. Thus do not change the order of the keys that exist:
   add only the missing keys at the end. Put the calculation of the keys in one function, and use it also in
   `response`. If `track_page` is idle and new keys exist, start it, with `requests.wake` as in `open_page`. If a
   request is open, paused or failed, let it continue. The new keys follow it.
5. A removal deletes no key and no answer. `rows()` hides the rows.
6. If the feed answer is not complete, the model sets only the saved items, except when `is_withheld()` changes.
7. Correct the comment of `FeedPageEvent::ExplicitItems`. The change has no new type and no new binding.

## Cases

Add these cases to `api/cases/feed-page-cases.json`. The Rust, Swift and Kotlin runners read this file. Change a runner
only if a case needs a field that it cannot examine.

1. A release page with one explicit track (not saved) reads its other track. Then the release becomes saved. The only
   effect is the request of the explicit track. The row shows at its feed position with the play block reason and no
   queue index. The note is absent.
2. The same change while the request of the other track is open gives no effect. The answer then starts the request of
   the explicit track.
3. The same change after the request of the other track failed gives no effect. A retry reads the two tracks.
4. A second event with the same saved items gives no effect.
5. A removal hides the row again with no effect. A second addition shows it again with no request.
6. A withheld page becomes saved: the page starts its first request again and shows in full. A removal makes it withheld
   after a new first answer.
7. The page of one explicit track of a feed that is not explicit becomes saved. The page reads the feed again, and the
   information of the track shows.
8. A playlist page with a hidden item: the track of the item becomes saved, and its row shows after one track request.
9. A change of the saved items that has no relation to the open page gives no effect.

Correct the existing cases that state the earlier rule, and give them a correct name. An example is
`explicit-feed-is-withheld-until-reopened-with-a-saved-feed`. Do not remove a check that is not about the earlier rule.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed page model | extend | api/src/feed_page.rs | The open page gets the current saved items. |
| Request state | reuse | api/src/request.rs | It starts and continues the track requests. |
| Shared cases | extend | api/cases/feed-page-cases.json | They are the contract of the bindings. |

## Acceptance criteria (mechanical)

1. Each case above passes in the Rust runner.
2. The gate of `api` and `ffi` passes: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and
   `cargo test` in each folder.

## Constraints

Do not commit. Do not change other folders than `api/` and `ffi/tests/`. The main session changes the documents.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
Put temporary files of more than 100 MB in `target/`.
