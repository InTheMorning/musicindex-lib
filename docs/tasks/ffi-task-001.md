# Task 001: The Kotlin Case Run Of musicindex-ffi

Owner: musicindex ADR 0117 R-CORE-5 item 2. Each binding runs the case files of each subject that it exposes. The
orchestrator session sent the task on 2026-12-06. Rainbrook for Android calls the Kotlin binding from its commit
969eb80, at musicindex-lib revision 24413f0.

## Goal

Run the case files of the value, search and publisher subjects through the Kotlin binding of musicindex-ffi. The
test runs on the JVM with JNA. Use the case files and the sections of the Swift test in `ffi/tests/swift/`. The CI job
`ffi-kotlin` runs the test, and the job `ffi-swift` runs the Swift test.

## Files

- Read: `ffi/tests/swift/run.sh`, `ffi/tests/swift/value/main.swift`, `ffi/tests/swift/search/main.swift`,
  `ffi/tests/swift/publisher/main.swift`, `ffi/tests/kotlin/run.sh`, the generated file
  `target/ffi-kotlin/gen/uniffi/musicindex_ffi/musicindex_ffi.kt` (`ffi/tests/kotlin/run.sh` makes it),
  `~/build/rainbrook-android/app/src/test/java/org/rainbrook/rainbrook/AmountCasesTest.kt`.
- Change: `ffi/tests/kotlin/value/ValueCases.kt` (new), `ffi/tests/kotlin/search/SearchCases.kt` (new),
  `ffi/tests/kotlin/publisher/PublisherCases.kt` (new). The main session writes `ffi/tests/kotlin/run.sh`,
  `.github/workflows/ci.yml` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Binding build and generation | reuse | ffi/tests/swift/run.sh | The Kotlin script uses the same cargo and uniffi-bindgen steps. |
| Kotlin run script | new | ffi/tests/kotlin/run.sh | Searched ffi/tests, wasm/tests and scripts of musicindex-lib: only a Swift and a Node.js runner exist. |
| Case runners | new | ffi/tests/kotlin | Searched ffi/tests of musicindex-lib and the test folder of Rainbrook for Android: only Swift runners and one amount test exist. A Kotlin file cannot reuse a Swift file. |
| JSON reader | reuse | ffi/tests/kotlin/run.sh | org.json, the JSON library that Rainbrook for Android uses in its tests. The script downloads it. |

## Rules For The Runners

- Each file is a port of the Swift file of the same subject. Keep each check, each direct check and each
  section-count check of the Swift file. Do not add or remove a check.
- Each file has the package `musicindex.ffi.kotlin.value`, `musicindex.ffi.kotlin.search` or
  `musicindex.ffi.kotlin.publisher`, and a top-level `fun main(args: Array<String>)`. `run.sh` starts the classes
  `ValueCasesKt`, `SearchCasesKt` and `PublisherCasesKt`.
- Read JSON with `org.json`. A JSON `null` and a missing key are the same value, as in the Swift `Decodable` optional.
- Compare typed values, not `toString()` text, where the Swift file compares typed values.
- In the search runner, the cursor and each range are UTF-16 code units. A Kotlin `String` index is a UTF-16 index.
- On success, print the line of the Swift file. Write "Kotlin binding" for "Swift binding".
  On a difference, print each difference and call `kotlin.system.exitProcess(1)`.
- Each file starts with a comment in the style of the Swift file. The comment names musicindex ADR 0117 R-CORE-5
  item 2 and `ffi/tests/kotlin/run.sh`.
- Write each comment in Simplified Technical English. The skill is
  `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not change a case file, a crate or `run.sh`. If a case fails, stop and report the case and the output.
- Do not commit. The main session reads the diff, runs the checks and makes the commit.

## Acceptance Criteria

Mechanical, proved by `ffi/tests/kotlin/run.sh`:

1. The script exits with status 0.
2. Each runner prints the same case count as the Swift runner of the same subject.
3. When one expected value in a case file changes, the runner of that subject exits with status 1. The main session
   does this check and restores the file.

Visual: none.
