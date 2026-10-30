#!/usr/bin/env bash
# Bounded X11 native smoke for the Iced showcase.
#
# Starts an isolated Xvfb display, runs `iced-showcase --smoke` against it with
# WAYLAND_DISPLAY unset so the Wayland path cannot be taken, validates the receipt, and
# compares it with the checked X11 receipt.
#
# Xvfb comes from ICED_SMOKE_XVFB, else Nix (nixpkgs#xorg-server) when Nix is installed, else
# `Xvfb` on PATH. The X11 runtime libraries are opened with dlopen. Set ICED_SMOKE_LIBRARY_PATH
# to their directories, or let the script resolve them through Nix, or rely on the system
# loader path.
#
# Usage: tools/run-iced-native-smoke.sh [BINARY [RECEIPT]]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BINARY="${1:-$ROOT/target/debug/iced-showcase}"
RECEIPT="${2:-$ROOT/target/iced-native-smoke-x11-receipt.json}"
CHECKED_RECEIPT="$ROOT/docs/generated/iced/native-smoke-x11-receipt.json"
TIMEOUT_SECONDS="${ICED_NATIVE_SMOKE_TIMEOUT_SECONDS:-45}"

if ! command -v timeout >/dev/null 2>&1; then
  echo "iced native smoke prerequisite missing: timeout" >&2
  exit 65
fi
if [[ ! -x "$BINARY" ]]; then
  echo "iced native smoke binary missing: $BINARY" >&2
  exit 65
fi

have_nix=0
if command -v nix >/dev/null 2>&1; then
  have_nix=1
fi

nix_outputs() {
  nix build --no-link --print-out-paths "$@"
}

xvfb="${ICED_SMOKE_XVFB:-}"
if [[ -z "$xvfb" && "$have_nix" -eq 1 ]]; then
  while IFS= read -r output; do
    if [[ -x "$output/bin/Xvfb" ]]; then
      xvfb="$output/bin/Xvfb"
      break
    fi
  done < <(nix_outputs nixpkgs#xorg-server)
fi
if [[ -z "$xvfb" ]]; then
  xvfb="$(command -v Xvfb || true)"
fi
if [[ -z "$xvfb" ]]; then
  echo "iced native smoke could not resolve Xvfb" >&2
  exit 65
fi

ld_library_path="${ICED_SMOKE_LIBRARY_PATH:-}"
if [[ -z "$ld_library_path" && "$have_nix" -eq 1 ]]; then
  library_paths=()
  for package in libx11 libxcursor libxi libxkbcommon libxrandr; do
    while IFS= read -r output; do
      if [[ -d "$output/lib" ]]; then
        library_paths+=("$output/lib")
      fi
    done < <(nix_outputs "nixpkgs#$package")
  done
  if [[ "${#library_paths[@]}" -eq 0 ]]; then
    echo "iced native smoke could not resolve X11 runtime libraries" >&2
    exit 65
  fi
  ld_library_path="$(IFS=:; echo "${library_paths[*]}")"
fi
if [[ -n "${LD_LIBRARY_PATH:-}" ]]; then
  ld_library_path="${ld_library_path:+$ld_library_path:}$LD_LIBRARY_PATH"
fi

display_number=$(( ($$ % 200) + 100 ))
display=":$display_number"
log="${RECEIPT}.xvfb.log"
mkdir -p "$(dirname "$RECEIPT")"
rm -f "$RECEIPT" "$log"
"$xvfb" "$display" -screen 0 1024x768x24 -nolisten tcp >"$log" 2>&1 &
xvfb_pid=$!
cleanup() {
  kill "$xvfb_pid" 2>/dev/null || true
  wait "$xvfb_pid" 2>/dev/null || true
}
trap cleanup EXIT
sleep 1
if ! kill -0 "$xvfb_pid" 2>/dev/null; then
  echo "iced native smoke Xvfb initialization failed; log=$log" >&2
  exit 65
fi

env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET \
  DISPLAY="$display" \
  LD_LIBRARY_PATH="$ld_library_path" \
  timeout "${TIMEOUT_SECONDS}s" \
  "$BINARY" --smoke --receipt "$RECEIPT"
"$BINARY" --validate-receipt "$RECEIPT"

if [[ ! -f "$CHECKED_RECEIPT" ]]; then
  echo "checked Iced native receipt missing: $CHECKED_RECEIPT" >&2
  exit 65
fi
if ! cmp -s "$RECEIPT" "$CHECKED_RECEIPT"; then
  echo "Iced native receipt drifted from $CHECKED_RECEIPT" >&2
  diff -u "$CHECKED_RECEIPT" "$RECEIPT" || true
  exit 65
fi

echo "iced native smoke passed: backend=tiny-skia+x11+winit receipt=$RECEIPT"
