#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
WEB_DIR="$ROOT_DIR/web"
WASM_TARGET="wasm32-unknown-unknown"
WASM_PACK_VERSION="0.15.0"
WASM_BINDGEN_VERSION="0.2.127"
PNPM_VERSION="11.5.0"
HIOH_BASE_PATH="${HIOH_BASE_PATH:-/hioh/}"

fail() {
  printf 'Verification failed: %s\n' "$*" >&2
  exit 1
}

require_command() {
  command -v "$1" >/dev/null 2>&1 || fail "required command '$1' is not installed"
}

require_version() {
  local command_name="$1"
  local expected="$2"
  local actual

  actual="$("$command_name" --version)"
  [[ "$actual" == "$expected" ]] || fail "$command_name must report '$expected' (found '$actual')"
}

run_step() {
  printf '\n==> %s\n' "$*"
  "$@"
}

cd "$ROOT_DIR"

require_command cargo
require_command git
require_command rustup
require_command node
require_command pnpm
require_command wasm-pack
require_command wasm-bindgen

require_version wasm-pack "wasm-pack $WASM_PACK_VERSION"
require_version wasm-bindgen "wasm-bindgen $WASM_BINDGEN_VERSION"
require_version pnpm "$PNPM_VERSION"

rustup target list --installed | grep --fixed-strings --line-regexp --quiet "$WASM_TARGET" \
  || fail "Rust target '$WASM_TARGET' is not installed; run 'rustup target add $WASM_TARGET'"

HIOH_BUILD_ID="${HIOH_BUILD_ID:-$(git rev-parse --short=12 HEAD)}"

run_step pnpm --dir "$WEB_DIR" install --frozen-lockfile
run_step cargo fmt --check
run_step env RUST_TEST_THREADS=1 cargo test --workspace
run_step cargo clippy --workspace --all-targets -- -D warnings
run_step cargo build --release --workspace
run_step cargo test -p hioh-core --target "$WASM_TARGET" --no-run
run_step cargo test -p hioh-web --target "$WASM_TARGET" --no-run
run_step env CI=1 HIOH_BASE_PATH="$HIOH_BASE_PATH" HIOH_BUILD_ID="$HIOH_BUILD_ID" \
  pnpm --dir "$WEB_DIR" test:e2e

printf '\nVerification passed for base path %s.\n' "$HIOH_BASE_PATH"
