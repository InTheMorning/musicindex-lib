# Release Artist Link Task 001: The Artist Name Of A Release Page Opens The Page Of The Name

In the header of a public release page, a tap on an artist name with no artist feed starts a search. It must open the
page of the name when the release is at the name level.

The owner is musicindex ADR 0143 R-LINKSTATE-2 item 5, with its mechanical check 3. The record is in
`/home/citizen/build/musicindex/docs/adr/`. Read this item first. Do not change that repository.

## The rule

`credit_target` in `api/src/feed_page.rs` gives the target of the name:

1. A fallback text gives no target. This does not change.
2. A release with `publisher_feed_guid` gives `RowTarget::ArtistPublisher`. This does not change.
3. Else, `release_artist` of the crate `musicindex-publisher` reads `feed.release_artist`, `feed.release_artist_source`
   and the rows of `release_publishers(feed.publisher.as_deref())`. If the result is `ReleaseArtist::Name { key, .. }`,
   the target is `RowTarget::ArtistName` with this key and the name of the header.
4. Each other result gives `RowTarget::Search`, as now. An example is a release with links to two artist feeds.
5. A page of the group `MediumGroup::Podcast` keeps `RowTarget::Search`, because the page of a name lists only music
   releases. This choice of this session is open for the operator.

The link state of the name does not change (`credit_state`). Do not make a second function for the key.

Do not use `row_artist` of `singles_group.rs`. It reads `named_feeds`, and only a list answer has this field. The answer
of a feed page has the `publisher` rows. With `row_artist`, a release with links to two artist feeds gives the page of
the name, and this is incorrect. `api/src/play_feed.rs` reads the `publisher` rows in the correct procedure.

## Work

1. Change `credit_target` and its comment. The rule needs the group of the page.
2. Correct the comments at `PageSubtitle::link` and at `RowTarget::Search`, and the same comments in `ffi/src/api.rs`.
3. Correct the expected targets of the existing cases that agree with rule 3.
4. Add the runner code for the target of a name to the Rust, Swift and Kotlin runners, if it is not there.

## Cases

Add these cases to `api/cases/feed-page-cases.json`:

1. A release with an artist text and no publisher rows gives the page of the name. The name has capital letters and an
   accent. A Rust test also compares the key with the key of `LibraryArtistRoute::Name` for the same release.
2. A release with `publisher_feed_guid` gives the page of that feed.
3. A release with links to two artist feeds and no `publisher_feed_guid` gives a search.
4. A release with a link that only one side confirms gives a search.
5. A release with only a link to a label with the agreement `both` gives the page of the name.
6. A fallback text gives no link.
7. A show in the group `podcast` with no feed for its credit gives a search, if its header has a name.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Artist of a release | reuse | publisher/src/release_artist.rs | `release_artist` gives the name level and its key. |
| Publisher rows of a feed | reuse | api/src/feed_page.rs | `release_publishers` gives the rows. |
| Header link | extend | api/src/feed_page.rs | `credit_target` gives the target. |
| Page targets | reuse | api/src/search_list.rs | `RowTarget::ArtistName` is the target of a name. |

## Acceptance criteria (mechanical)

1. Each case passes in the Rust, Swift and Kotlin runners.
2. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass in `api` and `ffi`.
3. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass.

## Constraints

Do not commit. Change only `api/` and `ffi/`.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
Put temporary files of more than 100 MB in `target/`.
