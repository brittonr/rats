#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/headless-components}"
TMP="$TARGET/headless-components-evidence"
ICED_SRC="$ROOT/iced/crates/iced-widgets/src"
mkdir -p "$TMP"

if rg -n 'dioxus::|ratatui::|crossterm::|iced::|winit::|web_sys::|HtmlElement|Element<' \
  "$ROOT/ratcore/src/headless" --glob '*.rs' --glob '!**/tests/**'; then
  echo "framework or renderer type entered the Ratcore headless contract" >&2
  exit 1
fi
if rg -n 'Instant::now|SystemTime|std::env|std::fs|std::process|std::net|rand::|getrandom|thread_rng|sleep\(|spawn\(' \
  "$ROOT/ratcore/src/headless" --glob '*.rs' --glob '!**/tests/**'; then
  echo "ambient I/O, time, randomness, or execution entered the pure headless contract" >&2
  exit 1
fi
if rg -n 'trait[[:space:]]+(Widget|Component|View|Reducer|HeadlessComponent)' \
  "$ROOT/ratcore/src/headless" --glob '*.rs' --glob '!**/tests/**'; then
  echo "mandatory universal component trait entered the checklist-based contract" >&2
  exit 1
fi
if rg -n 'radix|react[_-](aria|stately|spectrum)|aria_practices' \
  "$ROOT/ratcore/Cargo.toml" "$ROOT/Cargo.toml" \
  "$ROOT/subwayrat/crates" "$ROOT/meteorite/crates" --glob 'Cargo.toml'; then
  echo "audited reference project entered the dependency graph" >&2
  exit 1
fi

(
  cd "$ROOT"
  cargo run -q -p ratcore --example headless_adapter_rail -- "$ROOT"
  cargo run -q -p ratcore --example headless_component_evidence > "$TMP/tabs-fixtures.txt"
  cargo run -q -p met-widgets --example meteorite_headless_tabs_receipt > "$TMP/meteorite-tabs.txt"
  cargo run -q -p rat-widgets --example subwayrat_headless_tabs_receipt > "$TMP/subwayrat-tabs.txt"
  cargo run -q -p iced-widgets --example iced_headless_tabs_receipt > "$TMP/iced-tabs.txt"
  cargo test -q -p ratcore tree_interaction
  cargo test -q -p ratcore convergence_tests
  cargo test -q -p rat-tree
  cargo test -q -p met-tree
  cargo test -q -p iced-widgets
)
cmp "$ROOT/docs/generated/headless/tabs-fixtures.txt" "$TMP/tabs-fixtures.txt"
cmp "$TMP/meteorite-tabs.txt" "$TMP/subwayrat-tabs.txt"
cmp "$TMP/iced-tabs.txt" "$TMP/subwayrat-tabs.txt"
cmp "$ROOT/docs/generated/headless/tabs-adapter-receipt.txt" "$TMP/meteorite-tabs.txt"

for adapter in \
  "$ROOT/subwayrat/crates/rat-tree/src/state.rs" \
  "$ROOT/meteorite/crates/met-tree/src/tree.rs" \
  "$ROOT/crates/rats-verify/src/interaction_replay/widgets/hierarchy.rs"; do
  if ! rg -q 'reduce_tree' "$adapter" || ! rg -q 'project_tree|TreeInteractionState' "$adapter"; then
    echo "tree adapter does not delegate to shared production behavior: $adapter" >&2
    exit 1
  fi
done
if rg -n 'compute_visible_rows' \
  "$ROOT/subwayrat/crates/rat-tree/src/state.rs" \
  "$ROOT/meteorite/crates/met-tree/src/tree.rs" \
  "$ICED_SRC/tree.rs"; then
  echo "tree adapter retained a second visible traversal" >&2
  exit 1
fi

# Every Iced adapter must call the shared reducer and projection, and the Iced
# package must not define a reducer or projection of its own.
for entry in \
  tabs.rs:reduce_tabs:project_tabs \
  date_picker.rs:reduce_date_picker:project_date_picker \
  time_input.rs:reduce_time_input:project_time_input \
  tree.rs:reduce_tree:project_tree \
  listbox.rs:reduce_listbox:project_listbox \
  menu.rs:update_menu:project_menu \
  dialog.rs:update_dialog:project_dialog; do
  IFS=: read -r file reducer projector <<<"$entry"
  if ! rg -q "\\b${reducer}\\(" "$ICED_SRC/$file" || ! rg -q "\\b${projector}\\(" "$ICED_SRC/$file"; then
    echo "Iced adapter does not delegate to shared production behavior: $file" >&2
    exit 1
  fi
done
if rg -n 'fn ((reduce|project)_(tabs|date_picker|time_input|tree|listbox|menu|dialog)|update_(menu|dialog))\b' "$ICED_SRC"; then
  echo "Iced package defined a second reducer or projection" >&2
  exit 1
fi

# The Iced semantic projection must delegate to the shared summary, and the Iced
# package must not define a semantic summary of its own.
if ! rg -q '\bproject_semantic_summary\(' "$ICED_SRC/semantics.rs"; then
  echo "Iced semantic projection does not delegate to the shared summary" >&2
  exit 1
fi
if rg -n 'fn project_semantic_summary\b' "$ICED_SRC"; then
  echo "Iced package defined a second semantic summary" >&2
  exit 1
fi

for revision in \
  f7ecd5ab16f5e1e820eb5786a1419a98a2d594ae \
  d038f46152341b0afb15b191f34a4b60a074d7a8 \
  7e4034b262bc0d25332e330d8a582aaf34113829; do
  if ! rg -q "$revision" "$ROOT/docs/headless-component-contracts.md"; then
    echo "missing pinned source audit revision: $revision" >&2
    exit 1
  fi
done

echo "headless component contract, dependency boundary, and adapter parity passed"
