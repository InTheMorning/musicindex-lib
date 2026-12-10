#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/../../../.." && pwd)"
rainbrook="${RAINBROOK_SOURCE:-$HOME/build/xcode/rainbrook}"
swift build --package-path "$rainbrook" --target RainbrookCore
out="$root/target/library-fixtures"
mkdir -p "$out"
swiftc -I "$rainbrook/.build/debug" \
    -I "$rainbrook/Vendor/musicindex-ffi/musicindex_ffiFFI.artifactbundle/include" \
    "$root/api/cases/library/make-fixtures/main.swift" \
    "$rainbrook/.build/debug/RainbrookCore.o" "$rainbrook/.build/debug/MusicIndexFFI.o" \
    -L "$rainbrook/Vendor/musicindex-ffi/musicindex_ffiFFI.artifactbundle/x86_64-unknown-linux-gnu" \
    -lmusicindex_ffi -lm -ldl -lpthread -o "$out/make-fixtures"
"$out/make-fixtures" "$root/api/cases/library"
