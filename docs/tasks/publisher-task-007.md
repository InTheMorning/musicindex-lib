# Publisher Task 007: The Other Roles In The Type Label And The Neutral Dot

Owner: musicindex ADR 0158 R-AGREED-1 item 4 and R-AGREED-2, at musicindex commit `581a334` or later. The
orchestrator session sent the task on 2026-12-21.

Status: done.

Operator choice, 2026-12-21, relayed by the orchestrator session: the crate gives the label and the dot through the
binding, so the apps do not make them.

Main session choice, 2026-12-21: a publisher row with no `two_way_link_count` keeps the word "Feed" with a ring and no
state, also when it has agreed roles. The task did not ask for a change of that rule.

Main session choice, 2026-12-21, after the Astra review: `work_type_word` gives the label from the words of
`rel_set` and does not divide a word again, so `rel="record label, zine"` gives "Record label · Zine".

Operator choice, 2026-12-21, a defect correction relayed by the orchestrator session: each `agreed_roles` value of
the node is one role token, so the node value "record label" gives one role (Stophammer ADR 0126 item 14 and
Stophammer ADR 0049 §6). [Publisher task 008](publisher-task-008.md) has the correction. It replaces the split of the
agreed values in decision 1 and the example `"label studio host"` in decision 2.

## Defect

The crate reads only the known roles of the agreed words. A feed with only other agreed roles, for example
`["studio"]`, gets the word "Feed", a hollow dot and the state `RoleFromRelease`. ADR 0158 R-AGREED-1 item 4 says that
such a feed has those roles and does not get "Feed". R-AGREED-2 gives the label and the dot.

## Decisions

1. `PublisherKind` gets the field `other_roles: Vec<String>`. It holds each agreed word (from `rel_set` of each
   `agreed_roles` value) that is not a known role, in small letters, in alphabetical sequence, with no duplicate.
2. A new function in `publisher/src/roles.rs` gives the label from the known roles and the other roles:
   - The known roles come first, in the sequence of `KnownRole::ALL`, with their screen words. `hosting` stays
     "Publisher".
   - Then each other role, in alphabetical sequence. Its screen word is the word with a capital first letter, for
     example "Studio".
   - One " · " is between two words. Example: the agreed value `"label studio host"` gives "Label · Host · Studio".
   - `RoleLabel.role` stays the first known role, or `None`.
   Keep `role_label(&[KnownRole])` for the callers that have only known roles (for example the album side of
   R-AGREED-2 item 6), or make it call the new function with no other role.
3. `RowDot` gets the value `Neutral`: a publisher feed whose label has no known role but one or more other roles
   (R-AGREED-2 item 3). The binding enum `RowDotColor` in `ffi/src/publisher.rs` gets `Neutral`.
4. `LinkState::of_publisher` gives `Confirmed` when the kind has a known role or an other role. It gives
   `RoleFromRelease` only when the two lists are empty. A Confirmed row has a filled dot (R-AGREED-2 item 4).
5. `publisher_type_word` in `publisher/src/row_text.rs` uses the new label. With no known role and one or more other
   roles, the word is the label and the dot is `RowDot::Neutral`, filled.
6. `work_type_word` for the state `Confirmed` uses the known and the other agreed roles of the link. When the label
   has no known role but other roles, the word is the label and the dot is `Neutral`. For the state
   `RoleFromRelease`, keep only the known roles of the release side (R-AGREED-2 item 6, last sentence).
7. The binding function `publisher_role_label` takes the agreed words. It gives the label with the other roles, and
   its result tells the dot (a known role or neutral). Add a field to `PublisherRoleLabel` if it is necessary.
8. Find each other place in `publisher/src`, `api/src` and `ffi/src` that writes "Feed" for a feed with agreed words
   (search for `FEED_WORD` and `role_label`), and apply items 2 and 3 there. `curators.rs` uses `role_label`: apply the
   rule if its rows have agreed words. Tell each place in the report.
9. Do not make an architecture choice. If a rule is not clear, stop and report it.

## Cases

- `publisher/cases/publisher-cases.json`: add cases to the sections `role_labels`, `kinds`, `search_row_type_words`
  and `entity_page_works`, with `owner` "musicindex ADR 0158 R-AGREED-2". Cover: `["studio"]`; `["label studio
  host"]`; `["Studio", "hosting"]` ("Publisher · Studio"); `["artist", "producer"]` ("Artist · Producer", artist dot);
  and a confirmed page work with only `studio`.
- Change each existing case that expected "Feed" for a feed with other agreed roles, and tell which ones.
- `api/cases/artist-browse-cases.json`: the Backstage case of api task 075 has the row "Studio One" with
  `["studio"]` and the row "Unknown Count" with `["producer"]` and no link count. Update the expected rows by the
  new rule.
- Check `api/cases/search-list-cases.json` and the other files in `api/cases/` for rows with other agreed roles.

## Files

- Change: `publisher/src/`, `publisher/cases/publisher-cases.json`, `publisher/tests/publisher_cases.rs`, the api
  files that build a row word or a dot, their case files, `ffi/src/publisher.rs`, `ffi/src/api.rs` only if a type
  changes, and the publisher runners `ffi/tests/swift/publisher/main.swift` and
  `ffi/tests/kotlin/publisher/PublisherCases.kt`, and the api runners if a dot value is new there.
- Do not change `AGENTS.md`, `node/`, `ffi/src/node.rs` or the node runners. They hold a different finished change.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Role label | extend | publisher/src/roles.rs | The one label function. |
| Agreed role words | reuse | publisher/src/roles.rs | `rel_set` gives the words. |
| Publisher kind | extend | publisher/src/kind.rs | It gives the roles to the type word. |
| Row type word and dot | extend | publisher/src/row_text.rs | The one type word function. |
| Link state | extend | publisher/src/link_state.rs | The state of a feed with other roles. |
| Binding of the dot | extend | ffi/src/publisher.rs | The apps get the label and the dot. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `ffi/tests/swift/run.sh`, and after it `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
