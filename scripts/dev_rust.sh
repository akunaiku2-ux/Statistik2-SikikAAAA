#!/usr/bin/env bash
set -euo pipefail

mode="${1:-run}"
if [[ "$mode" != "run" && "$mode" != "--preflight" ]]; then
  echo "dev-rust: usage: dev_rust.sh [--preflight]" >&2
  exit 2
fi

package="${PACKAGE:-}"
test_filter="${TEST_FILTER:-}"
features="${FEATURES:-}"

if [[ ! -f rust-core/Cargo.toml ]]; then
  echo "dev-rust: rust-core/Cargo.toml is required; no tests were run." >&2
  exit 1
fi

if [[ "$mode" == "--preflight" ]]; then
  echo "dev-rust: workspace preflight passed"
  exit 0
fi

if [[ ! -f rust-core/Cargo.lock ]]; then
  echo "dev-rust: rust-core/Cargo.lock is absent; generating an ephemeral lockfile for this run."
  cargo generate-lockfile --manifest-path rust-core/Cargo.toml
fi

args=(--manifest-path rust-core/Cargo.toml --locked)
if [[ -n "$package" ]]; then
  args+=(--package "$package")
else
  args+=(--workspace)
fi
if [[ -n "$features" ]]; then
  args+=(--features "$features")
fi
if [[ -n "$test_filter" ]]; then
  args+=("$test_filter")
fi

printf 'dev-rust: cargo test'
printf ' %q' "${args[@]}"
printf '\n'
cargo test "${args[@]}"
