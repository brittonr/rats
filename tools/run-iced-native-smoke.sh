#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BINARY="${1:-$ROOT/target/debug/iced-showcase}"
RECEIPT="${2:-$ROOT/target/iced-native-smoke-receipt.json}"
CHECKED_RECEIPT="$ROOT/docs/generated/iced/native-smoke-receipt.json"
TIMEOUT_SECONDS="${ICED_NATIVE_SMOKE_TIMEOUT_SECONDS:-45}"

for command_name in nix timeout; do
  if ! command -v "$command_name" >/dev/null 2>&1; then
    echo "iced native smoke prerequisite missing: $command_name" >&2
    exit 65
  fi
done
if [[ ! -x "$BINARY" ]]; then
  echo "iced native smoke binary missing: $BINARY" >&2
  exit 65
fi

nix_outputs() {
  nix build --no-link --print-out-paths "$@"
}

xvfb=""
while IFS= read -r output; do
  if [[ -x "$output/bin/Xvfb" ]]; then
    xvfb="$output/bin/Xvfb"
    break
  fi
done < <(nix_outputs nixpkgs#xorg-server)
if [[ -z "$xvfb" ]]; then
  echo "iced native smoke could not resolve Xvfb" >&2
  exit 65
fi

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
if [[ -n "${LD_LIBRARY_PATH:-}" ]]; then
  ld_library_path+=":$LD_LIBRARY_PATH"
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

env -u WAYLAND_DISPLAY \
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
