# Queue Task: Smart Shuffle, Queue Shuffle And The Start Of An Idle Player

Change 2 is replaced, and Change 3 is changed, by [task 002](queue-task-shuffle-002.md).

Owner: Rainbrook ADR 0034 §The Play button of a page. Musicindex ADR 0166 Open Point 1 owns the page shuffle.
Operator choice, 2026-12-29: a smart shuffle, a button that mixes the queue, and a tap that starts playback when nothing plays.

## Goal

1. `shuffle_order` puts items of the same artist and of the same release apart.
2. A queue event mixes the rest of the context one time.
3. `PlayNext` and `AddToQueue` can start playback, and the queue decides it.

## Rules For The Delegate

- Read `AGENTS.md` and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Do not commit. Do not change a file that is not necessary for this task. Put temporary files in `target/`, and delete them.
- Write your own code. Do not copy code from a different project.
- Do not change the expected values or the format of a present case, except as this file states.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Seeded shuffle | extend | `api/src/page_header.rs` | It has `shuffle_order` and `shuffle_index`. |
| Queue model | extend | `api/src/player/queue.rs` | It has the context, Up Next and History. |
| Playback state | reuse | `api/src/player/transport.rs` | `PlaybackState::can_stop` tells if a source is active. |
| Bindings | extend | `ffi/src/player.rs` | The queue binding is here. `shuffle_order` is in `ffi/src/api.rs`. |
| Queue cases | extend | `api/cases/player/queue-cases.json` | The three runners read it. |
| Shuffle cases | extend | `api/cases/page-header-cases.json` | The three runners read the key `shuffle_order`. |

## Change 1: the smart sequence

Move the shuffle code to a new module `api/src/shuffle.rs`. The new signature replaces the old function:

```rust
pub struct ShuffleKey { pub artist: Option<String>, pub release: String }
pub fn shuffle_order(keys: &[ShuffleKey], seed: u64) -> Vec<u32>
```

`ffi` gives the record `ShuffleKey` and `shuffle_order(keys: Vec<ShuffleKey>, seed: u64)`. `artist` has the default `None`.

1. Make the plain sequence with the present algorithm and the present random numbers.
2. Group its items by artist, in the sequence in which each artist first occurs. Compare the artist names with no space at the ends and in lowercase.
   An item with no artist, or with an empty artist, uses its release as its artist group. Such a group is never the group of a named artist.
3. In each artist group, group the items by release and apply the spread of item 4 to the releases. This gives the sequence of the artist.
4. The spread gets groups and the last group (or none), and gives a sequence of groups. Item `i` of a group of `k` items gets the position
   `(i * S + r) / k`. `S` is 2^32, and `r` is a new random number from 0 to `S - 1` for each item. For each step, `m` is the largest count of
   items that remain in one group, and `q` is the count of the other items that remain:
   - If `m > q` and the largest group is not the last group, take the largest group.
   - If `m > q` and the largest group is the last group, take the group with the lowest next position, from all groups.
   - If `m <= q`, take the group with the lowest next position, from all groups except the last group.
   - Equal positions use the group sequence.
5. Apply the spread to the artists, and take the next item of the sequence of that artist.

Results:

- Each index occurs one time. The same keys and seed always give the same sequence.
- The count of adjacent items of one artist is the lowest possible count: the larger of 0 and `m - q - 1` for the full list.
- For one artist, the same is true for the releases.
- One artist with one release gives the sequence of the old function. All present `shuffle_order` cases keep their expected values. Their `count`
  means that number of items with one artist and one release.
- With a sequence of 10,000 items of different artists, the function must not need more than some seconds in a debug build.

An internal form also gets the key of the item before the list, as the last artist group and the last release group. Change 2 uses it.
The release of that item has an effect only when the list has one artist. With more artists, a different artist comes first.
Do not use recursion or a hash sequence that can change between runs.

Rust tests: for many seeds and different group sizes, test the four results. Include one large group (20 items and 3 other items),
two equal groups, all different artists, no artists, and 0 and 1 items.
Shared cases: add 5 cases or more with `keys` in place of `count`, for the three runners.

## Change 2: the queue shuffle

`QueueEvent::ShuffleContext { seed: u64 }` mixes the context items after `context_position` one time, with the internal form of change 1. The
artist is `QueueItem.artist`, and the release is `QueueItem.feed_guid`. The item at `context_position` is the item before the list.

1. The current item, its origin, the context position, the resume position, Up Next, the title and `context_id` stay.
2. With fewer than two items after the position, or with no position, nothing changes. The result is `QueueResult::None` in all cases.
3. A history entry of this context (`context_id` is equal) can have a position after the current position. Change that position to the new
   position of the same item, so **Previous** and then **Next** stay correct.
4. The new method `PlaybackQueue::can_shuffle_context(&self) -> bool` tells if two or more items are after the position. Bind it also.
   The app shows the button only as available for `true`.
5. The doc comment of the event tells the app to give a new random seed for each tap.

Cases: a mix with the position at 1 of 8 items, with items in Up Next that stay. A mix while an Up Next item plays. A mix with one item after the
position, and with an empty queue. A history entry after the position (tap row 5, tap row 1, mix, Previous, Next).
In the Rust tests, also test that the first mixed item has a different artist than the item at the position when one is available.

## Change 3: the start of an idle player

`PlayNext` and `AddToQueue` get the field `page_tap: Option<PlaybackState>`. The JSON default is none, and none is not written. In `ffi` the
default is `None`, so the present calls of the apps compile.

1. With `None`, the behavior and the result stay the same. The app gives `None` for ⋯, for a row and for a long press.
2. The app gives its playback state only for a tap on the Play button of a page.
3. The items go into Up Next as now. If `can_stop()` is `true` for the state, the result is `None`: a source is active, and a pause is active.
4. If `can_stop()` is `false` and `items` is not empty, the queue starts the first item of Up Next, as `Next` does. The result is `Play` with
   this item. Use one private function for the two paths. For `AddToQueue` with items in Up Next before the tap, this is the first of these items,
   because Queue keeps its sequence.
5. With empty `items`, nothing starts.

Cases: each of the two events with the states `stopped`, `paused`, `playing` and no state. `AddToQueue` with `stopped` and an item in Up Next
before. `PlayNext` with `released` and a current item, which goes to History. Empty `items` with `stopped`.

## Documents

Update the module list and the `api/` text of `AGENTS.md` and `api/README.md` with one short line for each change, if such a list is there.

## Checks

In `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
Then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. If a sandbox stops a check, report it. There is no visual criterion.
