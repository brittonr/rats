#!/usr/bin/env bash
# Bounded Wayland native smoke for the Iced showcase.
#
# Runs `iced-showcase --smoke` against the compositor named by WAYLAND_DISPLAY (relative to
# XDG_RUNTIME_DIR, or an absolute socket path), with DISPLAY unset so the X11 path cannot be
# taken. The run opens one 900x650 window, draws a frame, applies one interaction, draws
# again, and exits. It then validates the receipt and compares it with the checked receipt.
#
# This script does not start a compositor. A headless runner starts one first, for example
# `weston --backend=headless --socket=iced-smoke`, and exports WAYLAND_DISPLAY and
# XDG_RUNTIME_DIR. Run on a desktop session, the window is visible for about a second.
#
# Runtime libraries (libwayland-client, libxkbcommon) are opened with dlopen. Set
# ICED_SMOKE_LIBRARY_PATH to their directories, or let the script resolve them through Nix, or
# rely on the system loader path.
#
# Usage: tools/run-iced-wayland-smoke.sh [BINARY [RECEIPT]]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BINARY="${1:-$ROOT/target/debug/iced-showcase}"
RECEIPT="${2:-$ROOT/target/iced-native-smoke-wayland-receipt.json}"
CHECKED_RECEIPT="$ROOT/docs/generated/iced/native-smoke-wayland-receipt.json"
TIMEOUT_SECONDS="${ICED_NATIVE_SMOKE_TIMEOUT_SECONDS:-45}"

if ! command -v timeout >/dev/null 2>&1; then
  echo "iced wayland smoke prerequisite missing: timeout" >&2
  exit 65
fi
if [[ ! -x "$BINARY" ]]; then
  echo "iced wayland smoke binary missing: $BINARY" >&2
  exit 65
fi
if [[ -z "${WAYLAND_DISPLAY:-}" ]]; then
  echo "iced wayland smoke needs a compositor: WAYLAND_DISPLAY is not set" >&2
  exit 65
fi
socket="$WAYLAND_DISPLAY"
if [[ "$socket" != /* ]]; then
  socket="${XDG_RUNTIME_DIR:-}/$socket"
fi
if [[ ! -S "$socket" ]]; then
  echo "iced wayland smoke found no compositor socket at $socket" >&2
  exit 65
fi

library_path="${ICED_SMOKE_LIBRARY_PATH:-}"
if [[ -z "$library_path" ]] && command -v nix >/dev/null 2>&1; then
  library_paths=()
  for package in wayland libxkbcommon; do
    while IFS= read -r output; do
      if [[ -d "$output/lib" ]]; then
        library_paths+=("$output/lib")
      fi
    done < <(nix build --no-link --print-out-paths "nixpkgs#$package")
  done
  if [[ "${#library_paths[@]}" -gt 0 ]]; then
    library_path="$(IFS=:; echo "${library_paths[*]}")"
  fi
fi
if [[ -n "${LD_LIBRARY_PATH:-}" ]]; then
  library_path="${library_path:+$library_path:}$LD_LIBRARY_PATH"
fi

mkdir -p "$(dirname "$RECEIPT")"
rm -f "$RECEIPT"
env -u DISPLAY \
  LD_LIBRARY_PATH="$library_path" \
  timeout "${TIMEOUT_SECONDS}s" \
  "$BINARY" --smoke --receipt "$RECEIPT"
"$BINARY" --validate-receipt "$RECEIPT"

if [[ ! -f "$CHECKED_RECEIPT" ]]; then
  echo "checked Iced wayland receipt missing: $CHECKED_RECEIPT" >&2
  exit 65
fi
if ! cmp -s "$RECEIPT" "$CHECKED_RECEIPT"; then
  echo "Iced wayland receipt drifted from $CHECKED_RECEIPT" >&2
  diff -u "$CHECKED_RECEIPT" "$RECEIPT" || true
  exit 65
fi

echo "iced wayland smoke passed: backend=tiny-skia+wayland+winit receipt=$RECEIPT"
