#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/../../../.." && pwd)"
rainbrook="${RAINBROOK_SOURCE:-$HOME/build/xcode/rainbrook}"
out="$root/target/library-fixtures"
if [ "${1:-}" = "--downloads-only" ]; then
    mkdir -p "$out"
    git -C "$rainbrook" show 530cfdb:Rainbrook/Core/DownloadQueue.swift > "$out/DownloadQueue.swift"
    # The fixture does not call the Library convenience initializer.
    python3 - "$out/DownloadQueue.swift" <<'PYTHON'
from pathlib import Path
import sys
path = Path(sys.argv[1])
source = path.read_text()
initializer = """    public init(track: LibraryTrack) {
        self.init(feedGuid: track.feedGuid, trackGuid: track.trackGuid, audioURL: track.audioURL)
    }
"""
assert source.count(initializer) == 1
path.write_text(source.replace(initializer, ""))
PYTHON
    swiftc -D DOWNLOAD_FIXTURES "$out/DownloadQueue.swift" \
        "$root/api/cases/library/make-fixtures/main.swift" -o "$out/make-download-fixtures"
    "$out/make-download-fixtures" "$root/api/cases/download" --downloads-only
    exit 0
fi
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
