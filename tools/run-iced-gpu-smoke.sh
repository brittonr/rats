#!/usr/bin/env bash
# Bounded windowed GPU smoke for the opt-in `iced-splat` shader widget (#31).
#
# Runs `iced-showcase --gpu-smoke` in the session named by WAYLAND_DISPLAY (Linux Wayland)
# or DISPLAY (X11), drives the two required resizes from outside the client, validates the
# receipt, and requires a passing receipt. The run mounts the 1M-Gaussian fixture, orbits,
# zooms, resizes the window twice, executes a fresh-device device-loss drill on the same
# adapter, and samples the windowed redraw cadence. Nothing is compared byte-for-byte: frame
# intervals are measured, so the checked receipt is a validated record of one host run, not a
# reproducible byte artifact.
#
# Resizes: a Wayland client cannot set its own `xdg_toplevel` size, so the script follows the
# run's stage trace and asks the compositor instead. Under niri the window is moved to the
# floating layout and resized with `niri msg action set-window-width/height`; an X11 window is
# resized with `xdotool windowsize`. The driver is selected automatically when niri's IPC is
# reachable or xdotool is installed; set ICED_GPU_SMOKE_DRIVER=none to run without one, and
# ICED_GPU_SMOKE_NIRI / ICED_GPU_SMOKE_XDOTOOL to name a binary that is not on PATH.
#
# Prerequisites:
# - a release binary built with `cargo build --release -p iced-showcase --features splat-gpu`;
# - ICED_SMOKE_LIBRARY_PATH containing 64-bit libwayland-client and libxkbcommon (Wayland) or
#   libX11, libxcb, libXext, libXrender, libXcursor, libXrandr, libXinerama, libXxf86vm,
#   libXdmcp, and libXi (X11), plus a Vulkan loader and the host's ICD;
# - jq, and niri (Wayland) or xdotool (X11) when external resizes are expected.
#
# Usage: tools/run-iced-gpu-smoke.sh [BINARY [RECEIPT]]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BINARY="${1:-$ROOT/target/release/iced-showcase}"
RECEIPT="${2:-$ROOT/target/iced-gpu-smoke-receipt.json}"
TIMEOUT_SECONDS="${ICED_NATIVE_SMOKE_TIMEOUT_SECONDS:-90}"
WINDOW_TITLE="Rats Iced"
RESIZE_SMALL_WIDTH=700
RESIZE_SMALL_HEIGHT=520
RESIZE_BACK_WIDTH=900
RESIZE_BACK_HEIGHT=650

if ! command -v timeout >/dev/null 2>&1; then
  echo "iced gpu smoke prerequisite missing: timeout" >&2
  exit 65
fi
if ! command -v jq >/dev/null 2>&1; then
  echo "iced gpu smoke prerequisite missing: jq" >&2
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

if [[ -n "${WAYLAND_DISPLAY:-}" ]]; then
  backend=wayland
  unset DISPLAY
else
  backend=x11
  unset WAYLAND_DISPLAY
fi

driver="${ICED_GPU_SMOKE_DRIVER:-auto}"
niri="${ICED_GPU_SMOKE_NIRI:-}"
xdotool="${ICED_GPU_SMOKE_XDOTOOL:-}"
if [[ "$driver" == "auto" ]]; then
  case "$backend" in
    wayland)
      if [[ -z "$niri" ]]; then
        niri="$(command -v niri || true)"
      fi
      if [[ -n "$niri" ]] && "$niri" msg version >/dev/null 2>&1; then
        driver=niri
      else
        driver=none
      fi
      ;;
    x11)
      if [[ -z "$xdotool" ]]; then
        xdotool="$(command -v xdotool || true)"
      fi
      if [[ -n "$xdotool" ]]; then
        driver=xdotool
      else
        driver=none
      fi
      ;;
  esac
fi
if [[ "$driver" == "niri" && -z "$niri" ]]; then
  niri="$(command -v niri || true)"
fi
if [[ "$driver" == "xdotool" && -z "$xdotool" ]]; then
  xdotool="$(command -v xdotool || true)"
fi
if [[ "$driver" == "niri" && -z "$niri" ]]; then
  echo "iced gpu smoke needs niri for the Wayland resize driver" >&2
  exit 65
fi
if [[ "$driver" == "xdotool" && -z "$xdotool" ]]; then
  echo "iced gpu smoke needs xdotool for the X11 resize driver" >&2
  exit 65
fi

export LD_LIBRARY_PATH="${ICED_SMOKE_LIBRARY_PATH}${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export ICED_BACKEND=wgpu
export ICED_PRESENT_MODE="${ICED_PRESENT_MODE:-mailbox}"
export RATS_GPU_SMOKE_TRACE=1

TRACE="$(mktemp "${TMPDIR:-/tmp}/iced-gpu-smoke.XXXXXX.log")"
trap 'rm -f "$TRACE"' EXIT

find_window() {
  case "$backend" in
    wayland)
      "$niri" msg --json windows 2>/dev/null |
        jq -r --arg title "$WINDOW_TITLE" '.[] | select(.title == $title) | .id' |
        head -1
      ;;
    x11)
      "$xdotool" search --name "^${WINDOW_TITLE}$" 2>/dev/null | head -1
      ;;
  esac
}

resize_window() {
  local width="$1"
  local height="$2"
  case "$driver" in
    niri)
      "$niri" msg action set-window-width --id "$window_id" "$width" >/dev/null 2>&1 || true
      "$niri" msg action set-window-height --id "$window_id" "$height" >/dev/null 2>&1 || true
      ;;
    xdotool)
      "$xdotool" windowsize "$window_id" "$width" "$height" >/dev/null 2>&1 || true
      ;;
    none) : ;;
  esac
}

mkdir -p "$(dirname "$RECEIPT")"
rm -f "$RECEIPT"
timeout "${TIMEOUT_SECONDS}s" "$BINARY" --gpu-smoke --receipt "$RECEIPT" >"$TRACE" 2>&1 &
app_pid=$!

window_id=""
small_sent=0
back_sent=0
deadline=$((SECONDS + TIMEOUT_SECONDS))
while :; do
  state="$(ps -o stat= -p "$app_pid" 2>/dev/null || true)"
  if [[ -z "$state" || "$state" == Z* ]]; then
    break
  fi
  if [[ -z "$window_id" ]]; then
    window_id="$(find_window || true)"
    if [[ -n "$window_id" && "$driver" == "niri" ]]; then
      "$niri" msg action move-window-to-floating --id "$window_id" >/dev/null 2>&1 || true
    fi
  fi
  if [[ -n "$window_id" ]]; then
    if [[ "$small_sent" == 0 ]] && grep -q 'stage=ResizeSmall' "$TRACE"; then
      small_sent=1
      resize_window "$RESIZE_SMALL_WIDTH" "$RESIZE_SMALL_HEIGHT"
    fi
    if [[ "$back_sent" == 0 ]] && grep -q 'stage=ResizeBack' "$TRACE"; then
      back_sent=1
      resize_window "$RESIZE_BACK_WIDTH" "$RESIZE_BACK_HEIGHT"
    fi
  fi
  if ((SECONDS >= deadline)); then
    kill "$app_pid" 2>/dev/null || true
    break
  fi
  sleep 0.02
done

app_rc=0
wait "$app_pid" || app_rc=$?
if ((app_rc != 0)); then
  echo "iced gpu smoke exited with status $app_rc:" >&2
  tail -5 "$TRACE" >&2 || true
fi

"$BINARY" --validate-gpu-receipt "$RECEIPT"

status="$(jq -r '.status' "$RECEIPT")"
if [[ "$status" != "pass" ]]; then
  echo "iced gpu smoke did not pass: $(jq -c '{stage,diagnostic,observed_sizes}' "$RECEIPT")" >&2
  if [[ "$driver" == "none" ]]; then
    echo "no external resize driver: a Wayland client cannot set its own surface size" >&2
  fi
  exit 65
fi

echo "iced gpu smoke passed (resize driver: $driver): $(jq -c '{window_backend,present_mode,graphics,draws,frame_intervals}' "$RECEIPT")"
