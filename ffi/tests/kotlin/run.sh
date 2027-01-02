#!/usr/bin/env bash
# Runs the case files of each subject of musicindex-ffi through its Kotlin binding
# on the JVM with JNA (musicindex ADR 0117 R-CORE-5 item 2). It needs cargo, curl,
# unzip, sha256sum and a JDK 17 or later. The files are the files of
# ffi/tests/swift/run.sh:
# value/ValueCases.kt runs value/cases/amounts.json,
# value/cases/percentages-cases.json and value/tests/short_address.json.
# search/SearchCases.kt runs
# search/cases/query-text-cases.json, search/cases/order-key-vectors.json and
# search/cases/library-match-cases.json. It also runs the saved filter and window group cases.
# publisher/PublisherCases.kt runs publisher/cases/publisher-cases.json.
# relay/RelayCases.kt runs the relay case files of relay/main.swift.
# stream/StreamCases.kt runs the five case files of stream/cases.
# nwc/NwcCases.kt runs nwc/cases/nwc-cases.json.
# `feed/FeedCases.kt` runs the tests in `feed/cases`.
# node/NodeCases.kt runs node/cases/node-cases.json.
# language/LanguageCases.kt runs language/cases/credit-roles-cases.json.
# api/ApiCases.kt runs the case files in api/cases.
#
# The script downloads the Kotlin compiler, JNA and org.json one time into
# target/ffi-kotlin-tools, and examines the SHA-256 of each file. The CI job
# ffi-kotlin sets KOTLIN_VERSION and JNA_VERSION. A different value stops the
# script. To change a version, change it here, with its checksum, and in the job.
set -euo pipefail

kotlin_version=2.5.0
kotlin_sha256=eed3e0c994d7588d27f74e80c5623a97118006d78ed2c5bb756af97903815a27
# Rainbrook for Android uses this JNA version.
jna_version=5.19.1
jna_sha256=4fb141dd8ef6b0585ffceea4bc49602fbc6312fa977e2c488794ea3e6aafecae
json_version=20260814
json_sha256=7dd2de1533e766e2b6c07d8194da85145ad313a167a4760050f5c9b6839604fe

fail() {
    echo "error: $*" >&2
    exit 1
}

[ "${KOTLIN_VERSION:-$kotlin_version}" = "$kotlin_version" ] || fail "KOTLIN_VERSION is $KOTLIN_VERSION, and \
ffi/tests/kotlin/run.sh pins $kotlin_version. Change the pin and its checksum in the script and in the CI job together."
[ "${JNA_VERSION:-$jna_version}" = "$jna_version" ] || fail "JNA_VERSION is $JNA_VERSION, and \
ffi/tests/kotlin/run.sh pins $jna_version. Change the pin and its checksum in the script and in the CI job together."

root="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$root"
tools="target/ffi-kotlin-tools"
out="target/ffi-kotlin"
rm -rf "$out"
mkdir -p "$tools" "$out"

# Downloads $1 to $2 when $2 is missing, then examines its SHA-256 ($3). curl
# tries again after a transient error, for example HTTP 429 from a rate limit,
# and obeys the Retry-After header of the server.
fetch() {
    if [ ! -f "$2" ]; then
        curl -fsSL --retry 5 --retry-max-time 300 -o "$2.part" "$1"
        mv "$2.part" "$2"
    fi
    echo "$3  $2" | sha256sum --check --quiet - || fail "$2 has a different SHA-256. Delete the file and run \
this script again. If the error stays, examine the download source."
}

fetch "https://github.com/JetBrains/kotlin/releases/download/v$kotlin_version/kotlin-compiler-$kotlin_version.zip" \
    "$tools/kotlin-compiler-$kotlin_version.zip" "$kotlin_sha256"
fetch "https://repo1.maven.org/maven2/net/java/dev/jna/jna/$jna_version/jna-$jna_version.jar" \
    "$tools/jna-$jna_version.jar" "$jna_sha256"
fetch "https://repo1.maven.org/maven2/org/json/json/$json_version/json-$json_version.jar" \
    "$tools/json-$json_version.jar" "$json_sha256"
kotlinc="$tools/kotlinc-$kotlin_version/bin/kotlinc"
if [ ! -x "$kotlinc" ]; then
    rm -rf "$tools/kotlinc-$kotlin_version" "$tools/unzip"
    unzip -q "$tools/kotlin-compiler-$kotlin_version.zip" -d "$tools/unzip"
    mv "$tools/unzip/kotlinc" "$tools/kotlinc-$kotlin_version"
    rm -rf "$tools/unzip"
fi
classpath="$tools/jna-$jna_version.jar:$tools/json-$json_version.jar"

cargo build --release -p musicindex-ffi --lib
cargo run --release -p musicindex-ffi --features bindgen --bin uniffi-bindgen -- \
    generate --library target/release/libmusicindex_ffi.so --language kotlin --no-format --out-dir "$out/gen"

# The kotlinc script sets a Java heap of 512 MB, which is too small for the generated
# binding. The compiler then stops with its own exit code 137 (OutOfMemoryError).
JAVA_OPTS="-Xms128M -Xmx2G" "$kotlinc" -jvm-target 17 -include-runtime -cp "$classpath" -d "$out/cases.jar" \
    "$out/gen/uniffi/musicindex_ffi/musicindex_ffi.kt" \
    ffi/tests/kotlin/value/ValueCases.kt ffi/tests/kotlin/search/SearchCases.kt \
    ffi/tests/kotlin/publisher/PublisherCases.kt ffi/tests/kotlin/relay/RelayCases.kt \
    ffi/tests/kotlin/stream/StreamCases.kt ffi/tests/kotlin/nwc/NwcCases.kt \
    ffi/tests/kotlin/feed/FeedCases.kt ffi/tests/kotlin/node/NodeCases.kt \
    ffi/tests/kotlin/language/LanguageCases.kt \
    ffi/tests/kotlin/ListMenuJSON.kt ffi/tests/kotlin/api/ApiCases.kt \
    ffi/tests/kotlin/library/LibraryCases.kt ffi/tests/kotlin/player/PlayerCases.kt \
    ffi/tests/kotlin/boost/BoostCases.kt ffi/tests/kotlin/download/DownloadCases.kt \
    ffi/tests/kotlin/push/PushCases.kt \
    ffi/tests/kotlin/pushregistration/PushRegistrationCases.kt ffi/tests/kotlin/moodbar/MoodbarCases.kt

# JNA finds libmusicindex_ffi.so in jna.library.path.
run() {
    java -Djna.library.path=target/release -cp "$out/cases.jar:$classpath" "$@"
}
run musicindex.ffi.kotlin.value.ValueCasesKt value/cases/amounts.json value/tests/short_address.json \
    value/cases/percentages-cases.json
run musicindex.ffi.kotlin.search.SearchCasesKt search/cases/query-text-cases.json search/cases/order-key-vectors.json \
    search/cases/library-match-cases.json search/cases/saved-filter-cases.json search/cases/window-groups-cases.json
run musicindex.ffi.kotlin.publisher.PublisherCasesKt publisher/cases/publisher-cases.json
run musicindex.ffi.kotlin.relay.RelayCasesKt relay-client/cases
run musicindex.ffi.kotlin.stream.StreamCasesKt stream/cases
run musicindex.ffi.kotlin.nwc.NwcCasesKt nwc/cases/nwc-cases.json
run musicindex.ffi.kotlin.feed.FeedCasesKt feed/cases/private-feed-cases.json feed/cases/media-source-cases.json \
    feed/cases/cover-address-cases.json
run musicindex.ffi.kotlin.node.NodeCasesKt node/cases/node-cases.json
run musicindex.ffi.kotlin.language.LanguageCasesKt language/cases/credit-roles-cases.json
run musicindex.ffi.kotlin.api.ApiCasesKt api/cases/search-list-cases.json \
    api/cases/node-options-cases.json api/cases/recent-feeds-cases.json api/cases/artist-names-cases.json \
    api/cases/live-tab-cases.json api/cases/station-cases.json api/cases/feed-page-cases.json api/cases/information-cases.json \
    api/cases/page-actions-cases.json api/cases/page-header-cases.json api/cases/artist-browse-cases.json \
    api/cases/recent-tracks-cases.json api/cases/letter-rail-cases.json api/cases/pill-cases.json \
    api/cases/start-time-cases.json \
    api/cases/playlists-cases.json api/cases/private-feed-cases.json api/cases/artwork-cases.json \
    api/cases/phone-lists-cases.json api/cases/list-filter-cases.json

run musicindex.ffi.kotlin.library.LibraryCasesKt api/cases/library-cases.json

run musicindex.ffi.kotlin.player.PlayerCasesKt api/cases/player

run musicindex.ffi.kotlin.boost.BoostCasesKt api/cases/boost

run musicindex.ffi.kotlin.download.DownloadCasesKt api/cases/download

run musicindex.ffi.kotlin.push.PushCasesKt api/cases/push-cases.json
run musicindex.ffi.kotlin.pushregistration.PushRegistrationCasesKt api/cases/push-registration-cases.json
run musicindex.ffi.kotlin.moodbar.MoodbarCasesKt moodbar/cases/moodbar-cases.json
