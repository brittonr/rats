#!/usr/bin/env bash
# Verifies that every reusable component has a live example in its front end.
#
# The rail is deliberately textual: it names the crate files that own a
# component and the showcase source that must mention it. It catches a new
# component, or a deleted example, without requiring a renderer.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FAILED=0

report_missing() {
  local frontend="$1"
  local name="$2"
  printf 'missing %s example: %s\n' "$frontend" "$name"
  FAILED=1
}

# `#[component]` followed by `pub fn Name` in the same item.
component_names() {
  find "$@" -name '*.rs' -print0 2>/dev/null |
    xargs -0 awk '
      BEGIN { pending = 0 }
      /#\[component\]/ { pending = 1; next }
      pending && /^pub fn / {
        line = $0
        sub(/^pub fn /, "", line)
        sub(/[^A-Za-z0-9_].*$/, "", line)
        print line
        pending = 0
        next
      }
      pending && /^[^ \t]/ && !/^#/ && !/^\/\// { pending = 0 }
    ' | sort -u
}

# `--self-test` proves the extractor reads a component item and nothing else.
if [[ "${1:-}" == "--self-test" ]]; then
  fixture_root="$(mktemp -d)"
  mkdir -p "$fixture_root/src"
  cat > "$fixture_root/src/sample.rs" <<'RUST'
#[component]
pub fn Probe(props: ProbeProps) -> Element {
    rsx! { div { "probe" } }
}

fn helper() {}
RUST
  extracted="$(component_names "$fixture_root/src")"
  rm -rf "$fixture_root"
  if [[ "$extracted" != "Probe" ]]; then
    printf 'self-test failed: extracted %q, expected Probe\n' "$extracted" >&2
    exit 1
  fi
  echo "showcase component extractor self-test passed"
  exit 0
fi

# Components with a dedicated example elsewhere, or that are not standalone
# UI surfaces. Each entry keeps its reason next to it.
MET_EXEMPTIONS="
BrowserAccessibilityFixture browser harness fixture, not a UI surface
BrowserListboxFixture browser harness fixture, not a UI surface
BrowserMountedKnowledgeGraphFixture browser harness fixture, not a UI surface
BrowserMountedTabsFixture browser harness fixture, not a UI surface
BrowserTableEditFixture browser harness fixture, not a UI surface
WorkspaceShellActionButton rendered by WorkspaceShellSidebar and its demo
WorkspaceShellActionList rendered by WorkspaceShellSidebar and its demo
WorkspaceShellDiagnosticCallout rendered by WorkspaceShellSidebar and its demo
WorkspaceShellPaneCard rendered by WorkspaceShellSidebar and its demo
WorkspaceShellTabRow rendered by WorkspaceShellSidebar and its demo
WorkspaceShellWorkspaceSummary rendered by WorkspaceShellSidebar and its demo
WorkspaceTaskStatusBadge rendered by WorkspaceShellSidebar and its demo
ToastNotification rendered inside ToastContainer and its demo
"

is_met_exempt() {
  local name="$1"
  local line
  while IFS= read -r line; do
    [ -z "$line" ] && continue
    case "$line" in
      "$name "*) return 0 ;;
    esac
  done <<< "$MET_EXEMPTIONS"
  return 1
}

echo "== Meteorite =="
MET_SHOWCASE="$ROOT/meteorite/crates/met-showcase/src"
while IFS= read -r name; do
  [ -z "$name" ] && continue
  if is_met_exempt "$name"; then
    continue
  fi
  if ! grep -rqw -- "$name" "$MET_SHOWCASE"; then
    report_missing meteorite "$name"
  fi
done < <(component_names \
  "$ROOT/meteorite/crates/met-widgets/src" \
  "$ROOT/meteorite/crates/met-overlay/src" \
  "$ROOT/meteorite/crates/met-table/src" \
  "$ROOT/meteorite/crates/met-tree/src" \
  "$ROOT/meteorite/crates/met-datepicker/src" \
  "$ROOT/meteorite/crates/met-markdown/src" \
  "$ROOT/meteorite/crates/met-command-palette/src" \
  "$ROOT/meteorite/crates/met-leaderkey/src" \
  "$ROOT/meteorite/crates/met-layout/src")

echo "== Subwayrat =="
RAT_SHOWCASE="$ROOT/subwayrat/crates/rat-showcase/src"
RAT_COMPONENTS="
ConfirmDialog InputDialog Loader Notification NotificationStackWidget ProgressBar
ScrollableList SelectList Slider TabBar TextInput TreeView GridSelect DataTable
Strip Tree Editor Outline Agenda CalendarGrid TimeInput RepeaterInput DiffView
FuzzyFinder BacklinksPanel NodeGraphWidget LeaderMenu CaptureOverlay StreamingOutput
"
for name in $RAT_COMPONENTS; do
  if ! grep -rqw -- "$name" "$RAT_SHOWCASE"; then
    report_missing subwayrat "$name"
  fi
done

# `rat-inline` renders into terminal scrollback, not a frame region, and the
# protocol crates (rat-glyph, rat-image) and coordinate math (rat-canvas) own no
# drawable component. They are recorded as non-visual in the coverage doc.

echo "== Iced =="
ICED_WIDGETS="$ROOT/iced/crates/iced-widgets/src"
ICED_SHOWCASE="$ROOT/iced/crates/iced-showcase/src/gallery.rs"
for module in date_picker dialog listbox menu tabs time_input tree; do
  if ! grep -q "\"$module\"" "$ICED_SHOWCASE"; then
    report_missing iced "$module"
  fi
done
# `input` normalizes native events and deliberately has no view; the gallery
# text records that reason instead of inventing a widget.

if [ "$FAILED" -ne 0 ]; then
  echo "showcase component coverage failed" >&2
  exit 1
fi

echo "showcase component coverage is complete"
