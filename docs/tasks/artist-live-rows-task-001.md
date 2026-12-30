# Artist Live Rows Task 001: The Library Gives The Live Rows Of A Follow

The page of a followed artist has a **Live** section. The iPhone app selects its rows in Swift. This task moves that
rule into the crate with no change of behavior, so the two phone apps use one function.

The owners are Rainbrook ADR 0057 §The pages item 1, Rainbrook ADR 0058 item 34 and musicindex ADR 0117.
The Swift source is `FollowsModel.liveRows(for:)` in `/home/citizen/build/xcode/rainbrook/Rainbrook/FollowsModel.swift`.
Read it first. Do not change that repository.

## The rule

1. If the Library does not have the follow, the result is empty. `is_followed` gives the answer.
2. Take the feed GUIDs of the first item of `followed_feeds_by_follow` with the same kind and the same key. If no item
   exists, the result is empty.
3. Take the rows of `live_now`, then the rows of `starting_soon`, of the Live tab view. Keep each row with a feed GUID
   from step 2. Keep the sequence and the duplicates. Do not use `recently_live`, `music` or `podcasts`.
4. Compare a kind with `==`. Compare a key and a feed GUID with `same_key`, because Swift compares strings by canonical
   equivalence.

## Operator choice

This choice of this session is open for the operator. The function is a method of the Library model, as `is_followed`,
`random_album` and `queue_more` are. It does not take a `LibraryView`, because a call would then copy the full Library
through the binding. The model gives the same follows and the same followed feeds as its view.

## Work

1. `api/src/library/`: add this method to `LibraryModel`. Do not build a `LibraryView` in it.

   ```rust
   pub fn live_rows(
       &self,
       kind: FollowKind,
       key: &str,
       live_now: Vec<LiveTabRow>,
       starting_soon: Vec<LiveTabRow>,
   ) -> Vec<LiveTabRow>
   ```

2. `ffi/src/library.rs`: add this method to the `LibraryModel` object. It only changes types.

   ```rust
   pub fn live_rows(&self, follow: Follow, live_tab: crate::api::LiveTabView) -> Vec<crate::api::LiveTabRow>
   ```

3. `ffi/src/player.rs` changes a `LiveTabRow` of the binding into a row of the crate in `source_name`. Move that code
   into one `From` implementation next to the other implementation in `ffi/src/api.rs`, and use it in the two locations.
4. The documentation comment of each method states these facts:
   - The function gives the rows of the **Live** section of an artist page. The app calls it only for an artist follow.
   - The app calls it again after each change of the Library and after each new view of the Live tab.
5. Add the case file `api/cases/library/live-row-cases.json`, or a file next to the other Library cases if that agrees
   better with the runners. Add its runner in Rust, Swift and Kotlin. Use the existing code of each runner to load the
   follows and to send the events. A case gives the three row lists with the ID, the feed GUID and the section of each
   row, and the expected row IDs. At least one case also compares all the fields of a row after the binding.

## Cases

1. An artist publisher follow with two feeds gives its live rows, then its rows that start soon, in the sequence of the
   Live tab. Rows of other feeds do not show.
2. An artist name follow gives its rows.
3. A row in only `recently_live`, `music` or `podcasts` does not show.
4. A follow that is not in the Library gives no row, also when a different follow has the feed.
5. The same key with a different kind gives no row.
6. A follow with no completed read of its feeds gives no row.
7. Two follows with different feeds each give only their own rows.
8. After `Unfollow`, the follow gives no row.
9. A key and a feed GUID in a different Unicode normalization form (NFC and NFD) agree.
10. Two rows of one feed show, one from each list.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Row of a live item | reuse | api/src/live_tab.rs | `LiveTabRow` is the result. |
| Feeds of a follow | reuse | api/src/library/followed.rs | `feeds_by_follow` has the read of each follow. |
| Library model | extend | api/src/library/mod.rs | It gets the method. |
| Library binding | extend | ffi/src/library.rs | It gets the method. |
| Row conversion | extend | ffi/src/api.rs | The conversion moves out of `ffi/src/player.rs`. |

## Acceptance criteria (mechanical)

1. Each case passes in the Rust, Swift and Kotlin runners.
2. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass in `api` and `ffi`.
3. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass.

## Constraints

Do not commit. Change only `api/` and `ffi/`. Add no second row type.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
Put temporary files of more than 100 MB in `target/`.
