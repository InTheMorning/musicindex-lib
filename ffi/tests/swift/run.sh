#!/usr/bin/env bash
# Runs the case files of each subject of musicindex-ffi through its Swift binding
# on Linux (musicindex ADR 0117 R-CORE-5 item 2). It needs cargo and swiftc.
# value/main.swift runs value/cases/amounts.json,
# value/cases/percentages-cases.json and value/tests/short_address.json.
# search/main.swift runs
# search/cases/query-text-cases.json, search/cases/order-key-vectors.json and
# search/cases/library-match-cases.json. It also runs the saved filter and window group cases.
# publisher/main.swift runs publisher/cases/publisher-cases.json.
# relay/main.swift runs the ten case files of relay-client/cases that the binding
# exposes. The SSE and Engine.IO case files run only in the Rust test.
# stream/main.swift runs the five case files of stream/cases.
# nwc/main.swift runs nwc/cases/nwc-cases.json.
# `feed/main.swift` runs the tests in `feed/cases`.
# node/main.swift runs node/cases/node-cases.json.
# language/main.swift runs language/cases/credit-roles-cases.json.
# api/main.swift runs the case files in api/cases.
set -euo pipefail

root="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$root"
out="target/ffi-swift"
rm -rf "$out"
mkdir -p "$out/include"

cargo build --release -p musicindex-ffi --lib
cargo run --release -p musicindex-ffi --features bindgen --bin uniffi-bindgen -- \
    generate --library target/release/libmusicindex_ffi.so --language swift --out-dir "$out/gen"

# The generated module map uses "Darwin", and Linux has no such module. This
# map has no "use" line.
cp "$out/gen/musicindex_ffiFFI.h" "$out/include/"
cat > "$out/include/module.modulemap" <<'MAP'
module musicindex_ffiFFI {
    header "musicindex_ffiFFI.h"
    export *
}
MAP

# The runners use one copy of the generated binding.
swiftc -swift-version 6 -O -parse-as-library -emit-module -emit-object \
    -module-cache-path "$out/module-cache" -I "$out/include" \
    -module-name MusicindexFFIBindings -emit-module-path "$out/MusicindexFFIBindings.swiftmodule" \
    "$out/gen/musicindex_ffi.swift" -o "$out/bindings.o"

for subject in value search publisher relay stream nwc feed node language api library player boost download push push_registration moodbar; do
    {
        printf 'import MusicindexFFIBindings\n'
        case "$subject" in
            api|player) cat ffi/tests/swift/ListMenuJSON.swift ;;
        esac
        cat "ffi/tests/swift/$subject/main.swift"
        case "$subject" in
            api|library) cat ffi/tests/swift/RowLineJSON.swift ;;
        esac
    } > "$out/$subject.swift"
    swiftc -swift-version 6 -O -module-cache-path "$out/module-cache" -I "$out/include" -I "$out" \
        "$out/$subject.swift" "$out/bindings.o" \
        target/release/libmusicindex_ffi.a -lm -ldl -lpthread \
        -module-name "${subject^}Cases" -o "$out/$subject-cases"
done
"$out/value-cases" value/cases/amounts.json value/tests/short_address.json value/cases/percentages-cases.json
"$out/search-cases" search/cases/query-text-cases.json search/cases/order-key-vectors.json \
    search/cases/library-match-cases.json search/cases/saved-filter-cases.json search/cases/window-groups-cases.json
"$out/publisher-cases" publisher/cases/publisher-cases.json
"$out/relay-cases" relay-client/cases
"$out/stream-cases" stream/cases
"$out/nwc-cases" nwc/cases/nwc-cases.json
"$out/feed-cases" feed/cases/private-feed-cases.json feed/cases/media-source-cases.json \
    feed/cases/cover-address-cases.json
"$out/node-cases" node/cases/node-cases.json
"$out/language-cases" language/cases/credit-roles-cases.json
"$out/api-cases" api/cases/search-list-cases.json \
    api/cases/node-options-cases.json api/cases/recent-feeds-cases.json api/cases/artist-names-cases.json \
    api/cases/live-tab-cases.json api/cases/station-cases.json api/cases/feed-page-cases.json api/cases/information-cases.json \
    api/cases/page-actions-cases.json api/cases/page-header-cases.json api/cases/artist-browse-cases.json \
    api/cases/recent-tracks-cases.json api/cases/letter-rail-cases.json api/cases/pill-cases.json \
    api/cases/start-time-cases.json \
    api/cases/playlists-cases.json api/cases/private-feed-cases.json api/cases/artwork-cases.json \
    api/cases/phone-lists-cases.json api/cases/list-filter-cases.json

"$out/library-cases" api/cases/library-cases.json

"$out/player-cases" api/cases/player

"$out/boost-cases" api/cases/boost

"$out/download-cases" api/cases/download

"$out/push-cases" api/cases/push-cases.json
"$out/push_registration-cases" api/cases/push-registration-cases.json
"$out/moodbar-cases" moodbar/cases/moodbar-cases.json
