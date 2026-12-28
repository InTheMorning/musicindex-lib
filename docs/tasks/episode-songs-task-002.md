# Episode Songs Task 002: The Song List Rules

- Owner: Rainbrook ADR 0035 §The songs of an episode items 2, 4, 6, 7 and 11
- Words: `docs/glossary.md` of musicindex, rows "Unknown song" and "Song N of M, Songs"
- Request: orchestrator, 2026-12-25 (musicindex ADR 0117 R-CORE-1)

## Goal

`EpisodeSongs` gives the four rules of the song list that Rainbrook had in Swift, and the three texts. Rainbrook and
Rainbrook for Android then use the same rules.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Episode songs | extend | api/src/boost/episode_songs.rs | It holds the splits, the reads and the navigation ranges. |
| Texts | extend | language/src/lib.rs | It holds each message with its French text. |
| Binding | extend | ffi/src/boost.rs | It gives `EpisodeSongs` to Swift and Kotlin. |

## Work

1. `current_index(position)` gives the index in `songs` of the song whose navigation range has the position.
2. `button_text(position, language)` gives "Songs" before the first song, and then "Song 2 of 19".
3. `marks(duration)` gives the start of each song as a part of the duration. A start at or after the duration gives no
   mark. With no known duration there are no marks.
4. `next(position, duration)` gives no song that starts at or after a known duration.
5. `START_TOLERANCE_SECONDS` is 0.05. It applies to `shown_song`, `current_index`, `button_text` and `next`. The app gives
   the raw position.
6. `songs(language)` gives the title "Unknown song" for a song that musicindex does not have, and `is_title_unknown` is
   `true`. A song with no recipient has the state `Unknown` and keeps its own title.

## Operator Choices

Operator choices, 2026-12-25, received through the orchestrator session:

1. A duration of 0 or less is not known. **Next** then goes to the next song.
2. The boost and `previous` do not use the tolerance. In the 0.05 s before a song, the player shows the new song and a
   manual boost pays for the position before it. The previous song gets the benefit for this small time.

## Acceptance criteria (mechanical)

The case "The song list gives the current song, the marks and the texts" in `api/cases/boost/episode-songs-cases.json`
gives each rule in English and French. Rust, Swift and Kotlin run it. Each other case gives an equal result, and its
`songs` rows also have the new field.

## Acceptance criteria (visual)

The song list, the button and the marks on each phone. These checks belong to the apps.
