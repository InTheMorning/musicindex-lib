#!/usr/bin/env bash
# Measures the Android arm64 library without its symbol table, because the APK has the stripped library.
# Run it before each commit that changes the library, and give the size in the report of the commit.
# The baseline is the library of page info task 001. The limit is 1,572,864 bytes above it (orchestrator
# choice, 2026-12-27), because the code of musicindex ADR 0172 and ADR 0173 is new. Ask the
# orchestrator session before a commit goes above the limit.
# It needs cargo-ndk, the Rust target aarch64-linux-android and the NDK. ANDROID_NDK_HOME gives the NDK folder.
set -euo pipefail
cd "$(dirname "$0")/.."

baseline=10934360
limit=$((baseline + 1572864))

export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-/opt/android-ndk}"
export CARGO_TARGET_DIR="$PWD/target/library-size"
cargo ndk -t arm64-v8a -P 29 build --locked --release -p musicindex-ffi --lib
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
