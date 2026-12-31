# Download Settings Task 003: Corrections From The Review

A review of tasks 001 and 002 found six defects. The main session confirmed each one in the code. Correct them in the
tree, which has the two tasks with no commit. The owner is
`/home/citizen/build/musicindex/docs/adr/0177-music-and-podcast-downloads-have-separate-settings.md`. Read R-AUTODL-2 and
R-WIFI-2 first, and ADR 0155 R-NEW-8 item 4.

## Work

1. **A removed episode downloads again** (`api/src/library/show_reads.rs`). The person adds a new episode of a saved show
   as a single episode before the next read. Then the person removes it. The next read must not add it or download it.
   When a show has a stored state, `sync` adds to its known GUIDs the GUID of each Library track with the `feed_guid` of
   the show. The Library tracks are the tracks of the releases and the single tracks. A change gives one `SaveFollows`.
2. **Recovery discards a successful download** (`api/src/download/model.rs`, event `Recovered`). A task sends its result
   before `Recovered`, and its network condition is incompatible. Replay the early results before
   `requeue_incompatible_jobs`. A canceled task must still get no `ResumeTask`.
3. **Waiting episodes keep the three positions** (`api/src/download/model.rs`, `advance`, and
   `api/src/download/queue.rs`). While the app is paused, the system holds downloads that wait for Wi-Fi. They must not
   stop a job that can start on the current network (R-WIFI-2 items 3 and 6). When such a job is due and no position is
   free, put back only the number of held jobs that is necessary, the last in the sequence first. Cancel their tasks with
   `cancel_requeued_tasks`. A held job is a running job whose setting does not permit the current network. The number of
   tries does not change. A second event with no change must not cancel or start a job again.
4. **The show reads have their own time** (`api/src/library/show_reads.rs`, `api/src/library/mod.rs`). At this time, they
   follow the result of `Followed::start`. Thus an artist push read can prevent the read of the shows, and a failed follow
   gives a read of the shows at each opening of the Library. `ShowReads` keeps the start time of its last round.
   `ReadFollowedFeeds` starts a round when `refresh` is true, when no round was started, or when
   `FOLLOWED_READ_INTERVAL_SECS` is complete since that start. Share the due calculation with `Followed::due`, and do not
   write it a second time. A failed show gets its next read in the next round. `Closed` keeps the shows that the round did
   not read, and the next `ReadFollowedFeeds` continues them. `Load` and the setting off clear the time. The first read of
   a show with no state stays immediate.
5. **The first read has an old time** (`api/src/library/mod.rs`). `Response` changes `now_ms` and not `unix_secs`. The
   start time of a show read is the Unix time of the last event with `unix_secs`, plus the time in `now_ms` since that
   event. Do not collect rounded seconds from more than one response. Do not change the times of the follow reads.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Show reads | extend | api/src/library/show_reads.rs | It gets its own time and the GUIDs of the Library tracks. |
| Read interval | reuse | api/src/library/followed.rs | It has the interval of ADR 0155 and the due calculation. |
| Download queue | extend | api/src/download/queue.rs | It puts back a held job. |
| Download model | extend | api/src/download/model.rs | It has the recovery and the start of the jobs. |

## Acceptance criteria (mechanical)

Add shared cases in `api/cases/`, so that the Rust, Swift and Kotlin runners use them. Each case must fail without its
correction.

1. A show has a state. The person adds the episode "new" as a single episode and removes it. The next read gives no
   Library change and no download.
2. `Completed` with `Stored` comes before `Recovered`, and the task has an incompatible condition. The file is in the
   downloaded set, and no second start comes.
3. The app is paused with three held episodes of three shows, and one song waits. The network changes from none to metered.
   One episode gets a cancel, and the song starts. The two other episodes keep their tasks. The same network event again
   gives no cancel and no start.
4. `PushArtists` starts a full follow read. A subsequent `ReadFollowedFeeds` with no refresh gives the read of the saved
   show after the follow read.
5. One followed feed fails, and the show read is successful. `ReadFollowedFeeds` after one minute gives no show read. After
   15 minutes it gives one.
6. Two shows need a first read. The setting goes on at Unix time 100, and the first show answers 60 seconds later. The
   first read time of the second show is 160.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` in
`language/`, `api/` and `ffi/`. The main session runs the Swift and Kotlin runners. Obey the skill
`/home/citizen/.agents/skills/rust-dev/SKILL.md`. Write comments and documents in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not change `AGENTS.md`. Do not commit. Put temporary files of more
than 100 MB in `target/`. If two rules disagree, stop and report.
