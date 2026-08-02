#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/docking-identities}"
RATCORE="$ROOT/ratcore/src"
MET="$ROOT/meteorite/crates/met-docking/src"

if rg -n 'dioxus::|ratatui::|crossterm::|iced::|winit::|web_sys::|serde::|uuid::' \
  "$RATCORE/arrange" "$RATCORE/docking" --glob '*.rs' --glob '!**/tests.rs'; then
  echo "framework, renderer, persistence, or ID-generation dependency entered Ratcore docking" >&2
  exit 1
fi

if rg -n 'pub[[:space:]]+(type[[:space:]]+(PanelId|DockNodeId)[[:space:]]*=[[:space:]]*String|struct[[:space:]]+NodeId[[:space:]]*\()' \
  "$RATCORE/arrange" "$RATCORE/docking" "$MET" --glob '*.rs'; then
  echo "string alias or tuple-string docking identity re-entered the domain" >&2
  exit 1
fi

if rg -n '(panel_id|zone_id|target_zone_id|source_zone_id|split_id|insert_index|from_index|to_index)[[:space:]]*:[[:space:]]*(String|usize|u32|Option<usize>|Option<u32>)' \
  "$RATCORE/arrange" "$RATCORE/docking" \
  "$MET/layout.rs" "$MET/zones.rs" "$MET/panels.rs" "$MET/drag_drop.rs" \
  "$MET/flexible_layout/node.rs" "$MET/flexible_layout/tree.rs" \
  "$MET/flexible_layout/operations.rs"; then
  echo "raw semantic docking identity or insertion position re-entered a public domain API" >&2
  exit 1
fi

if rg -n '(pub struct ResizeRatio|ratio[[:space:]]*:[[:space:]]*f32|new_ratio[[:space:]]*:[[:space:]]*f32)' \
  "$RATCORE/arrange" "$RATCORE/docking" \
  "$MET/flexible_layout/node.rs" "$MET/flexible_layout/tree.rs" \
  "$MET/flexible_layout/operations.rs"; then
  echo "duplicate or unchecked floating split ratio re-entered docking state" >&2
  exit 1
fi

for marker in LayoutTreeV1Dto checked_unique_node_id checked_unique_panel_id; do
  if ! rg -q "$marker" "$MET/flexible_layout/wire.rs"; then
    echo "missing explicit flexible-layout v1 conversion marker: $marker" >&2
    exit 1
  fi
done
for module in panel_id legacy_zone_map floating_panel_map panel_config_map; do
  if ! rg -q "mod $module" "$MET/wire_v1.rs"; then
    echo "missing explicit legacy docking v1 conversion module: $module" >&2
    exit 1
  fi
done

mkdir -p "$TARGET"
(
  cd "$ROOT"
  cargo run -q -p met-docking --example typed_docking_evidence > "$TARGET/typed-identities.txt"
)
cmp "$ROOT/docs/generated/docking/typed-identities.txt" "$TARGET/typed-identities.txt"

echo "typed docking identities, insertion positions, ratios, and persistence boundaries passed"
