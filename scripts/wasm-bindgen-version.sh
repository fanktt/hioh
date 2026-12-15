#!/usr/bin/env bash
# Print the wasm-bindgen crate version locked in Cargo.lock.
#
# wasm-pack runs with `--mode no-install`, so the installed wasm-bindgen-cli
# must match this version exactly. CI, the Pages build, verify.sh, and the agent
# setup all read the version from here instead of pinning it separately, so a
# Dependabot bump of wasm-bindgen in Cargo.lock needs no follow-up edits.
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
LOCKFILE="${1:-$ROOT_DIR/Cargo.lock}"

[[ -f "$LOCKFILE" ]] || {
  printf 'wasm-bindgen-version: %s not found\n' "$LOCKFILE" >&2
  exit 1
}

versions="$(
  awk '
    /^\[\[package\]\]$/ { name = ""; next }
    /^name = / { name = $3; gsub(/"/, "", name); next }
    /^version = / && name == "wasm-bindgen" { version = $3; gsub(/"/, "", version); print version }
  ' "$LOCKFILE" | sort -u
)"

count="$(printf '%s' "$versions" | grep -c . || true)"
if [[ "$count" -ne 1 ]]; then
  printf 'wasm-bindgen-version: expected exactly one wasm-bindgen version in %s, found %s: %s\n' \
    "$LOCKFILE" "$count" "$(printf '%s' "$versions" | tr '\n' ' ')" >&2
  exit 1
fi

[[ "$versions" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
  printf 'wasm-bindgen-version: unexpected version string %q\n' "$versions" >&2
  exit 1
}

printf '%s\n' "$versions"
