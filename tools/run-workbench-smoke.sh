#!/usr/bin/env bash
# Cross-surface Workbench receipt comparison and runtime smokes.
#
# This is the interim owner of `cargo xtask check workbench` until the xtask
# lane lands: it runs the same focused package tests and writes one receipt per
# available surface. Missing surfaces are reported by name and never inferred.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
OUT="${WORKBENCH_EVIDENCE_DIR:-$CARGO_TARGET_DIR/workbench-evidence}"
mkdir -p "$OUT"

if [[ -n "${RATS_TOOLCHAIN:-}" ]]; then
  export PATH="$RATS_TOOLCHAIN/bin:$PATH"
fi

printf 'workbench: model and cross-surface tests\n'
cargo test --offline -p rats-workbench -p rat-workbench -p iced-workbench -p met-workbench

printf 'workbench: building terminal binary\n'
cargo build --offline -p rat-workbench --bin rat-workbench
TUI_BIN="$CARGO_TARGET_DIR/debug/rat-workbench"

printf 'workbench: terminal TestBackend smoke\n'
"$TUI_BIN" --smoke "$OUT/subwayrat-tui-test-backend.receipt"

if command -v script >/dev/null 2>&1; then
  printf 'workbench: Linux PTY smoke\n'
  script -qec "$TUI_BIN --pty-smoke --receipt $OUT/subwayrat-tui-pty.receipt" /dev/null >/dev/null
else
  printf 'workbench: Linux PTY cell MISSING (script(1) unavailable)\n'
fi

printf 'workbench: building Iced binary\n'
cargo build --offline -p iced-workbench --bin iced-workbench
ICED_BIN="$CARGO_TARGET_DIR/debug/iced-workbench"

if [[ -n "${WAYLAND_DISPLAY:-}" ]]; then
  printf 'workbench: Iced Wayland smoke\n'
  timeout 120 "$ICED_BIN" --smoke "$OUT/iced-workbench-wayland.receipt"
elif command -v xvfb-run >/dev/null 2>&1; then
  printf 'workbench: Iced X11 smoke under Xvfb\n'
  xvfb-run -a timeout 120 "$ICED_BIN" --smoke "$OUT/iced-workbench-x11.receipt"
else
  printf 'workbench: Iced X11/Wayland cells MISSING (no display or xvfb-run)\n'
fi

printf 'workbench: Meteorite receipt is covered by the package test above.\n'
printf 'workbench: Pixel 9 Pro Fold cell MISSING (no Android SDK/NDK or device in this environment).\n'
printf 'workbench: exact-Chromium Meteorite/Ratzilla cells MISSING (no browser harness in this script yet).\n'
printf 'workbench: evidence directory %s\n' "$OUT"
ls -1 "$OUT"
