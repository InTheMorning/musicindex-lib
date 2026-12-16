#!/usr/bin/env bash
# Checks each crate that declares rust-version 1.93 with Rust 1.93.1.
# Studio has the minimum Rust 1.93 (docs/plans/search-move-phase-plan.md).
# rust-toolchain.toml and the CI build use a newer version, so this script
# proves the declared minimum. It needs rustup, the 1.93.1 toolchain and jq.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
minimum="1.93"
toolchain="1.93.1"

packages="$(cargo metadata --no-deps --format-version 1 --locked |
  jq -r --arg v "$minimum" '.packages[] | select(.rust_version == $v) | .name')"
if [ -z "$packages" ]; then
  echo "No crate declares rust-version $minimum." >&2
  exit 1
fi

failed=""
for package in $packages; do
  echo "== cargo +$toolchain check -p $package --all-targets"
  if ! cargo "+$toolchain" check -p "$package" --all-targets --locked; then
    failed="$failed $package"
  fi
done

if [ -n "$failed" ]; then
  cat >&2 <<EOF
These crates declare rust-version $minimum but do not build with Rust $toolchain:$failed
docs/plans/search-move-phase-plan.md keeps the minimum $minimum for Studio.
Fix: correct the code so that it builds with $toolchain, or raise rust-version
together with a change of the plan and of the Studio minimum.
EOF
  exit 1
fi
echo "Each crate with rust-version $minimum builds with Rust $toolchain."
