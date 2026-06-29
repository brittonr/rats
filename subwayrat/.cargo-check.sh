#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
TARGET_ROOT="$ROOT/target/subwayrat-cargo-check"
TMP_ROOT="$TARGET_ROOT/tmp"

mkdir -p "$TARGET_ROOT" "$TMP_ROOT"
cd "$ROOT"
export TMPDIR="$TMP_ROOT"
exec nix develop "$ROOT/ratcore" -c env \
  CARGO_TARGET_DIR="$TARGET_ROOT" \
  RUSTC_WRAPPER= \
  RUSTC_WORKSPACE_WRAPPER= \
  cargo "$@"
