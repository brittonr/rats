#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
PURE="$ROOT/subwayrat/crates/rat-nodegraph/src/interaction.rs"
VIEW="$ROOT/subwayrat/crates/rat-nodegraph/src/view.rs"
MANIFEST="$ROOT/subwayrat/crates/rat-nodegraph/Cargo.toml"

if rg -n 'ratatui|rat_canvas|crossterm|Rect|Viewport|Buffer|screen_[xy]|MouseEvent|KeyEvent' "$PURE"; then
  echo 'renderer or physical-input type entered pure nodegraph interaction behavior' >&2
  exit 1
fi
if rg -n 'std::fs|std::process|std::net|Instant|SystemTime|spawn\(|sleep\(|callback|executor' "$PURE"; then
  echo 'I/O, clock, executor, or callback authority entered pure nodegraph behavior' >&2
  exit 1
fi
if rg -n 'ratcore' "$MANIFEST"; then
  echo 'local nodegraph interaction was promoted to Ratcore without a second consumer' >&2
  exit 1
fi
if rg -n 'tab_order|rebuild_tab_order' "$VIEW"; then
  echo 'renderer-owned tab-order behavior remains in the production adapter' >&2
  exit 1
fi
for marker in reduce_nodegraph project_nodegraph NodeGraphRendererState dispatch_semantic; do
  rg -q "$marker" "$PURE" "$VIEW" || {
    echo "missing nodegraph ownership marker: $marker" >&2
    exit 1
  }
done

(
  cd "$ROOT"
  cargo test -q -p rat-nodegraph --lib
  cargo clippy -q -p rat-nodegraph --lib --no-deps -- -D warnings
)

echo 'nodegraph interaction ownership, boundary, package tests, and strict Clippy passed'
