# Task 043: The Third-Party Notices Of The Binding

Owner: Rainbrook `docs/plans/app-store-submission-plan.md` item C7. MIT, Apache-2.0, BSD, ISC, Zlib and Unicode-3.0
require their license text with a binary copy. MPL-2.0 requires a statement of where its source is. The musicindex
ADR 0145 R-ABOUT-4 (musicindex `d4be518`) owns the sources of the notices. Each app copies the Rust notices file at
build time from its pinned revision of musicindex-lib.

Operator choice (orchestrator session, 2026-12-16): the file also gives the notices of the Rust standard library.
This is a defect correction.

Operator choice (orchestrator session, 2026-12-16): `rust-toolchain.toml` and CI use Rust 1.99.1, the version of
the two app builds. The version line of the file then names the `rustc` that builds the binary. Each app build checks
that its toolchain is the same as the version line. This is a defect correction. The crates keep
`rust-version = "1.93"`, and CI does not build with 1.93.

Operator choice (lib session, ADR 0145 open point 2): the path of the Rust notices file is
`ffi/notices/THIRD-PARTY-NOTICES.txt`. It is one file for the two apps. It holds the union of the crates of the four
targets, so each app gets at most three crates of the other platform.

Source: a message from the orchestrator session on 2026-12-16. On 2026-12-16 the operator asked for store compliance of
the two apps.

Status: done on 2026-12-16.

## Goal

The iPhone app and the Android app contain the `musicindex-ffi` binary. They showed no notices. This task gives one
generated file that the two apps can show, and a check that keeps the file current.

## Files

- Read: `ffi/Cargo.toml`, `Cargo.lock`, `.github/workflows/ci.yml` and the app build scripts that name the targets.
- Change: `ffi/tests/third_party_notices.rs` (new), `ffi/notices/THIRD-PARTY-NOTICES.txt` (new),
  `ffi/notices/texts/CC0-1.0.txt` (new), `ffi/notices/texts/MPL-2.0.txt` (new) and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Dependency graph | reuse | Cargo.lock | `cargo tree` and `cargo metadata` read the graph and the license field of each crate. |
| Case test form | reuse | api/tests/station_cases.rs | The check is a Rust integration test, so `cargo test` runs it in the gate and in CI. |
| Notices generator | new | ffi/tests/third_party_notices.rs | Searched this repository, `~/.cargo/bin`, the `PATH`, `~/build` for `about.toml`, `deny.toml` and notices files, and the Rainbrook scripts. No cargo-about, cargo-deny or cargo-license is installed. Only `~/build/stophammer/deny.toml` exists, and it checks licenses but makes no notices. A new tool needs a download and a binary on each gate machine, so the test uses `cargo` only. |

## Design

1. The crates are the union of `cargo tree -p musicindex-ffi -e normal,no-proc-macro --locked` for the targets
   `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `aarch64-linux-android` and `x86_64-linux-android`. Build
   dependencies, dev dependencies and proc macros do not go into the binary, so the file does not list them.
2. The file does not list the crates of this workspace. Its header gives their license and the URL of their source.
3. For each crate, the file gives the name, the version, the license field and the source URL. The source URL is the
   crates.io page of the version, or the Git URL and the commit.
4. The texts are the files of the crate package with a name that starts with LICEN, COPYING, NOTICE or UNLICENSE. The
   file gives each different text one time, with the crates that use it. A crate with an `OR` license gets all its
   license files.
5. `secp256k1-sys` compiles the bundled C library libsecp256k1. The file also gives
   `depend/secp256k1/COPYING` of that crate.
6. A crate package with no license file gets the standard text from `ffi/notices/texts/`. The MPL-2.0 text is the
   `LICENSE` file of cbindgen 0.28.0. The CC0-1.0 text is the `LICENSE` file of hex-conservative 1.3.0. The test
   stops with a message for a crate with no license file and no standard text.
7. A section lists each MPL-2.0 crate with the address of its source.
8. The check of R-ABOUT-4 item 2 compares the content, not the time of `Cargo.lock`. A change of `Cargo.lock` that
   changes the crates or the licenses of the binary makes the test fail. A change that does not change the binary
   needs no new file.
9. The binary links the Rust standard library statically. The last section of the file is the text of
   `share/doc/rust/COPYRIGHT-library.html` of the toolchain, with its version line. The `rustc` component installs
   that file, so each toolchain has it. The test keeps the `pre` text as it is, and removes the tags and indents of
   the other text. The text changes with the toolchain version, so a new version in `rust-toolchain.toml` makes the
   test fail until the file is written again.
10. The test compares the file with the generated text. When they differ, the message gives the fix:
   `UPDATE_NOTICES=1 cargo test -p musicindex-ffi --test third_party_notices`.

## Findings for the operator

These crates have a license that is not in the permissive set (MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC,
Zlib, Unicode-3.0) and is not MPL-2.0. This task changes no license.

- CC0-1.0, a public domain dedication: `bitcoin-consensus-encoding` 1.3.0, `bitcoin-internals` 0.6.0 and 0.7.0,
  `bitcoin_hashes` 1.2.0, `hex-conservative` 1.3.0, `secp256k1` 0.30.0 and `secp256k1-sys` 0.10.1.
- AGPL-3.0-only with no LICENSE-EXCEPTION: `stophammer-parser` 0.26.0 (commit
  af314fba95be2322ab7626c8bcd53ab4d39cc340). Its app store permission waits for a second author (operator action
  P1).

Each other crate has the permissive set or MPL-2.0 in its license expression. `Unlicense OR MIT` and
`Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` permit MIT.

No crate in the binary has an empty license field.

These crate packages have no license file: the four rust-bitcoin crates (CC0-1.0), and `uniffi`, `uniffi_core` and
`uniffi_pipeline` 0.33.0 (MPL-2.0). The file gives the standard text for them.

## Open

1. The file covers only the Rust crates. The Swift packages and the Gradle libraries of the two apps need their own
   notices.

## Acceptance criteria

Mechanical:

1. `cargo test -p musicindex-ffi --test third_party_notices` passes with the file in the commit.
2. A change to the file makes the test fail with the message of design item 10. I checked this with one added line.
3. The gate passes: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and the Swift and
   Kotlin runners.

Visual: none in this repository. The apps show the file in a separate task.
