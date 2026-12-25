# Search Task 008: The Kind And The Date Of A Row, And The Two Release Sections

This task gives the rows of the phone apps the values that `window_groups` needs. It also makes the sections "Albums and
EPs" and "Singles" of an artist page.
The owner is musicindex ADR 0169, R-SINGLES-1 item 5, R-SINGLES-3 items 1 to 3 and R-SINGLES-5
(`/home/citizen/build/musicindex/docs/adr/0169-one-rule-groups-the-singles-of-an-artist.md`).
Search task 007 is committed. Do not change `docs/tasks/episode-songs-task-002.md`.

## Work

1. The type word and the kind come from one decision. Put the medium check and `ReleaseKind::resolve_with_count` in one
   public function in `publisher/src/row_text.rs`. `release_type_word` calls it. Do not change a type word.
2. `api/src/recent_feeds.rs`: `RecentFeedRow` gets two fields.
   - `newest_item_at: Option<i64>`: the value of the node with no change, in Unix seconds. It is not `release_date`.
   - `kind: Option<ReleaseKind>`: the kind from the function of item 1. It is `None` for a playlist, a publisher, each
     row of the group podcast, each other medium with no music words, and a release with no stated kind and no count.
3. `api/src/feed_page.rs`: `PageWork` gets `kind: Option<ReleaseKind>`, from the same function with
   `remote_feed_medium` and `remote_episode_count` of the link. The node gives no stated kind on a link.
4. A new file `api/src/release_sections.rs` with the types and one function that the two views call.
   - `ReleaseSectionKind`: `AlbumsAndEps` or `Singles`.
   - `ReleaseSection`: `kind`, `title: String`, `count: Option<u32>` and `rows: Vec<u32>`. A row is an index in the row
     list of the view.
   - The input of the function gives the kind and `newest_item_at` of each row, and tells if the list is complete.
   - "Albums and EPs" comes first, then "Singles". A row with no kind is in "Albums and EPs".
   - Each section has the newest row first. A row with no date is last. Equal dates keep the sequence of the list.
   - An empty section is not in the result. `count` is `None` when the list is not complete.
5. `PageWorks` gets `sections: Vec<ReleaseSection>`, with indexes in `listed`. It is empty on a curator page.
   The sequence of `listed` and `claims` does not change, because Play and Shuffle use it. Each count is a count of
   the rows that show. An artist page and a Backstage page are both `FeedPageKind::ArtistPublisher`.
6. `RecentFeedsView` gets `sections: Vec<ReleaseSection>`, with indexes in `rows`. It has sections only for a query with
   an artist key in the group music, because that list is the page of an artist name. The list is complete when the
   node gave its last page (`PagedRequest::ended`).
7. `language/texts/en.ftl`: `release-section-albums` = "Albums and EPs" and `release-section-singles` = "Singles".
   `language/texts/fr.ftl`: "Albums et EP" and "Singles" (the glossary of musicindex gives these words).
8. `ffi/src/api.rs` and the binding of the feed page get the same fields and types. Use the kind enum that
   `ffi/src/search.rs` exports. Give each new record field a default, as `type_word` has it. The binding has no rule.
9. Cases: `api/cases/recent-feeds-cases.json`, `api/cases/feed-page-cases.json` and their runners in Rust, Swift
   (`ffi/tests/swift/api/main.swift`) and Kotlin (`ffi/tests/kotlin/api/`) read the new fields. An old case that does
   not name a new field needs no change, if its runner compares only the named fields. Else add the field.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Recent feeds list | extend | api/src/recent_feeds.rs | Its row gets two fields and its view gets the sections. |
| Feed page | extend | api/src/feed_page.rs | Its works get the kind and the sections. |
| Type word | extend | publisher/src/row_text.rs | It has the medium check and the kind. |
| Release kind | reuse | search/src/kind.rs | `resolve_with_count` gives the kind. |
| Release sections | new | api/src/release_sections.rs | Searched api/src, publisher/src and search/src. No code splits releases by kind. |

## Acceptance criteria (mechanical)

1. A row with a `newest_item_at` that is not its `release_date` gives the two values. A row with no value gives `None`.
2. One track gives Single. Two tracks give Album. A stated "ep" gives EP on a recent feed row.
3. A playlist, a publisher, a podcast row and a row with no count and no stated kind give no kind.
4. Each current type word case passes with no change of its word.
5. The view of an artist page with an old album, a new album, a single and a release with no count gives the two
   sections in their sequence, with the newest release first, a release with no date last, and the counts.
6. A page with only singles gives one section. A hidden explicit single is in no section and in no count.
7. The page of an artist name gives no count before its last page, and gives the counts after it.
8. `listed` has the same sequence as before this task.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Use the skill `/home/citizen/.agents/skills/rust-dev/SKILL.md` for Rust.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.
