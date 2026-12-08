#!/usr/bin/env bash
# Exact-Chromium runtime cells for the Rats Workbench surfaces.
#
# Builds the production web bundles with Trunk (`rat-workbench`, Ratzilla) and
# Dioxus (`met-workbench`, Meteorite DOM + embedded portal), drives them in the
# pinned Chrome for Testing binary through the CDP harness, and records three
# direct runtime receipts:
#
#   ratzilla-exact-chromium          the standalone surface reports the shared
#                                    Workbench model facts after one dispatch.
#   meteorite-exact-chromium         the DOM pane and the embedded pane project
#                                    one host-owned model after one dispatch.
#   portal-exact-chromium-keyboard-tree
#                                    keyboard tree selection in the embedded
#                                    Ratzilla pane appears in the DOM pane after
#                                    exactly one dispatch per key event, with no
#                                    second model value.
#
# The embedded cells run the vendored `ratzilla` 0.3.1 patch that keeps the DOM
# grid allocation and the ratatui terminal buffer in lockstep (see
# vendor/ratzilla/PATCH.md). Before it the portal panicked at
# backend/dom.rs:321 with `len 2604, index 2604`. The bounded facts record
# backend_size and the grid row/column/cell counts so a stale buffer fails the
# run instead of panicking.
#
# No receipt is inferred from another surface. Pixel, Windows, macOS, and iOS
# cells stay missing. The receipt hash covers code only; it never covers the
# generated runtime table that cites the receipt digest.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

MODE="${1:-all}"
case "$MODE" in
  all | ratzilla | meteorite | portal) ;;
  *)
    printf 'usage: %s [all|ratzilla|meteorite|portal]\n' "${BASH_SOURCE[0]}" >&2
    exit 64
    ;;
esac
should_run() { [[ "$MODE" == all || "$MODE" == "$1" ]]; }

TARGET_ROOT="${CARGO_TARGET_DIR:-$ROOT/target}"
TARGET="$TARGET_ROOT/workbench-browser"
TRUNK_TARGET="$TARGET/trunk-target"
DX_ROOT="$TARGET/dx-target"
DX_DIST="$DX_ROOT/dx/met-workbench/debug/web/public"
HARNESS_TARGET="$TARGET/harness-target"
DIST="$TARGET/rat-workbench-dist"
HARNESS_MANIFEST="$ROOT/tools/workbench-browser-harness/Cargo.toml"
ARTIFACTS="$TARGET/artifacts"
RECEIPTS="${WORKBENCH_EVIDENCE_DIR:-$TARGET_ROOT/workbench-evidence}"
BROWSER="${WORKBENCH_BROWSER:-${CHROME_BIN:-chromium}}"
EXPECTED_BROWSER="Chromium 149.0.7827.53"
EXPECTED_TRUNK="trunk 0.21.14"
EXPECTED_DX="dioxus 0.7.10 (57d6794)"
EXPECTED_WASM_BINDGEN="wasm-bindgen 0.2.121"
FACTS_FILE="bounded-facts.json"
RATZILLA_CELL=ratzilla-exact-chromium
METEORITE_CELL=meteorite-exact-chromium
PORTAL_CELL=portal-exact-chromium-keyboard-tree
RATZILLA_RECEIPT="$RECEIPTS/rat-workbench-exact-chromium.receipt"
METEORITE_RECEIPT="$RECEIPTS/met-workbench-exact-chromium.receipt"
PORTAL_RECEIPT="$RECEIPTS/portal-exact-chromium-keyboard-tree.receipt"

for command_name in cargo rustc trunk dx wasm-bindgen jq rg cmp sha256sum "$BROWSER"; do
  command -v "$command_name" >/dev/null 2>&1 || {
    printf 'workbench browser cell requires %s on PATH\n' "$command_name" >&2
    exit 65
  }
done

source_hash() {
  {
    find "$@" -type f -print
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

run_cell() {
  local dist="$1"
  local run="$2"
  local mode="$3"
  local artifact="$ARTIFACTS/$run-$mode"
  CARGO_TARGET_DIR="$HARNESS_TARGET" cargo run --offline --quiet \
    --manifest-path "$HARNESS_MANIFEST" -- \
    "$dist" "$BROWSER" "$artifact" "$mode"
}

require_two_identical_runs() {
  local bundle="$1"
  local mode="$2"
  local run
  for run in one two; do
    run_cell "$bundle" "$run" "$mode"
  done
  cmp "$ARTIFACTS/one-$mode/$FACTS_FILE" "$ARTIFACTS/two-$mode/$FACTS_FILE"
}

check_bundle_negatives() {
  local bundle="$1"
  local mode="$2"
  printf 'workbench browser: rejecting missing bundle and missing browser negatives (%s)\n' "$mode"
  if CARGO_TARGET_DIR="$HARNESS_TARGET" cargo run --offline --quiet \
    --manifest-path "$HARNESS_MANIFEST" -- \
    "$TARGET/missing-bundle" "$BROWSER" "$ARTIFACTS/negative-missing-bundle-$mode" "$mode" >/dev/null 2>&1; then
    echo 'missing bundle negative unexpectedly passed' >&2
    exit 65
  fi
  if CARGO_TARGET_DIR="$HARNESS_TARGET" cargo run --offline --quiet \
    --manifest-path "$HARNESS_MANIFEST" -- \
    "$bundle" missing-workbench-browser "$ARTIFACTS/negative-missing-browser-$mode" "$mode" >/dev/null 2>&1; then
    echo 'missing exact browser negative unexpectedly passed' >&2
    exit 65
  fi
}

if should_run ratzilla; then
  printf 'workbench browser: building the standalone rat-workbench bundle\n'
  (
    cd "$ROOT/subwayrat/crates/rat-workbench"
    CARGO_TARGET_DIR="$TRUNK_TARGET" env -u NO_COLOR trunk build --dist "$DIST"
  )
  [[ -f "$DIST/index.html" ]] || { echo 'rat-workbench bundle has no index.html' >&2; exit 65; }
  printf 'workbench browser: running the ratzilla cell twice\n'
  require_two_identical_runs "$DIST" ratzilla
  check_bundle_negatives "$DIST" ratzilla
fi

if should_run meteorite || should_run portal; then
  printf 'workbench browser: building the met-workbench portal bundle\n'
  (
    cd "$ROOT/meteorite/crates/met-workbench"
    CARGO_TARGET_DIR="$DX_ROOT" dx build --platform web
  )
  [[ -f "$DX_DIST/index.html" ]] || { echo 'met-workbench bundle has no index.html' >&2; exit 65; }
fi

if should_run meteorite; then
  printf 'workbench browser: running the meteorite DOM cell twice\n'
  require_two_identical_runs "$DX_DIST" dom
  check_bundle_negatives "$DX_DIST" dom
fi

if should_run portal; then
  printf 'workbench browser: running the portal keyboard/tree cell twice\n'
  require_two_identical_runs "$DX_DIST" portal
  printf 'workbench browser: checking the forged second-model portal negative\n'
  run_cell "$DX_DIST" negative portal-tamper
  jq -e '.revision != .revision_embedded' "$ARTIFACTS/negative-portal-tamper/$FACTS_FILE" >/dev/null
  check_bundle_negatives "$DX_DIST" portal
fi

RATZILLA_SOURCE_HASH="$(source_hash \
  "$ROOT/crates/rats-workbench" \
  "$ROOT/subwayrat/crates/rat-workbench" \
  "$ROOT/tools/workbench-browser-harness" \
  "$ROOT/vendor/ratzilla")"
METEORITE_SOURCE_HASH="$(source_hash \
  "$ROOT/crates/rats-workbench" \
  "$ROOT/meteorite/crates/met-workbench" \
  "$ROOT/subwayrat/crates/rat-workbench" \
  "$ROOT/tools/workbench-browser-harness" \
  "$ROOT/vendor/ratzilla")"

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
observed_dx="$(dx --version 2>/dev/null | head -n 1 | xargs)"
[[ "$observed_dx" == "$EXPECTED_DX" ]] || {
  printf 'unexpected dx identity: expected=%s observed=%s\n' "$EXPECTED_DX" "$observed_dx" >&2
  exit 65
}

COMMAND_HASH="$(printf '%s' "./tools/check-workbench-browser.sh $MODE" | sha256sum | awk '{print $1}')"

write_receipt() {
  local receipt="$1"
  local cell="$2"
  local surface="$3"
  local binding="$4"
  local source="$5"
  local facts="$6"
  local direct="$7"
  local negatives="$8"
  jq -n \
    --arg cell "$cell" \
    --arg surface "$surface" \
    --arg binding "$binding" \
    --arg target "wasm32-unknown-unknown" \
    --arg browser "$EXPECTED_BROWSER" \
    --arg source "$source" \
    --arg command "$COMMAND_HASH" \
    --argjson facts "$(jq -c . "$facts")" \
    --argjson direct "$direct" \
    --argjson negatives "$negatives" \
    '{
      schema: "rats.workbench-browser-runtime-receipt.v1",
      cell: $cell,
      surface: $surface,
      binding: $binding,
      target: $target,
      browser: $browser,
      direct_scenarios: $direct,
      negative_scenarios: $negatives,
      facts: $facts,
      source_sha256: $source,
      command_sha256: $command,
      verdict: "PASS",
      non_claims: (["meteorite-exact-chromium", "portal-exact-chromium-keyboard-tree", "ratzilla-exact-chromium", "pixel-9-pro-fold-android", "windows-macos-ios", "visual-or-pixel-parity", "accessibility-parity", "release-readiness"] - [$cell]),
      privacy: {
        content_free: true,
        absolute_paths: false,
        random_ports: false,
        raw_dom: false,
        terminal_cells: false
      }
    }' >"$receipt"
}

check_receipt_privacy() {
  local receipt="$1"
  if rg -n '/home/|/Users/|127\.0\.0\.1:[0-9]+|chromium-profile|bounded-facts' "$receipt"; then
    echo 'workbench browser receipt contains private/runtime content' >&2
    exit 65
  fi
}

report_receipt() {
  local receipt="$1"
  local cell="$2"
  local source="$3"
  printf 'workbench browser cell passed: browser=%s cell=%s source_sha256=%s\n' \
    "$observed_browser" "$cell" "$source"
  printf 'receipt %s sha256=%s\n' "${receipt#"$ROOT/"}" "$(sha256sum "$receipt" | awk '{print $1}')"
}

if should_run ratzilla; then
  write_receipt \
    "$RATZILLA_RECEIPT" "$RATZILLA_CELL" "rat-workbench" "standalone" \
    "$RATZILLA_SOURCE_HASH" "$ARTIFACTS/one-ratzilla/$FACTS_FILE" \
    '["ratzilla"]' '["missing-bundle", "missing-browser"]'
  jq -e '.schema == "rats.workbench-browser-runtime-receipt.v1"
    and .cell == "ratzilla-exact-chromium"
    and .verdict == "PASS"
    and (.facts.revision_delta == 1)
    and (.facts.grids == 1)
    and (.facts.binding == "standalone")' "$RATZILLA_RECEIPT" >/dev/null
  check_receipt_privacy "$RATZILLA_RECEIPT"
  report_receipt "$RATZILLA_RECEIPT" "$RATZILLA_CELL" "$RATZILLA_SOURCE_HASH"
fi

if should_run meteorite; then
  write_receipt \
    "$METEORITE_RECEIPT" "$METEORITE_CELL" "met-workbench" "dom-pane" \
    "$METEORITE_SOURCE_HASH" "$ARTIFACTS/one-dom/$FACTS_FILE" \
    '["dom"]' '["missing-bundle", "missing-browser"]'
  jq -e '.schema == "rats.workbench-browser-runtime-receipt.v1"
    and .cell == "meteorite-exact-chromium"
    and .verdict == "PASS"
    and (.facts.revision_delta == 1)
    and (.facts.hosts == 1)
    and (.facts.panes == 1)
    and (.facts.row_match == true)
    and (.facts.grid_cells == (.facts.backend_width * .facts.backend_height))
    and (.facts.grid_cells > 0)' "$METEORITE_RECEIPT" >/dev/null
  check_receipt_privacy "$METEORITE_RECEIPT"
  report_receipt "$METEORITE_RECEIPT" "$METEORITE_CELL" "$METEORITE_SOURCE_HASH"
fi

if should_run portal; then
  write_receipt \
    "$PORTAL_RECEIPT" "$PORTAL_CELL" "met-workbench" "portal-embedded" \
    "$METEORITE_SOURCE_HASH" "$ARTIFACTS/one-portal/$FACTS_FILE" \
    '["portal"]' '["portal-tamper", "missing-bundle", "missing-browser"]'
  jq -e '.schema == "rats.workbench-browser-runtime-receipt.v1"
    and .cell == "portal-exact-chromium-keyboard-tree"
    and .verdict == "PASS"
    and (.facts.events == 3)
    and (.facts.log_length == 3)
    and (.facts.selection_changed == true)
    and (.facts.revision == .facts.revision_embedded)
    and (.facts.tree_selected == .facts.tree_embedded)
    and (.facts.table_selected == .facts.table_embedded)
    and (.facts.grid_cells == (.facts.backend_width * .facts.backend_height))
    and (.facts.grid_cells > 0)' "$PORTAL_RECEIPT" >/dev/null
  check_receipt_privacy "$PORTAL_RECEIPT"
  report_receipt "$PORTAL_RECEIPT" "$PORTAL_CELL" "$METEORITE_SOURCE_HASH"
fi
