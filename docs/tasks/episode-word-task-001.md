# Episode Word Task 001: A Library Track Of A Podcast Has The Word "Episode"

Owner: musicindex ADR 0149 R-PODSEARCH-1 item 6 (the podcast words "Show" and "Episode", ADR 0087).

## Goal

A saved podcast episode gets the type word "Show". The add path and the load path call the release function for a track.
After this task, a Library track of the group podcast has the word "Episode". A podcast release keeps "Show".

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` first. Write each comment and case name in Simplified
  Technical English.
- Do not commit, push or change a file outside this repository.
- Do not change `docs/`, `AGENTS.md`, `README.md` files, `.claude/` or `.mcp.json`. The main session changes them.
- Edit the case file as text. Put large files in `target/`. Delete your temporary files at the end.
- Do not change a public name or a public type.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Stored type words | extend | `api/src/library/mod.rs` | `stored_release_type_word` and `type_word` give the words of a release. |
| Track from a page | extend | `api/src/library/add.rs` | `LibraryTrack::from_page` gives the word of an added track. |
| Private track word | extend | `api/src/library/private_feed.rs` | It has the only literal "Episode" of a stored track. |
| Stored group cases | extend | `api/cases/stored-group-cases.json` | It has the type word of a stored record after a load. |

## Change

- `api/src/library/mod.rs` gets one source of the stored word "Episode". `private_feed.rs` uses the same source and has
  no literal of its own.
- A track function gives "Episode" for the group podcast. For the group music, it gives the result of the release
  function, as before.
- `LibraryTrack::from_page` uses the track function.
- `with_type_words_again` corrects the tracks of a release and the single tracks. A podcast track always gets "Episode",
  also when the record has the word "Show" with no kind and no count.
- The words of music tracks, of releases and of private records do not change.

## Cases

Each case has `"source": "Episode word task 001"` if the other cases of the file have a source key.

- Change the case "Library podcast track with an unknown kind and a track count keeps Show". Its word is "Episode" and
  its owner is "musicindex ADR 0149 R-PODSEARCH-1 item 6". Give it a correct name.
- A podcast single track with the stored word "Show", no kind and no count gets "Episode" after a load.
- A Rust test: a podcast release with the word "Show" and a track with "Show" keeps "Show", and its track gets
  "Episode" after a load.
- A Rust test: `LibraryTrack::from_page` gives "Episode" for a page of the group podcast, and `LibraryRelease::from_page`
  gives "Show" for the same page.

## Checks

Mechanical, in `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and
`cargo fmt -- --check`. The main session runs the Swift and Kotlin programs.

There is no visual criterion.
