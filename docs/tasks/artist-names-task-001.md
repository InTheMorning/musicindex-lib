# Artist Names Task 001: One Key Form For The Prefix Match

`ArtistNamesList` compares a name of the node with the typed prefix. The two sides had different key forms. Stophammer
gives `order_key` in `sort_name`, and the list made `sort_key` of the prefix. Thus the prefix "É" did not find "École",
and "5" did not find "50 Cent". The owners are musicindex ADR 0112 R-QUERY-19 item 2 and R-QUERY-20, and Stophammer
ADR 0090 §2. The orchestrator session sent the task on 2026-12-24.

## Work

1. `api/src/artist_names.rs`: compare `fold_marks` of the name with `fold_marks` of the prefix. Do this for the artist
   names, the release titles and the hosts. Do not use `sort_name` for the match.
2. The request, the row ID and the sequence of the rows do not change.

`order_key` cannot do the match. It adds zeros before a number, so the key of "5" does not start the key of "50 Cent".

## Session Choices

- An accent has no effect on the match. Thus "ÉC" also finds "Eclectic", and "ec" finds "École". The node starts its
  page with the same rule.
- The list reads one page for each prefix, as before. The node sorts numbers by value, so "50 Cent" comes after "6" and
  "49". A number prefix can thus miss a name that is on a subsequent page.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text fold | reuse | search/src/name_order.rs | `fold_marks` is the fold for a text match in an app. |
| Names list | extend | api/src/artist_names.rs | It gets one key form on the two sides. |

## Acceptance criteria (mechanical)

`api/cases/artist-names-cases.json` has the cases. Rust, Swift and Kotlin run them.

1. The prefix "É" finds "École" when `sort_name` is `ecole`.
2. The prefix "5" finds "50 Cent" and does not find "6 Lack", with the `sort_name` values of Stophammer.
3. The prefix "e" finds the release title "École".
