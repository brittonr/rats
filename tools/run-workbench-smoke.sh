#!/usr/bin/env bash
# Cross-surface Workbench receipt comparison and runtime smokes.
#
# `cargo xtask check workbench` owns the model receipt comparison. This script
# adds the runtime smokes that need a terminal, display, or browser host and
# writes one receipt per available surface. Missing surfaces are reported by
# name and never inferred.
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
CARGO_NET_OFFLINE=true cargo xtask check workbench

printf 'workbench: building terminal binary\n'
cargo build --offline -p rat-workbench --bin rat-workbench
TUI_BIN="$CARGO_TARGET_DIR/debug/rat-workbench"

printf 'workbench: terminal TestBackend smoke\n'
"$TUI_BIN" --smoke "$OUT/subwayrat-tui-test-backend.receipt"

if command -v script >/dev/null 2>&1; then
  printf 'workbench: Linux PTY smoke\n'
  script -qec "$TUI_BIN --pty-smoke --receipt $OUT/subwayrat-tui-pty.receipt" /dev/null >/dev/null
else
  printf 'workbench: Linux PTY cell MISSING (script(1) unavailable on PATH)\n'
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
  printf 'workbench: Iced X11/Wayland cells MISSING (WAYLAND_DISPLAY unset and no DISPLAY/xvfb-run)\n'
fi

printf 'workbench: Meteorite receipt is covered by the package test above.\n'
printf 'workbench: Pixel 9 Pro Fold cell MISSING (no attached adb device; ANDROID_HOME/ANDROID_NDK_HOME/JAVA_HOME unset).\n'
printf 'workbench: exact-Chromium Meteorite/Ratzilla/portal cells MISSING (no dx-built workbench bundle and no portal browser scenario harness).\n'
printf 'workbench: evidence directory %s\n' "$OUT"
ls -1 "$OUT"
