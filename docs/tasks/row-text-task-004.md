# Row Text Task 004: The Code Names ADR 0180 As The Owner Of The Row Text

musicindex ADR 0180 replaces ADR 0122. It keeps the ids R-CLIENT-1 to R-CLIENT-7 and the item numbers.

## Work

Replace ADR 0122 with ADR 0180 in each comment, document and `owner` value of a case file.
Do not change these places:

- a `source` value that names ADR 0122, because it tells where a past correction came from.
- `nwc/cases/nwc-cases.json`, where the digits are part of a hash.
- the task files, which are records of finished work.

The main session does this task with a script. No delegate runs, because the change is one replacement of a number.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Owner values | extend | publisher/cases/publisher-cases.json | Each case names its owner. |

## Acceptance criteria (mechanical)

1. `git grep -n 0122 -- ':!docs/tasks' ':!nwc'` finds only `source` values.
2. The gate of the workspace passes, with the same number of tests.
