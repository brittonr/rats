#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
PURE="$ROOT/ratcore/src/headless/date_picker.rs"
TERMINAL="$ROOT/subwayrat/crates/rat-datepicker/src/calendar.rs"
BROWSER="$ROOT/meteorite/crates/met-datepicker/src/datepicker.rs"
ICED="$ROOT/iced/crates/iced-widgets/src/date_picker.rs"
TIME_ADAPTERS=(
  "$ROOT/subwayrat/crates/rat-datepicker/src/time_input.rs"
  "$ROOT/meteorite/crates/met-datepicker/src/time_input.rs"
  "$ROOT/iced/crates/iced-widgets/src/time_input.rs"
)
DOC="$ROOT/docs/headless-date-picker-model.md"

if rg -n 'dioxus::|ratatui::|crossterm::|iced::|winit::|web_sys::|HtmlElement|Element<|Rect|Buffer|KeyEvent|MouseEvent' "$PURE"; then
  echo 'renderer or physical-input type entered pure date-picker behavior' >&2
  exit 1
fi
if rg -n 'Instant|SystemTime|chrono::Local|time::OffsetDateTime|std::env|std::fs|std::process|std::net|spawn\(|sleep\(|executor|callback|EventHandler|timezone|locale provider' "$PURE"; then
  echo 'clock, locale, timezone, I/O, executor, or callback authority entered pure date-picker behavior' >&2
  exit 1
fi
if rg -n 'arlan|amethystate|tile[_-]|daemon|service command|authorize|authorization' "$PURE"; then
  echo 'downstream application authority entered pure date-picker behavior' >&2
  exit 1
fi

for adapter in "$TERMINAL" "$BROWSER" "$ICED"; do
  if ! rg -q 'reduce_date_picker' "$adapter" || ! rg -q 'project_date_picker' "$adapter"; then
    echo "date-picker adapter does not delegate transition and projection behavior: $adapter" >&2
    exit 1
  fi
done
for adapter in "${TIME_ADAPTERS[@]}"; do
  if ! rg -q '\breduce_time_input\(' "$adapter" || ! rg -q '\bproject_time_input\(' "$adapter"; then
    echo "time-input adapter does not delegate transition and projection behavior: $adapter" >&2
    exit 1
  fi
done

rustfmt --edition 2024 --check --config skip_children=true \
  "$ROOT/meteorite/crates/met-widgets/src/chrome/accessibility.rs"

for marker in \
  date_picker_model.inventory \
  date_picker_model.policy \
  date_picker_model.model \
  date_picker_model.reducer \
  date_picker_model.projection \
  date_picker_model.adapters \
  date_picker_model.component_boundary \
  date_picker_model.boundary \
  date_picker_model.verification; do
  if ! rg -q "$marker" "$PURE" "$TERMINAL" "$BROWSER" "$DOC"; then
    echo "missing date-picker traceability marker: $marker" >&2
    exit 1
  fi
done

(
  cd "$ROOT"
  cargo test -q -p ratcore date_picker
  cargo test -q -p rat-datepicker
  cargo test -q -p met-datepicker
  cargo test -q -p iced-widgets date_picker
  cargo test -q -p iced-widgets time_input
  cargo test -q -p met-widgets chrome::accessibility
  cargo clippy -q -p rat-datepicker -p met-datepicker -p iced-widgets --all-targets --no-deps -- -D warnings
)

echo 'date-picker ownership, boundary, adapter, package tests, and strict adapter Clippy passed'
