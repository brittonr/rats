#!/usr/bin/env bash
# Bounded windowed GPU smoke for the opt-in `iced-splat` shader widget (#31).
#
# Runs `iced-showcase --gpu-smoke` in the session named by WAYLAND_DISPLAY (Linux Wayland)
# or DISPLAY (X11), validates the receipt, and requires a passing receipt. The run mounts the
# 1M-Gaussian fixture, orbits, zooms, resizes the window twice, executes a fresh-device
# device-loss drill on the same adapter, and samples the windowed redraw cadence. Nothing is
# compared byte-for-byte: frame intervals are measured, so the checked receipt is a validated
# record of one host run, not a reproducible byte artifact.
#
# Prerequisites:
# - a release binary built with `cargo build --release -p iced-showcase --features splat-gpu`;
# - ICED_SMOKE_LIBRARY_PATH containing 64-bit libwayland-client and libxkbcommon (Wayland) or
#   libX11, libxcb, libXext, libXrender, libXcursor, libXrandr, libXinerama, libXxf86vm,
#   libXdmcp, and libXi (X11), plus a Vulkan loader and the host's ICD.
# - On a tiling compositor, the window must be in the floating layout so the compositor honors
#   client resize requests. The checked run moved its own window to the floating layer with
#   `niri msg action move-window-to-floating --id <id>` while it was open.
#
# Usage: tools/run-iced-gpu-smoke.sh [BINARY [RECEIPT]]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BINARY="${1:-$ROOT/target/release/iced-showcase}"
RECEIPT="${2:-$ROOT/target/iced-gpu-smoke-receipt.json}"
TIMEOUT_SECONDS="${ICED_NATIVE_SMOKE_TIMEOUT_SECONDS:-90}"

if ! command -v timeout >/dev/null 2>&1; then
  echo "iced gpu smoke prerequisite missing: timeout" >&2
  exit 65
fi
if [[ ! -x "$BINARY" ]]; then
  echo "iced gpu smoke binary missing: $BINARY (build with --features splat-gpu)" >&2
  exit 65
fi
if [[ -z "${ICED_SMOKE_LIBRARY_PATH:-}" ]]; then
  echo "iced gpu smoke needs ICED_SMOKE_LIBRARY_PATH with 64-bit X11 or Wayland and Vulkan libraries" >&2
  exit 65
fi
if [[ -z "${WAYLAND_DISPLAY:-}" && -z "${DISPLAY:-}" ]]; then
  echo "iced gpu smoke needs WAYLAND_DISPLAY or DISPLAY" >&2
  exit 65
fi
if [[ -z "${VK_ICD_FILENAMES:-}" && -z "${VK_DRIVER_FILES:-}" ]]; then
  echo "iced gpu smoke needs VK_ICD_FILENAMES (or VK_DRIVER_FILES) naming the Vulkan ICD" >&2
  exit 65
fi

export LD_LIBRARY_PATH="${ICED_SMOKE_LIBRARY_PATH}${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export ICED_BACKEND=wgpu
export ICED_PRESENT_MODE="${ICED_PRESENT_MODE:-mailbox}"

mkdir -p "$(dirname "$RECEIPT")"
rm -f "$RECEIPT"
timeout "${TIMEOUT_SECONDS}s" "$BINARY" --gpu-smoke --receipt "$RECEIPT"
"$BINARY" --validate-gpu-receipt "$RECEIPT"

status="$(sed -n 's/.*"status": "\([a-z]*\)".*/\1/p' "$RECEIPT" | head -1)"
if [[ "$status" != "pass" ]]; then
  echo "iced gpu smoke did not pass: $(jq -c '{stage,diagnostic}' "$RECEIPT" 2>/dev/null || echo "$RECEIPT")" >&2
  exit 65
fi

echo "iced gpu smoke passed: $(jq -c '{window_backend,present_mode,graphics,draws,frame_intervals}' "$RECEIPT")"
