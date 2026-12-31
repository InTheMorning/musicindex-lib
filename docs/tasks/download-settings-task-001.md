# Download Settings Task 001: The Queue Obeys The Settings And The Network

Music and podcasts have separate download settings. The download model decides which download can start now. The owner is
`/home/citizen/build/musicindex/docs/adr/0177-music-and-podcast-downloads-have-separate-settings.md`. Read R-DLSET-1,
R-AUTODL-1, R-AUTODL-3, R-WIFI-1 to R-WIFI-3 and its mechanical checks first. Task 002 adds the reads of the saved shows.

## Work

1. `api/src/download/queue.rs`: `DownloadJob` gets `group: Option<MediumGroup>`. A job from a `LibraryTrack` always has a
   group. `None` occurs only in a stored queue from before this field. Do not write the key when the value is `None`.
2. `DownloadEvent::Launch` gets `podcast_guids: Vec<String>`. A stored job with no group gets the group `Podcast` when its
   GUID is in this list, and `Music` in the other case. `LibraryModel::podcast_track_guids()` gives the list. The type of
   a job is Podcasts only for the group `Podcast` (R-AUTODL-3 items 1 and 2).
3. New types in `api/src/download/`:
   - `DownloadTypeSettings { auto_download: bool, wifi_only: bool }`. The default is `false` and `true`.
   - `DownloadSettings { music, podcasts }`, with one function that gives the settings of a group.
   - `DownloadNetwork { None, Metered, NotMetered }`.
4. New events of `DownloadModel`. The values stay after `Launch`, as `show_explicit` does.
   - `Settings { settings, now_ms }`. Before the first event, the default applies.
   - `Network { network, now_ms }`. Before the first event, the kind is not known.
   - `AppPaused { now_ms }` and `AppResumed { now_ms }`.
5. A queued job can start now by these rules:
   - With **Wi-Fi only** on, only the kind `NotMetered` permits it.
   - With **Wi-Fi only** off, each kind permits it except `None`. A kind that is not known permits it.
   - A job that cannot start takes no slot and does not stop a subsequent job. It also does not reserve its feed.
   - Keep the limits of three running jobs and one job for each feed, the host stops and the rule for a pending
     deletion.
6. The stored `Entry` keeps the condition that its running task has, as `unmetered: bool` with the default `false`. The
   effect `StartDownload` gets `needs_unmetered: bool`. It is `true` when **Wi-Fi only** is on for the type.
7. A running job stops and goes back to `Queued` in its position, with `CancelTask` and with no change to `tries`,
   `source` or the files, in these conditions:
   - The network is `Metered`, **Wi-Fi only** is on for its type, and the app is not paused.
   - Its condition is not the condition of the current setting. Then `advance` starts it again with the new condition
     when it can start now.
   Do this check after `Settings`, `Network`, `AppResumed` and `Recovered`. The network kind `None` stops no running
   job, because the system continues the task when the network comes back. Use the function of the page button task that
   puts a running job back in the queue.
8. While the app is paused, the system applies the condition (R-WIFI-2 items 5 and 6). `AppPaused` thus starts jobs in
   the free slots in two steps. First, it starts the jobs that can start now. Then it starts the waiting jobs, with
   `needs_unmetered` from their setting. `advance` does the same while the app is paused. `AppResumed` applies item 7.
   The document of `AppPaused` tells that an app that starts in the background sends it before `Launch`.
9. A **waiting download** is a job in the state `Queued` that is not in `pending`, with **Wi-Fi only** on for its type and
   a network kind that is not `NotMetered`. Add these methods to `DownloadModel`:
   - `wait_reason(track_guid, language) -> Option<String>` gives "Waits for Wi-Fi" for a waiting download.
   - `release_wait_reason(track_guids, language) -> Option<String>` gives the text when one or more jobs of these tracks
     exist and each job is a waiting download. A failed or running job thus gives `None`.
   - `LibraryItemState::word_with_reason(reason: Option<&str>, language)`: the state `Queued` with a reason gives
     "Queued, Waits for Wi-Fi" through a Fluent message. Each other case gives `word(language)`.
   The state, the color and the tap do not change.
10. `DownloadModel::auto_download_jobs(items: &LibraryAddItems) -> Vec<DownloadJob>` gives the jobs of an add by the
    person (R-AUTODL-1 and R-AUTODL-2 items 1 and 2):
    - A release with the group `Music` gives its tracks when **Auto-download** of Music is on.
    - A release with the group `Podcast` gives no job.
    - A track gives a job when **Auto-download** of its type is on.
    - An explicit track gives no job while explicit content is off.
    The model sends no download itself. The app puts the jobs in its `Enqueue` or `EnqueueBatch` event.
11. Texts in `language/texts/en.ftl` and `fr.ftl`, with messages in `language/src/lib.rs`: the reason
    ("Waits for Wi-Fi", « En attente du Wi-Fi »), the group headings "Music" and "Podcasts", the labels
    **Auto-download** and **Wi-Fi only**, the two help texts of R-DLSET-1 item 4, and the four values of R-DLSET-1 item 5.
    Use an existing message when its text and its meaning are the same. The French labels are
    « Téléchargement automatique » and « Wi-Fi uniquement ». `fr-CA.ftl` gets each text where fr-CA has a different word
    ("balados").
    Give the texts to the app through one function
    `download_settings_view(settings: DownloadSettings, language) -> DownloadSettingsView`. The view has the value of the
    row **Library** and two groups. Each group has its heading, the label and the help text of **Auto-download**, the
    label of **Wi-Fi only** and the two values.
12. `ffi/`: bind each new item. Run the shared cases in the Rust, Swift and Kotlin runners. Do not write a rule in the
    binding.
13. `api/README.md`: describe the settings, the network kind, the condition and the reason in a small number of
    sentences. Do not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Download queue | extend | api/src/download/queue.rs | It selects the next job. It gets the type and the condition. |
| Download step function | extend | api/src/download/model.rs | It gets the settings, the network and the pause events. |
| Item state words | extend | api/src/download/item_state.rs | The reason comes after the word of the state. |
| Medium group | reuse | api/src/library/stored.rs | The type of a job is its group. |
| Add items | reuse | api/src/library/add.rs | The items of an add give the automatic jobs. |
| Texts | extend | language/src/lib.rs | The settings and the reason get messages. |

## Acceptance criteria (mechanical)

Put the cases in `api/cases/download/`, so that the three runners use them.

1. A table of each type, each value of **Wi-Fi only** and each network kind, with the kind that is not known, gives the
   start or the wait of item 5. The settings of one type do not change the result of the other type.
2. A waiting episode is first and a song can start. The song starts. The same is true for two jobs of one feed with
   different groups.
3. A change to `Metered` stops a running job with **Wi-Fi only**, and `tries` does not change. A change to `NotMetered`
   starts it again. A late `Completed` or `TaskStarted` of the canceled task changes nothing.
4. A change of **Wi-Fi only** to off starts a waiting job with `needs_unmetered: false`. A running job starts again with
   the new condition. A change to on does the opposite.
5. `None` keeps each queued job and stops no running job.
6. `AppPaused` on a metered network gives the free slots first to the jobs that can start, and then to the waiting jobs.
   `AppResumed` on the metered network takes the waiting jobs back with no try.
7. A stored queue with no group loads, and `podcast_guids` gives the types. A stored queue of this version keeps the group
   and the condition. A recovered task with an incorrect condition gets `CancelTask`, and its job waits or starts again.
8. The reason shows only for a waiting download, in English and French. A job that waits for its position on a
   `NotMetered` network has no reason. A release with one running job has no reason. The spoken text has the reason after
   "Queued".
9. `auto_download_jobs` gives jobs only for the type of the add. An add of a show gives none. An explicit track gives none
   while explicit content is off. **Auto-download** off stops no job in the queue.
10. `download_settings_view` gives the four values of the row **Library** in English, French and Canadian French.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` in
`language/`, `api/` and `ffi/`. The main session runs the Swift and Kotlin runners. Obey the skill
`/home/citizen/.agents/skills/rust-dev/SKILL.md`. Write comments and documents in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.
If two rules disagree, stop and report.
