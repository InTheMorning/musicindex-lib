#!/usr/bin/env bash
# Builds musicindex-wasm for wasm32-unknown-unknown and generates its
# JavaScript binding in target/wasm-js (musicindex ADR 0117 R-CORE-3 item 2).
# It needs the wasm32-unknown-unknown target and wasm-bindgen-cli 0.2.129, the
# version of the wasm-bindgen crate in wasm/Cargo.toml. Set CARGO_TOOLCHAIN,
# for example to +1.99.1, when the target is in a different toolchain.
# wasm/tests/value_cases.test.mjs and wasm/tests/search_cases.test.mjs then
# run the case files on this output.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
cargo ${CARGO_TOOLCHAIN:-} build --release -p musicindex-wasm --target wasm32-unknown-unknown
rm -rf target/wasm-js
wasm-bindgen --target web --out-dir target/wasm-js \
    target/wasm32-unknown-unknown/release/musicindex_wasm.wasm
# Node.js reads the generated .js file as an ES module only with this file.
printf '{"type":"module"}\n' > target/wasm-js/package.json
if command -v wasm-opt >/dev/null; then
    wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int \
        target/wasm-js/musicindex_wasm_bg.wasm -o target/wasm-js/musicindex_wasm_bg.wasm
fi
wc -c target/wasm-js/musicindex_wasm_bg.wasm
