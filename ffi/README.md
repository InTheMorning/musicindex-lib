# musicindex-ffi

`musicindex-ffi` gives UniFFI bindings for Rainbrook and Rainbrook for Android.
musicindex ADR 0117 owns the binding rules. The subject crates own the behavior.
The app performs the I/O and effects that the subject crates give it.
Research: `research_notes/client-apps/shared-client-core.md` in `../musicindex-research`.

## Test

Run these commands from the workspace root:

```sh
ffi/tests/swift/run.sh
ffi/tests/kotlin/run.sh
```

The Swift test needs Linux, Cargo and `swiftc`.
The Kotlin test needs Cargo, curl, unzip, sha256sum and JDK 17 or a subsequent version.
The Kotlin test downloads its pinned compiler and libraries into `target/ffi-kotlin-tools`.

## Third-party notices

Each app copies `ffi/notices/THIRD-PARTY-NOTICES.txt` from its pinned revision and shows it.
musicindex ADR 0145 R-ABOUT-4 owns the notice rules.
Run this command from the workspace root to update the file:

```sh
UPDATE_NOTICES=1 cargo test -p musicindex-ffi --test third_party_notices
```

The file names the Rust version. Keep it aligned with `rust-toolchain.toml`, CI and the two app builds.
