# Release Page Menu Task 001: The Menu Has All Actions And The State Icon Gives A Text

On the public release page of the phone apps, the state icon only shows the state of the release. The ⋯ menu has all the
actions. A tap on the icon shows a short text.

The owners are musicindex ADR 0126 R-LIBRARY-7, ADR 0166 R-PAGEHEADER-1 item 3, and ADR 0174
R-NOTICE-8 item 5. The records are in `/home/citizen/build/musicindex/docs/adr/`. Read these rules first. Do not change
that repository.

## Choices

The orchestrator agreed to these choices on 2026-12-30. They are open for the operator.

- **Stop Downloads** shows only on a public release page, when a track waits or downloads. Its position is after the
  download entry and before the remove entry.
- The texts of "Queued" and "Downloading" name the stop, not the removal. The table of
  R-LIBRARY-7 has this change (musicindex commit `fb92782`).
- The text of "In the Library" needs the download entry and **Remove from Library** in the menu. Without one of them, only
  the first sentence shows.
- A withheld page keeps only **Share** and **Report** (`withheld_actions` does not change).
- A private release page does not change. Its app shows **Remove from Library** as it does now.

## Work

1. `api/src/page_header.rs`: add `AddToLibrary`, `StopDownloads` and `RemoveFromLibrary` to `PageMenuItem`.
2. Add this type, and add the parameter `library: Option<PageLibrary>` to `page_actions` between `downloads` and
   `private_feed`.

   ```rust
   /// The Library facts of a release page
   pub struct PageLibrary {
       /// The Library has the release.
       pub in_library: bool,
       /// The app can add the release.
       pub can_add: bool,
   }
   ```

   `None` gives no Library entry. The documentation says that `FeedPageView::can_add_release` gives `can_add`.
3. For a public release page (`PageKind::Release`, not a private feed), the menu has these entries:
   - `AddToLibrary`: `library` is present, `in_library` is false and `can_add` is true. It does not need `can_play`.
     Its position is directly after `AddToQueue`, thus before the download entry.
   - `StopDownloads`: a track state in `downloads` is `Queued` or `Downloading`. It does not need `can_play` or
     `PageDownloads::complete`. Its position is after `Download` and before `RemoveDownloads`.
   - `RemoveFromLibrary`: `in_library` is true. It does not need `can_play`. Its position is after `Share` and before
     `Report`.
   No other page kind and no private page gets one of these entries.
4. Add `stop_downloads_word: Option<String>` to `PageActions`, as the other two download words. The text is
   "Stop Downloads", or "Stop Download" when `track_count` is 1. In French: "Arrêter les téléchargements" and
   "Arrêter le téléchargement". The documentation of `StopDownloads` says that the app sends the existing
   `DownloadEvent::Stop` with the track GUIDs of the page. This event keeps the complete files. Do not add an event.
5. `api/src/feed_page.rs` gives `None` for `library`, because the page model does not know the Library. The documentation
   of `page_actions` says that the app calls it with the Library facts.
6. Add this function next to `page_actions`, with its result type.

   ```rust
   pub struct ReleaseStateText { pub text: String, pub spoken: String }

   pub fn release_state_text(
       state: &LibraryItemState,
       track_count: u32,
       menu: &[PageMenuItem],
       language: Language,
   ) -> ReleaseStateText
   ```

   The first sentence gives the state. The second sentence shows only when `menu` has each necessary entry. `spoken` is
   the same text with "More" in English and "Plus" in French in the position of ⋯.
7. `language/`: add the texts. Use one message for each sentence. The second sentences get the sign or the spoken word as
   a variable. Use `PLURAL` for the forms with one track. The French texts are drafts (musicindex ADR 0162 R-LANG-6).
8. `ffi/src/api.rs`: bind the new menu items, `PageLibrary`, `stop_downloads_word`, `ReleaseStateText` and
   `release_state_text(state, track_count, menu, language)`. A binding only changes types.
9. Correct each caller of `page_actions` in `api/`, `ffi/` and the runners. Add one line about the function to
   `api/README.md`, near the line on ADR 0166.

## The texts

| State | Necessary entries | English | French |
| --- | --- | --- | --- |
| `NotInLibrary` | `AddToLibrary` | Not in your Library. Use ⋯ to add it. | Pas dans votre bibliothèque. Utilisez ⋯ pour l’ajouter. |
| `InLibrary` | `Download` and `RemoveFromLibrary` | In your Library. Use ⋯ to download or remove it. | Dans votre bibliothèque. Utilisez ⋯ pour télécharger ou retirer cet élément. |
| `Queued` | `StopDownloads` | Waiting to download. Use ⋯ to stop the downloads. | Téléchargement en attente. Utilisez ⋯ pour arrêter les téléchargements. |
| `Downloading` | `StopDownloads` | Downloading. Use ⋯ to stop the downloads. | Téléchargement en cours. Utilisez ⋯ pour arrêter les téléchargements. |
| `Partly` | `Download` | 2 of 3 tracks downloaded. Use ⋯ to download the rest. | 2 pistes sur 3 téléchargées. Utilisez ⋯ pour télécharger le reste. |
| `Downloaded` | `RemoveDownloads` | Downloaded. Use ⋯ to remove the downloads. | Téléchargé. Utilisez ⋯ pour supprimer les téléchargements. |
| `Failed` | `Download` | Download failed. Use ⋯ to download again. | Échec du téléchargement. Utilisez ⋯ pour télécharger à nouveau. |

With `track_count` 1, "the downloads" is "the download", and « les téléchargements » is « le téléchargement ».
The numbers of `Partly` come from the state. In French, one downloaded track gives "1 piste sur 3 téléchargée."

## Cases

Add the cases to `api/cases/page-actions-cases.json`. The Rust, Swift and Kotlin runners read each field.
An existing case with no `library` field gives `None`. The existing expected menus do not change.

1. The full sequence for a public release with funding data, 8 tracks, one of them queued, not in the Library:
   play next, add to queue, add to library, download, stop downloads, remove downloads, add to playlist, follow,
   auto-boost, select, reverse order, share, report. The code shows support links only on other pages. Do not change that.
2. The same release in the Library: no add entry, and `remove_from_library` between share and report.
3. A release in the Library that cannot play: `remove_from_library` shows.
4. A release that is not in the Library and has `can_add` false: no Library entry.
5. A release that cannot play, with `can_add` true: `add_to_library` is the first entry.
6. A private release and an artist page with Library facts and a running download: no new entry.
7. One track that downloads: the word is "Stop Download". A failed or complete download gives no stop entry.
8. An incomplete track list with a queued track: the stop entry shows.
9. The state text: each of the seven states in the two languages, with and without its entries, and the spoken text.
   Add the one-track form of `Queued`, `Downloading` and `Downloaded`, "In the Library" with only one of its two
   entries, and `Partly` with one downloaded track.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page menu | extend | api/src/page_header.rs | `page_actions` gives the menu of each page. |
| Release state | reuse | api/src/download/item_state.rs | `LibraryItemState` has the seven states. |
| Stop event | reuse | api/src/download/model.rs | `DownloadEvent::Stop` keeps the complete files. |
| Text catalog | extend | language/texts/en.ftl | It gets the new texts, and `fr.ftl` also. |
| State text | new | api/src/page_header.rs | Searched `item_state.rs`, `pill.rs` and `page_header.rs`. No function gives a state with an action of the menu. |
| Binding | extend | ffi/src/api.rs | It has the page types. |

## Acceptance criteria (mechanical)

1. Each case passes in the Rust, Swift and Kotlin runners.
2. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass in `language`, `api` and
   `ffi`.
3. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass.

## Constraints

Do not commit. Change only `language/`, `api/` and `ffi/`.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
Put temporary files of more than 100 MB in `target/`.
