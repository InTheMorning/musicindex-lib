# API Task 083: The Corrections Of The Audit Of 2026-12-22

Owner: the rule that each decision names. The orchestrator session asked for the audit on 2026-12-22.

Status: the code and the tests are complete.

## Decisions

1. `library_track` keeps an empty artist when the track has no artist. It does not give the release artist (musicindex
   ADR 0122 R-CLIENT-3 item 1). An app shows the stored artist with `track_credit_line` or `private_track_row`.
2. The Library match uses the text rules of the node search. They cover apostrophes, `&`, initials, `ft` and other
   punctuation (musicindex ADR 0117 R-CORE-1). `order_key` does not change, because Stophammer ADR 0090 owns it.
3. A text with no word that can run, for example `!!!`, sends no request (musicindex ADR 0118 R-QUERY-8). The crate
   and the JavaScript module have the same rule.
4. A blank GUID in a live value payload reads as no GUID. The boost record then has no field for it (musicindex
   ADR 0146 R-BOOSTSONG-3).
5. A download of `musicindex-fetch` has the 15-second limit of musicindex ADR 0150 R-SOURCEORDER-2. The limit applies
   to the wait for the answer and to each read of the body.
6. `track_mp3_url` and `ResolvedItem::mp3_url` are deleted. `track_candidates` replaces them (ADR 0150
   R-SOURCEORDER-3).
7. A search text with the same plan as the open text joins the open requests (musicindex ADR 0125 R-API-1 item 2).
8. A page with no playable track shows `RemoveDownloads` when one track has a file or a running download (musicindex
   ADR 0153 R-GROUPDL-2 item 2).
9. The saved filter applies to the shows and the episodes of the Library (musicindex ADR 0128 R-QUERY-27).
10. An edit cannot write an ID3 frame with an old name (musicindex ADR 0101 R-TAG-2 items 1 and 5).
11. The fit test also covers a baseline entry with no check and no element (musicindex ADR 0148 R-UICHECK-4 item 7).
12. Orchestrator request: the station editor gives "Enter a stream URL." for an empty stream. `station_error_text`
    takes no app name now, because no text uses it.
13. Orchestrator request: a private feed read with a bad HTTP status gives the error `Status` with its own text. The
    error `Network` is only for a read with no answer (Rainbrook ADR 0045).

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Diacritic fold | reuse | `search/src/name_order.rs` | `fold_marks` is the first step of the match. |
| Library match | extend | `search/src/library_match.rs` | It gives the rows of the Library search. |
| Saved filter | reuse | `search/src/saved_filter.rs` | `keeps_library_row` takes one row. |
| Media candidates | reuse | `feed/src/sources.rs` | It has the limit `NO_AUDIO_SECONDS`. |
| Old frame test | reuse | `tags/src/frames.rs` | `is_old_frame` has the list of old names. |

## Acceptance Criteria

Mechanical: the workspace tests, the Swift and Kotlin runners, the module test and the fit test pass. There is no
visual criterion.
