# Build information

`musicindex-build-info` gives Rust apps their version, revision and build time.
musicindex ADR 0083 owns the rules.
Research: `docs/plans/research-app-version-request.md` in `../musicindex`.

## App boundary

The app build script calls `build::emit`.
The app code calls `build_info!` and selects the version line or JSON form.
The app owns its build and its info route.

## Check

Run `cargo test -p musicindex-build-info` from the repository root.
