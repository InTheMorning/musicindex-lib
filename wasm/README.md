# musicindex-wasm

`musicindex-wasm` gives a JavaScript binding for a web player.
musicindex ADR 0117 owns the binding rules. The subject crates own the behavior.
The binding does not export the API client or publisher subject.
Research: `research_notes/client-apps/shared-client-core.md` in `../musicindex-research`.

## Test

Run these commands from the workspace root:

```sh
wasm/tests/run.sh
node --test wasm/tests/value_cases.test.mjs wasm/tests/search_cases.test.mjs
```

The build needs the `wasm32-unknown-unknown` target and the `wasm-bindgen-cli` version in `wasm/Cargo.toml`.
The tests need Node.js 22. The script writes the binding in `target/wasm-js`.
