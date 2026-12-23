# Task 004: The Crate Owns The Text Of `TXXX:Podcast Contributors`

Owner: musicindex ADR 0101 R-TAG-1 item 4 (an app keeps no copy of the frame code) and R-TAG-2 item 4 (the value form
of a frame does not change). Source: HitIt `docs/pending-human-checks.md` item 10.

Operator choice (orchestrator session, 2026-12-23): `musicindex-tags` owns the text of `TXXX:Podcast Contributors`,
as it owns the text of `TIPL` and `TMCL`.

## Goal

HitIt joins the entries `role: name` with " / ". A name with " / ", for example "AC / DC", does not read back the
same. The crate gets one function that writes the text and one function that reads it. Each pair reads back the same.

## The Text

1. The form stays `role: name / role: name`. A value with no special character keeps the same bytes as before.
2. The writer puts a backslash before these characters of a role or a name:
   - each backslash
   - a `/` that has a space or the start before it, and a space or the end after it. "AC/DC" thus stays "AC/DC".
   - a `:` with a space after it, only in a role.
3. The reader divides the text at each " / ". The escaped text of an entry never contains " / ".
4. The reader divides an entry at the first ": " whose colon is not escaped. An odd number of backslashes before the
   colon escapes it.
5. The reader changes `\\`, `\/` and `\:` to the second character. A backslash before a different character, or at the
   end, stays. Thus an old "AC\DC" reads the same.
6. An old file can have `vocals: AC / DC` with no escape. The writer always gives a role, so a part with no role is the
   rest of the name before it. The reader puts it back with " / ". A part with no role before the first entry gives no
   pair, so "Alice and Bob" gives an empty list and the app shows the text.
7. The reader cannot repair each old text. An old name whose rest contains ": " divides there. An old name that starts
   with "/ " is lost, because its first " / " takes the space of the ": ". An old entry with an empty role gives a pair
   with an empty role. The writer makes none of these texts.

## Functions

- `contributors_value(pairs) -> Result<String, BadInvolvedPerson>`, with the same input form as `involved_people_value`.
  It trims each role and each name. The causes are `EmptyRole`, `EmptyName` and `NoSameReadBack`. No pairs give an empty
  text.
- `parse_contributors(value: &str) -> Vec<(String, String)>`, the (role, name) pairs in sequence.

## Files

- New: `tags/src/contributors.rs`, `tags/tests/contributors.rs`.
- Change: `tags/src/lib.rs` (the private module and the exports), and the doc comments of `BadInvolvedPerson` in
  `tags/src/audio.rs` and of `PodcastTags.contributors` in `tags/src/podcast.rs`.
- Do not change the text or the behavior of `TIPL` and `TMCL`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Error of a bad pair | reuse | tags/src/audio.rs | `BadInvolvedPerson` and its cause fit. |
| `TIPL` and `TMCL` text | reuse | tags/src/audio.rs | It stays. It refuses " / ", because it is only an edit value. |
| Frame write and read | reuse | tags/src/audio.rs | `write_id3v24_edits` and `read_podcast_tags` move the text. |
| Contributors text | new | tags/src/contributors.rs | Searched `tags/src/`: no code has an escape for a text list. |

## Acceptance criteria (mechanical)

1. `[("vocals", "AC / DC"), ("bass", "Josh")]` gives `vocals: AC \/ DC / bass: Josh` and reads back the same.
2. A write to an MP3 file and to a FLAC file, and then `read_podcast_tags`, gives the same pairs for "AC / DC".
3. These names and roles read back the same as the first, the middle and the last pair: "AC/DC", "/ x", "x /", "/",
   "a / / b", "\", "x\", "\/", "AC\DC", "a \/ b", "Josh: Jr", and the roles "lead: vocals", "lead:", "x\", "a / b".
4. `guitarist: Alice / musician: Alice / audio engineer: Bob` is the written text of its three pairs.
5. The old text `vocals: AC / DC / bass: Josh` gives ("vocals", "AC / DC") and ("bass", "Josh").
6. "Alice and Bob" and "" give no pair. An empty role and an empty name give their cause and index.

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-tags --all-targets -- -D warnings` and
`cargo test -p musicindex-tags`. Write comments in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.
