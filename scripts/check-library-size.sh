#!/usr/bin/env bash
# Measures the Android arm64 library as the APK of Rainbrook for Android has it: without its symbol table.
# The API level, the cargo command, the remap flag and the Rust version must agree with
# rainbrook-android/scripts/build-musicindex-ffi.sh. A different API level gives a different size: API 29 gives a
# smaller relocation table than API 26.
# Run it before each commit that changes the library, and give the size in the report of the commit.
# The baseline is the library of page info task 001 (commit 8b7b59d) with these settings. The limit is 1,572,864 bytes
# above it, because the code of musicindex ADR 0172 and ADR 0173 is new. Orchestrator choice, 2026-12-27, open for the
# operator: the limit is 12,862,280. The earlier limit of 12,507,224 came from a measurement with API 29. Ask the
# orchestrator session before a commit goes above the limit.
# It needs cargo-ndk, the Rust target aarch64-linux-android and the NDK. ANDROID_NDK_HOME gives the NDK folder.
set -euo pipefail
cd "$(dirname "$0")/.."

baseline=11289416
limit=$((baseline + 1572864))

export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-/opt/android-ndk}"
export CARGO_TARGET_DIR="$PWD/target/library-size"
export RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
cargo ndk -t arm64-v8a -P 26 rustc --locked --release -p musicindex-ffi --lib --crate-type cdylib
library="$CARGO_TARGET_DIR/aarch64-linux-android/release/libmusicindex_ffi.so"
stripped="$CARGO_TARGET_DIR/libmusicindex_ffi.stripped.so"
strip=("$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin/llvm-strip)
"${strip[0]}" --strip-unneeded -o "$stripped" "$library"
size=$(wc -c < "$stripped")
rm "$stripped"

echo "The stripped Android arm64 library has $size bytes: $((size - baseline)) from the baseline, limit $limit."
if [ "$size" -gt "$limit" ]; then
    echo "scripts/check-library-size.sh: the library is above the limit. Make it smaller, or ask the orchestrator" \
        "session for a new limit before the commit." >&2
    exit 1
fi
