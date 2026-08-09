#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/browser-accessibility-runtime}"
BROWSER="${METEORITE_ACCESSIBILITY_BROWSER:-chromium}"
FIXTURE="$ROOT/meteorite/crates/met-accessibility-runtime-fixture"
DIST="$TARGET/fixture/dx/met-accessibility-runtime-fixture/debug/web/public"
MANIFEST="$ROOT/docs/generated/accessibility/browser-semantic-manifest.json"
MATRIX="$ROOT/docs/generated/accessibility/browser-capability-matrix.tsv"
RECEIPT="$ROOT/docs/generated/accessibility/browser-runtime-receipt.json"
HARNESS="$ROOT/tools/browser-accessibility-harness/Cargo.toml"
TMP="$TARGET/runtime-check"
mkdir -p "$TMP"

cargo run -q -p met-widgets --example browser_accessibility_manifest > "$TMP/manifest.json"
cmp "$MANIFEST" "$TMP/manifest.json"

cargo run --quiet --manifest-path "$HARNESS" --bin browser-accessibility-harness -- --self-test
(
  cd "$FIXTURE"
  CARGO_TARGET_DIR="$TARGET/fixture" dx build --platform web
)

run_harness() {
  local manifest="$1"
  local output="$2"
  cargo run --quiet --manifest-path "$HARNESS" --bin browser-accessibility-harness -- \
    "$DIST" "$BROWSER" "$manifest" "$MATRIX" "$output"
}

rm -f "$TMP/receipt-one.json" "$TMP/receipt-two.json"
run_harness "$MANIFEST" "$TMP/receipt-one.json"
run_harness "$MANIFEST" "$TMP/receipt-two.json"
cmp "$TMP/receipt-one.json" "$TMP/receipt-two.json"
cmp "$RECEIPT" "$TMP/receipt-one.json"
jq -e '
  .body.mounted_knowledge_graph.schema == "rats.mounted-knowledge-graph.browser.v1"
  and .body.mounted_knowledge_graph.scenario == "knowledge-graph.keyboard-pointer.v1"
  and .body.mounted_knowledge_graph.target == "meteorite.chromium-linux"
  and .body.mounted_knowledge_graph.keyboard_selection == "pass"
  and .body.mounted_knowledge_graph.keyboard_activation == "pass"
  and .body.mounted_knowledge_graph.pointer_selection == "pass"
  and .body.mounted_knowledge_graph.pointer_activation == "pass"
  and .body.mounted_knowledge_graph.rejected_input_preserved == "pass"
  and .body.mounted_knowledge_graph.authorized_effects == 0
  and .body.mounted_knowledge_graph.node_count == 3
  and .body.mounted_knowledge_graph.edge_count == 2
  and .body.mounted_listbox.schema == "rats.listbox.browser.v1"
  and .body.mounted_listbox.scenario == "listbox.keyboard-pointer-blur-composition.v1"
  and .body.mounted_listbox.target == "meteorite.chromium-linux"
  and .body.mounted_listbox.keyboard == "pass"
  and .body.mounted_listbox.pointer == "pass"
  and .body.mounted_listbox.escape == "pass"
  and .body.mounted_listbox.blur == "pass"
  and .body.mounted_listbox.composition == "pass"
  and .body.mounted_listbox.semantic_roles == "pass"
  and .body.mounted_listbox.final_value == "Gamma"
  and .body.mounted_listbox.callback_count == 2
  and .body.mounted_table_edit.schema == "rats.table-edit-session.browser.v1"
  and .body.mounted_table_edit.scenario == "table-edit.enter-escape-blur-composition.v1"
  and .body.mounted_table_edit.target == "meteorite.chromium-linux"
  and .body.mounted_table_edit.enter_commit == "pass"
  and .body.mounted_table_edit.escape_cancel == "pass"
  and .body.mounted_table_edit.blur_single_commit == "pass"
  and .body.mounted_table_edit.composition_boundary == "pass"
  and .body.mounted_table_edit.proposal_before_callback == "pass"
  and .body.mounted_table_edit.caller_authority_effects == 0
' "$RECEIPT" >/dev/null

if rg -n 'backendDOMNodeId|nodeId|process|timestamp|screenshot|user-data-dir|/home/|/tmp/|raw protocol|credential|ambient secret' "$RECEIPT"; then
  echo "volatile, private, or unbounded browser data entered the accessibility receipt" >&2
  exit 1
fi

cp "$MANIFEST" "$TMP/stale-manifest.json"
perl -0777 -pi -e 's/("semantic_hash": ")([0-9a-f])/$1 . ($2 eq "0" ? "1" : "0")/e' "$TMP/stale-manifest.json"
rm -f "$TMP/stale-receipt.json"
if run_harness "$TMP/stale-manifest.json" "$TMP/stale-receipt.json" >/dev/null 2>&1; then
  echo "stale semantic identity unexpectedly produced browser accessibility evidence" >&2
  exit 1
fi
if [[ -e "$TMP/stale-receipt.json" ]]; then
  echo "failed stale run published a receipt" >&2
  exit 1
fi

rm -f "$TMP/missing-browser-receipt.json"
if METEORITE_ACCESSIBILITY_BROWSER=missing-browser-fixture \
  cargo run --quiet --manifest-path "$HARNESS" --bin browser-accessibility-harness -- \
    "$DIST" missing-browser-fixture "$MANIFEST" "$MATRIX" \
    "$TMP/missing-browser-receipt.json" >/dev/null 2>&1; then
  echo "missing browser unexpectedly passed accessibility runtime evidence" >&2
  exit 1
fi
if [[ -e "$TMP/missing-browser-receipt.json" ]]; then
  echo "missing-browser run published a stale receipt" >&2
  exit 1
fi

echo "Meteorite browser accessibility runtime evidence passed"
