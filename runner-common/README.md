# Runner common

`musicindex-runner-common` gives shared settings and I/O for server runners.
musicindex ADR 0160 and ADR 0161 own the rules.

## Boundary

The `feed` feature adds the feed reader.
The cover runner uses this crate, and HitIt uses its file writer. Client bindings do not export it.
This server crate has the license `AGPL-3.0-only` with no app store permission.
musicindex ADR 0121 R-IO-1 does not apply to this server crate.

## Check

Run `cargo test -p musicindex-runner-common` from the repository root.
