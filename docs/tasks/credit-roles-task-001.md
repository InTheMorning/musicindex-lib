# Credit Roles Task 001: The List Of The Credit Roles And Their Shown Names

musicindex ADR 0162 R-LANG-10 is the rule. It is at musicindex `cf9c2d6`, and it makes this repository the owner of the
list. Read it first: `git -C ../musicindex show cf9c2d6:docs/adr/` gives the file name of ADR 0162.

Read `~/.agents/skills/asd-ste100/SKILL.md` before you write prose. Do not commit. Do not edit a different repository.
Change only the files that this task names. Do not change `docs/tasks/episode-songs-task-002.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Message keys and Fluent files | extend | `language/src/lib.rs` | Each shown name is one message, with the `fr-CA` differences |
| Fluent guard | reuse | `language/tests/texts.rs` | It finds a missing key and an equal `fr-CA` text |
| Role list | new | `language/src/credit_roles.rs` | Searched `language/`, `publisher/` and `api/`. The list is only in `../musicindex-studio/crates/core/src/roles.rs`. It moves here, and Studio then deletes its list |
| Role text of a credit | extend | `api/src/information.rs` | `CreditFacts::view` makes `role_text` |
| Binding runners | extend | `ffi/tests/swift/run.sh` | It runs each case file |

## Work

1. `language/src/credit_roles.rs`, a public module `credit_roles` of `musicindex-language`. Take the 12 groups and the 70
   roles from `../musicindex-studio/crates/core/src/roles.rs`, in the same sequence, with its comment on the source of the
   names (Podcast Taxonomy `f593c5da`, CC0 1.0, and MSP 2.0). Do not take `wire`, `normalize_role` and `is_group`,
   because they are rules of Studio. The API:
   - `pub struct Role { pub name: &'static str, message }` and
     `pub struct RoleGroup { pub name: &'static str, pub roles: &'static [Role], message }`. `name` is the English taxonomy
     word. The field `message` is private. Each struct has `shown_name(&self, language: Language) -> &'static str` or
     `-> String`, as the text function permits.
   - `pub fn groups() -> &'static [RoleGroup]`.
   - `pub fn groups_of(role: &str) -> Vec<&'static RoleGroup>`, in the sequence of the list.
   - `pub fn role_name(role: &str, group: Option<&str>, language: Language) -> String`.
   - `pub fn group_name(group: &str, language: Language) -> String`.
2. The comparison ignores capitals, the space at each end and additional spaces between words. The group of the feed
   selects the role. If the group is absent, unknown or does not hold the role, the first group with that role gives the
   name. A role or a group that is not in the list comes back with no change, also its spaces and capitals.
3. Messages: add one key for each group and each role to `language/src/lib.rs` and the three files in `language/texts/`.
   The keys are `credit-group-GROUP` and `credit-role-ROLE` in lowercase with hyphens. The two "Editor" roles have the keys
   `credit-role-editor-writing` and `credit-role-editor-video`. Put a comment above the keys in each file that names
   R-LANG-10. The English text is the name of the list.
   The French texts are in `../musicindex/docs/glossary.md`, section "Credit Roles". The mark `[fr-CA: TEXT]` gives the
   text for `fr-CA.ftl`, and it is not a part of the `fr` text. Make the entries with a temporary script outside the
   repository, and do not type them by hand.
4. `api/src/information.rs`: `CreditFacts` keeps `group_name` of the claim. `role_text` uses `role_name` for each link
   state. No other value changes: a search target, a comparison and a key keep the feed value.
5. `ffi/src/language.rs`, a module of `ffi/src/lib.rs`: `credit_role_name(role, group, language)` and
   `credit_group_name(group, language)`. `language` is the tag, as in the other modules. They have no rule of their own.
6. Case file `language/cases/credit-roles-cases.json`. `role_cases` have `owner`, `role`, `group` (text or null) and
   `names` with the tags `en`, `fr` and `fr-CA`. `group_cases` have the same form with no role. Include:
   - A listed role in lowercase, and one with capitals and additional spaces.
   - A role that is not in the list, "Guitar", and one with its own spaces.
   - "editor" with "writing", with "video post-production", with no group, with an unknown group and with "cast".
   - A role with a different `fr-CA` text, and one with no difference.
   - A listed group in lowercase, "misc.", and a group that is not in the list.
7. Runners of the case file: a Rust test `language/tests/credit_roles.rs`, `ffi/tests/swift/language/main.swift` and
   `ffi/tests/kotlin/language/LanguageCases.kt`. Add them to the two `run.sh` files. Use the small node runner as the
   example. Each runner fails when a list of cases is empty.
8. `language/README.md`: a short section on the list, its owner R-LANG-10, and its two open choices. These are the capitals
   of a listed role in English (item 4) and the masculine form of the French names (item 9). Correct the sentence "The
   apps own their labels" only if the new section makes it incorrect.

## Tests

- `language/tests/credit_roles.rs` also has these tests: "Music" is first and has 7 roles, 12 groups, 63 taxonomy roles,
  the English text of each entry is equal to its `name`, and "Editor" is the only role in two groups. A failure message
  names musicindex ADR 0162 R-LANG-10 and the correction.
- `api/cases/information-cases.json`: new cases with `owner` musicindex ADR 0162 R-LANG-10. Do not change a present case.
  Include a credit in lowercase with each link state, in English and in French, "editor" with the group
  "video post-production", and a role that is not in the list.
- Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
  Do not run the Swift and Kotlin scripts. The main session runs them.

## Acceptance criteria

Mechanical: the tests above pass, and no present case changes its expected value.

Visual, for a person who reads French: the names are correct, and they fit in the Information sheet of a small phone.

## Open For The Operator

1. A listed role shows its list name in English also, for example "Vocalist" for `vocalist` (R-LANG-10 item 4). The choice
   is in `role_name`.

Operator choice, 2026-12-26: a French role name uses a neutral form where possible. It gives the full pair only where no
neutral form exists, for example "Invité / Invitée" (R-LANG-10 item 9, musicindex `2fe4bbd`).
