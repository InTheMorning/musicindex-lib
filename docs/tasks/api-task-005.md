# Task 005: The Publisher Links Of A Recent Feed Row

Owner: musicindex ADR 0125 R-API-2. Rainbrook ADR 0044 item 36 uses the fields.
The orchestrator session sent this task on 2026-12-08.

## Goal

`RecentFeedRow` and its UniFFI record give `confirmed_publisher` and `unconfirmed_publisher` as optional links.

- Each link is a `PublisherLink` with `feed_guid`, `title`, `role` and `role_agreement`, as Rainbrook
  `PlaylistPublisherLink` at a20ed59.
- The links come from the generated types `ConfirmedPublisher` and `UnconfirmedPublisher` in
  `api/src/generated.rs`. The node gives no role and no role agreement for an unconfirmed link, so these fields are
  `None`.
- The app keeps the grouping of a playlist on a curator row.

## Operator Choices

- Operator choice (one type): one `PublisherLink` holds the two links, because Rainbrook uses one type for them.
- Operator choice (live tab): the Live tab rows of New from your artists are `RecentFeedRow` values, so the live tab
  cases and runners also compare the two links.

## Files

- Change: `api/src/recent_feeds.rs`, `api/src/lib.rs`, `api/cases/recent-feeds-cases.json`,
  `api/cases/live-tab-cases.json`, `api/tests/recent_feeds_cases.rs`, `api/tests/live_tab_cases.rs`,
  `ffi/src/api.rs`, `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Generated response types | reuse | api/src/generated.rs | `ConfirmedPublisher` and `UnconfirmedPublisher` give the links. |
| Recent feeds list | extend | api/src/recent_feeds.rs | Adds `PublisherLink` and the two row fields. |
| API binding | extend | ffi/src/api.rs | Adds the record `PublisherLink` and the two row fields. |
| Recent feeds cases | extend | api/cases/recent-feeds-cases.json | Adds the case "Publisher links". |
| Swift runner | extend | ffi/tests/swift/api/main.swift | Compares the two links. |
| Kotlin runner | extend | ffi/tests/kotlin/api/ApiCases.kt | Compares the two links. |

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-api`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`:

1. The case "Publisher links" has a confirmed link, a confirmed link with only a GUID, an unconfirmed link and a row
   with no link.
2. The crate, the Swift binding and the Kotlin binding give each recent feeds case and each live tab case.

Visual: none.
