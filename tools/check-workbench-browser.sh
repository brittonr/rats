#!/usr/bin/env bash
# Exact-Chromium runtime cell for the standalone Ratzilla Workbench surface.
#
# Builds the production `rat-workbench` Ratzilla web bundle with Trunk, drives
# it in the pinned Chrome for Testing binary through the CDP harness, and
# records one direct runtime receipt:
#
#   ratzilla-exact-chromium  the standalone surface reports the shared
#                            Workbench model facts after exactly one dispatch.
#
# The Meteorite DOM and portal keyboard/tree cells are NOT produced here: the
# embedded Ratzilla 0.3.1 DOM backend panics at backend/dom.rs:321 (index out of
# bounds: len 2604, index 2604) because the mount measures 203x55 cells and a
# later re-measure allocates 93x28 cells without resizing the terminal buffer.
# Their runtime table rows stay blocked with that exact reason.
#
# No receipt is inferred from another surface. Pixel, Windows, macOS, and iOS
# cells stay missing. The receipt hash covers code only; it never covers the
# generated runtime table that cites the receipt digest.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

TARGET_ROOT="${CARGO_TARGET_DIR:-$ROOT/target}"
TARGET="$TARGET_ROOT/workbench-browser"
TRUNK_TARGET="$TARGET/trunk-target"
HARNESS_TARGET="$TARGET/harness-target"
DIST="$TARGET/rat-workbench-dist"
HARNESS_MANIFEST="$ROOT/tools/workbench-browser-harness/Cargo.toml"
ARTIFACTS="$TARGET/artifacts"
RECEIPTS="${WORKBENCH_EVIDENCE_DIR:-$TARGET_ROOT/workbench-evidence}"
BROWSER="${WORKBENCH_BROWSER:-${CHROME_BIN:-chromium}}"
EXPECTED_BROWSER="Chromium 149.0.7827.53"
EXPECTED_TRUNK="trunk 0.21.14"
EXPECTED_WASM_BINDGEN="wasm-bindgen 0.2.121"
COMMAND_TEXT="./tools/check-workbench-browser.sh ratzilla"
FACTS_FILE="bounded-facts.json"
CELL=ratzilla-exact-chromium
RECEIPT="$RECEIPTS/rat-workbench-exact-chromium.receipt"

for command_name in cargo rustc trunk wasm-bindgen jq rg cmp sha256sum "$BROWSER"; do
  command -v "$command_name" >/dev/null 2>&1 || {
    printf 'workbench browser cell requires %s on PATH\n' "$command_name" >&2
    exit 65
  }
done

source_hash() {
  {
    find \
      "$ROOT/crates/rats-workbench" \
      "$ROOT/subwayrat/crates/rat-workbench" \
      "$ROOT/tools/workbench-browser-harness" \
      -type f -print
    printf '%s\n' \
      "$ROOT/Cargo.lock" \
      "$ROOT/Cargo.toml" \
      "$ROOT/tools/check-workbench-browser.sh"
  } | LC_ALL=C sort -u | while IFS= read -r path; do
    relative="${path#"$ROOT/"}"
    printf '%s\0' "$relative"
    sha256sum "$path" | awk '{print $1}' | tr -d '\n'
    printf '\0'
  done | sha256sum | awk '{print $1}'
}

rm -rf "$TARGET"
mkdir -p "$TARGET" "$ARTIFACTS" "$RECEIPTS"

printf 'workbench browser: checking the CDP harness crate\n'
cargo fmt --manifest-path "$HARNESS_MANIFEST" --check
CARGO_TARGET_DIR="$HARNESS_TARGET" cargo test --offline --manifest-path "$HARNESS_MANIFEST"

printf 'workbench browser: building the standalone rat-workbench bundle\n'
(
  cd "$ROOT/subwayrat/crates/rat-workbench"
  CARGO_TARGET_DIR="$TRUNK_TARGET" env -u NO_COLOR trunk build --dist "$DIST"
)
[[ -f "$DIST/index.html" ]] || { echo 'rat-workbench bundle has no index.html' >&2; exit 65; }

run_cell() {
  local run="$1"
  local artifact="$ARTIFACTS/$run-ratzilla"
  CARGO_TARGET_DIR="$HARNESS_TARGET" cargo run --offline --quiet \
    --manifest-path "$HARNESS_MANIFEST" -- \
    "$DIST" "$BROWSER" "$artifact" ratzilla
}

for run in one two; do
  run_cell "$run"
done
cmp "$ARTIFACTS/one-ratzilla/$FACTS_FILE" "$ARTIFACTS/two-ratzilla/$FACTS_FILE"

printf 'workbench browser: rejecting missing bundle and missing browser negatives\n'
if CARGO_TARGET_DIR="$HARNESS_TARGET" cargo run --offline --quiet \
  --manifest-path "$HARNESS_MANIFEST" -- \
  "$TARGET/missing-bundle" "$BROWSER" "$ARTIFACTS/negative-missing-bundle" ratzilla >/dev/null 2>&1; then
  echo 'missing bundle negative unexpectedly passed' >&2
  exit 65
fi
if CARGO_TARGET_DIR="$HARNESS_TARGET" cargo run --offline --quiet \
  --manifest-path "$HARNESS_MANIFEST" -- \
  "$DIST" missing-workbench-browser "$ARTIFACTS/negative-missing-browser" ratzilla >/dev/null 2>&1; then
  echo 'missing exact browser negative unexpectedly passed' >&2
  exit 65
fi

browser_version="$("$BROWSER" --version | head -n 1 | awk '{print $NF}')"
observed_browser="Chromium $browser_version"
[[ "$observed_browser" == "$EXPECTED_BROWSER" ]] || {
  printf 'unexpected workbench browser identity: expected=%s observed=%s\n' "$EXPECTED_BROWSER" "$observed_browser" >&2
  exit 65
}
observed_trunk="$(trunk --version 2>/dev/null | head -n 1 | xargs)"
[[ "$observed_trunk" == "$EXPECTED_TRUNK" ]] || {
  printf 'unexpected trunk identity: expected=%s observed=%s\n' "$EXPECTED_TRUNK" "$observed_trunk" >&2
  exit 65
}
observed_wasm_bindgen="$(wasm-bindgen --version | head -n 1 | xargs)"
[[ "$observed_wasm_bindgen" == "$EXPECTED_WASM_BINDGEN" ]] || {
  printf 'unexpected wasm-bindgen identity: expected=%s observed=%s\n' "$EXPECTED_WASM_BINDGEN" "$observed_wasm_bindgen" >&2
  exit 65
}

SOURCE_HASH="$(source_hash)"
COMMAND_HASH="$(printf '%s' "$COMMAND_TEXT" | sha256sum | awk '{print $1}')"
jq -n \
  --arg cell "$CELL" \
  --arg target "wasm32-unknown-unknown" \
  --arg browser "$EXPECTED_BROWSER" \
  --arg source "$SOURCE_HASH" \
  --arg command "$COMMAND_HASH" \
  --argjson facts "$(jq -c . "$ARTIFACTS/one-ratzilla/$FACTS_FILE")" \
  '{
    schema: "rats.workbench-browser-runtime-receipt.v1",
    cell: $cell,
    surface: "rat-workbench",
    binding: "standalone",
    target: $target,
    browser: $browser,
    direct_scenarios: ["ratzilla"],
    negative_scenarios: ["missing-bundle", "missing-browser"],
    facts: $facts,
    source_sha256: $source,
    command_sha256: $command,
    verdict: "PASS",
    non_claims: [
      "meteorite-exact-chromium",
      "portal-exact-chromium-keyboard-tree",
      "pixel-9-pro-fold-android",
      "windows-macos-ios",
      "visual-or-pixel-parity",
      "accessibility-parity",
      "release-readiness"
    ],
    privacy: {
      content_free: true,
      absolute_paths: false,
      random_ports: false,
      raw_dom: false,
      terminal_cells: false
    }
  }' >"$RECEIPT"

jq -e '.schema == "rats.workbench-browser-runtime-receipt.v1"
  and .cell == "ratzilla-exact-chromium"
  and .verdict == "PASS"
  and (.facts.revision_delta == 1)
  and (.facts.grids == 1)
  and (.facts.binding == "standalone")' "$RECEIPT" >/dev/null
if rg -n '/home/|/Users/|127\.0\.0\.1:[0-9]+|chromium-profile|bounded-facts' "$RECEIPT"; then
  echo 'workbench browser receipt contains private/runtime content' >&2
  exit 65
fi

printf 'workbench browser cell passed: browser=%s cell=%s source_sha256=%s\n' \
  "$observed_browser" "$CELL" "$SOURCE_HASH"
printf 'receipt %s sha256=%s\n' "${RECEIPT#"$ROOT/"}" "$(sha256sum "$RECEIPT" | awk '{print $1}')"
