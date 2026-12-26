# Credit Roles Task 002: Find A Group With Hyphens

musicindex ADR 0162 R-LANG-10 items 4 and 5 are the rule. This task corrects a defect of commit `5371239`.

Read `~/.agents/skills/asd-ste100/SKILL.md` before you write prose. Do not commit. Do not edit a different repository.
Change only the files that this task names. Do not change `docs/tasks/episode-songs-task-002.md`.

## The defect

MSP 2.0 writes the group of a credit with hyphens and no period: `audio-production`, `video-post-production`, `misc`
(`../MSP-2.0/src/types/feed.ts`, `PERSON_GROUPS`). The index keeps this text. `find_group` in
`language/src/credit_roles.rs` compares only words between spaces, so it does not find these groups. "Editor" in
`video-post-production` then gets the name of the group "Writing".

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Group comparison | extend | `language/src/credit_roles.rs` | `find_group` is the one search for a group |
| Case file | extend | `language/cases/credit-roles-cases.json` | The Rust, Swift and Kotlin runners already read it |

## Work

1. `language/src/credit_roles.rs`: the comparison of a group reads a space, a hyphen and a period as the limit of a word,
   and it ignores capitals. Thus `Video Post-Production`, `video-post-production` and `video post production` are one
   group, and `misc` and `Misc.` are one group. `find_group` uses it, and `role_name` and `group_name` use `find_group`.
2. The comparison of a role does not change. MSP 2.0 writes a role with the spaces and hyphens of the list. Thus
   `groups_of`, which gets a role, does not change.
3. Correct the module comment. It states the two comparisons and names MSP 2.0 as the reason for the group form.
4. `language/cases/credit-roles-cases.json`: add cases and do not change a present case.
   - Role cases: "editor" with `video-post-production`, with `Video-Post-Production` and with `video post production`.
     Also "audio engineer" with `audio-production`.
   - Group cases: `audio-production`, `audio-post-production`, `video-post-production`, `misc`, and `other-group`, which
     is not in the list and comes back with no change.
   - Take each expected name from `language/texts/`.
5. `api/cases/information-cases.json`: add one credit case in French, "editor" with the group `video-post-production`. Its
   owner is musicindex ADR 0162 R-LANG-10.

## Acceptance criteria

Mechanical: run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-language -p musicindex-api`. The new cases pass, and no present case changes. The main session
runs the Swift and Kotlin runners.

Visual: none.
