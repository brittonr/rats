#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

for command_name in cargo rg awk; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "text selection validation requires $command_name" >&2
    exit 65
  }
done

SOURCE="subwayrat/crates/rat-selection/src"
DOC="docs/text-selection-cell-model.md"
[[ -f "$DOC" ]] || { echo "missing text selection documentation" >&2; exit 1; }

for required in \
  'pub struct SelectionTextSnapshot' \
  'pub struct SnapshotCellPoint' \
  'pub struct LinearSelection' \
  'pub struct RectangularSelection' \
  'pub fn extract_linear' \
  'pub fn extract_rectangular' \
  'pub fn snap_unicode_run' \
  'pub fn ratatui_screen_to_snapshot_point'; do
  rg -F --quiet "$required" "$SOURCE" || {
    echo "missing cell-aware selection contract: $required" >&2
    exit 1
  }
done

# Source-breaking ambiguous helpers cannot silently return as the canonical path.
for removed in 'pub struct TextPos' 'pub struct TextSelection' 'pub fn visual_to_logical' \
  'pub fn screen_to_text_pos' 'pub fn col_range_for_row'; do
  if rg -F --quiet "$removed" "$SOURCE"; then
    echo "ambiguous legacy selection API returned: $removed" >&2
    exit 1
  fi
done

# The model may consume Ratatui Rect only in the named adapter and may emit only
# a clipboard request value. It must not acquire a host or renderer mechanism.
if rg -n 'ratatui::|crossterm::|web_sys::|dioxus::|std::(fs|process|env)::|Instant::now|SystemTime::now|wl-copy|OSC 52|copy_to_clipboard' \
  "$SOURCE/coordinates.rs" "$SOURCE/snapshot.rs" "$SOURCE/selection.rs" "$SOURCE/token.rs"; then
  echo "renderer or host mechanism entered the pure selection model" >&2
  exit 1
fi
if rg -n 'std::(fs|process|env)::|web_sys::|wl-copy|OSC 52|stdout\(' "$SOURCE"; then
  echo "host effect entered rat-selection" >&2
  exit 1
fi

rg -F --quiet 'unicode-segmentation = "=1.13.3"' subwayrat/crates/rat-selection/Cargo.toml || {
  echo "Unicode grapheme dependency is not exact" >&2
  exit 1
}
for marker in \
  'r[text-selection.cell-aware-model]' \
  'Shitty revision `685a32b`' \
  'unicode-segmentation 1.13.3' \
  'Bidi layout' \
  'ClipboardRequest'; do
  rg -F --quiet "$marker" "$DOC" || {
    echo "text selection evidence is missing: $marker" >&2
    exit 1
  }
done

cargo fmt --check -p rat-selection
cargo test --locked -p rat-selection
cargo clippy --locked -p rat-selection --all-targets -- -D warnings
cargo check --locked --target wasm32-unknown-unknown -p rat-selection

bash tools/check-reusable-host-effects.sh
bash tools/check-backend-neutral-input.sh

echo "cell-aware text selection snapshots, extraction, adapters, clipboard boundary, and evidence passed"
