#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/headless-conformance}"
TMP="$TARGET/check"
CHECKED="$ROOT/docs/generated/headless/core-ten-adapter-receipts.txt"
CHECKED_FAMILIES="$ROOT/docs/generated/headless/families"
CHECKED_MOUNTED="$ROOT/docs/generated/headless/mounted-family-cells.tsv"
CHECKED_ICED_TABLE="$ROOT/docs/generated/headless/iced-virtualized-table-scroll-receipt.txt"
mkdir -p "$TMP/families"

fail() { printf 'headless conformance error: %s\n' "$*" >&2; exit 65; }

(
  cd "$ROOT"
  cargo run -q -p rat-widgets --example subwayrat_headless_family_receipts \
    > "$TMP/subwayrat.txt"
  cargo run -q -p met-widgets --example meteorite_headless_family_receipts \
    > "$TMP/meteorite.txt"
  cargo run -q -p iced-widgets --example iced_headless_family_receipts \
    > "$TMP/iced.txt"
  cargo run -q -p ratcore --example headless_mounted_family_receipts -- "$ROOT" \
    > "$TMP/mounted-family-cells.tsv"
  cargo run -q -p iced-widgets --example iced_virtualized_table_receipt \
    > "$TMP/iced-virtualized-table-scroll-receipt.txt"
)
bash "$ROOT/tools/check-iced-mounted-family-receipts.sh" check

cmp "$TMP/meteorite.txt" "$TMP/subwayrat.txt" \
  || fail 'Meteorite receipt differs from Subwayrat'
cmp "$TMP/iced.txt" "$TMP/subwayrat.txt" \
  || fail 'Iced receipt differs from Subwayrat'
cmp "$CHECKED" "$TMP/subwayrat.txt" \
  || fail 'checked Core 10 receipt differs from the adapters'

awk -v dir="$TMP/families" '
  /^family=/ {
    if (file != "") close(file)
    id = substr($0, index($0, "=") + 1)
    file = dir "/" id ".txt"
  }
  file != "" { print > file }
' "$TMP/subwayrat.txt"

[[ -d "$CHECKED_FAMILIES" ]] || fail "missing checked family receipts: $CHECKED_FAMILIES"
for checked in "$CHECKED_FAMILIES"/*.txt; do
  name="$(basename "$checked")"
  [[ -f "$TMP/families/$name" ]] || fail "adapter receipt missing for family $name"
  cmp "$checked" "$TMP/families/$name" \
    || fail "adapter receipt differs for family $name"
done

generated="$(find "$TMP/families" -maxdepth 1 -name '*.txt' | wc -l | tr -d ' ')"
checked_count="$(find "$CHECKED_FAMILIES" -maxdepth 1 -name '*.txt' | wc -l | tr -d ' ')"
[[ "$generated" -eq 10 ]] || fail "expected 10 family receipts, found $generated"
[[ "$checked_count" -eq 10 ]] || fail "expected 10 checked family receipts, found $checked_count"

cmp "$CHECKED_MOUNTED" "$TMP/mounted-family-cells.tsv" \
  || fail 'checked mounted family coverage differs from the rail'
cmp "$CHECKED_ICED_TABLE" "$TMP/iced-virtualized-table-scroll-receipt.txt" \
  || fail 'checked Iced virtualized-table receipt differs from the adapter'

complete_cells="$(awk -F '\t' 'NR > 1 && $3 == "complete"' "$CHECKED_MOUNTED" | wc -l | tr -d ' ')"
partial_cells="$(awk -F '\t' 'NR > 1 && $3 == "partial"' "$CHECKED_MOUNTED" | wc -l | tr -d ' ')"
[[ "$complete_cells" -eq 20 ]] \
  || fail "expected 20 mounted cells with checked receipts, found $complete_cells"
[[ "$partial_cells" -eq 10 ]] \
  || fail "expected 10 partial mounted cells, found $partial_cells"
awk -F '\t' 'NR > 1 && $3 == "complete" && $4 == "-" { exit 1 }' "$CHECKED_MOUNTED" \
  || fail 'a complete mounted cell has no checked receipt'
awk -F '\t' 'NR > 1 && $3 == "partial" && $4 != "-" { exit 1 }' "$CHECKED_MOUNTED" \
  || fail 'a partial mounted cell cites a receipt'
awk -F '\t' 'NR > 1 && $3 == "partial" && $5 == "-" { exit 1 }' "$CHECKED_MOUNTED" \
  || fail 'a partial mounted cell has no next action'
for cell in \
  $'headless.dialog.v1\tmeteorite.chromium-linux\tcomplete\tmounted-dialog.meteorite-chromium.v1\t-' \
  $'headless.menu.v1\tmeteorite.chromium-linux\tcomplete\tmounted-menu.meteorite-chromium.v1\t-' \
  $'headless.command-palette.v1\tmeteorite.chromium-linux\tcomplete\tmounted-command-palette.meteorite-chromium.v1\t-' \
  $'headless.tree.v1\tmeteorite.chromium-linux\tcomplete\tmounted-tree.meteorite-chromium.v1\t-' \
  $'headless.dialog.v1\tsubwayrat.linux-pty\tcomplete\tmounted-dialog.subwayrat-pty.v1\t-' \
  $'headless.menu.v1\tsubwayrat.linux-pty\tcomplete\tmounted-menu.subwayrat-pty.v1\t-' \
  $'headless.listbox.v1\tsubwayrat.linux-pty\tcomplete\tmounted-listbox.subwayrat-pty.v1\t-' \
  $'headless.command-palette.v1\tsubwayrat.linux-pty\tcomplete\tmounted-command-palette.subwayrat-pty.v1\t-' \
  $'headless.tree.v1\tsubwayrat.linux-pty\tcomplete\tmounted-tree.subwayrat-pty.v1\t-' \
  $'headless.docking-split-pane.v1\tsubwayrat.linux-pty\tcomplete\tmounted-docking.subwayrat-pty.v1\t-' \
  $'headless.notifications-activity.v1\tsubwayrat.linux-pty\tcomplete\tmounted-notifications.subwayrat-pty.v1\t-' \
  $'headless.date-time-validated.v1\tsubwayrat.linux-pty\tcomplete\tmounted-date-time-validated.subwayrat-pty.v1\t-' \
  $'headless.dialog.v1\ticed.tiny-skia-offscreen\tcomplete\tmounted-dialog.iced-tiny-skia.v1\t-' \
  $'headless.menu.v1\ticed.tiny-skia-offscreen\tcomplete\tmounted-menu.iced-tiny-skia.v1\t-' \
  $'headless.listbox.v1\ticed.tiny-skia-offscreen\tcomplete\tmounted-listbox.iced-tiny-skia.v1\t-' \
  $'headless.command-palette.v1\ticed.tiny-skia-offscreen\tcomplete\tmounted-command-palette.iced-tiny-skia.v1\t-' \
  $'headless.tree.v1\ticed.tiny-skia-offscreen\tcomplete\tmounted-tree.iced-tiny-skia.v1\t-' \
  $'headless.date-time-validated.v1\ticed.tiny-skia-offscreen\tcomplete\tmounted-date-time-validated.iced-tiny-skia.v1\t-'; do
  grep -qF "$cell" "$CHECKED_MOUNTED" \
    || fail "the checked mounted cell is not published: $cell"
done
grep -q $'headless.virtualized-table.v1\ticed.tiny-skia-offscreen\tpartial\t-' "$CHECKED_MOUNTED" \
  || fail 'the unmounted Iced table is not published partial'

if rg -n '/home/|/tmp/|timestamp|process_output|screenshot' \
  "$CHECKED" "$CHECKED_MOUNTED" "$CHECKED_ICED_TABLE" \
  "$ROOT"/docs/generated/headless/mounted-*-subwayrat-pty-receipt.txt \
  "$ROOT"/docs/generated/headless/mounted-*-iced-tiny-skia-receipt.txt; then
  fail 'private, volatile, or raw runtime material entered a checked receipt'
fi

# A removed family section is the RED case: the missing adapter receipt must be
# named, not silently compared against the remaining nine.
awk '
  $0 == "family=headless.tree.v1" { skipping = 1; next }
  skipping && /^family=/ { skipping = 0 }
  !skipping { print }
' "$TMP/subwayrat.txt" > "$TMP/missing-tree.txt"
if cmp -s "$CHECKED" "$TMP/missing-tree.txt"; then
  fail 'a missing family receipt was accepted'
fi
if cmp -s "$TMP/families/headless.tree.v1.txt" "$TMP/missing-tree.txt"; then
  fail 'a missing Tree adapter receipt compared equal'
fi

echo "headless Core 10 conformance passed: 3 stacks, 10 families, checked receipts, 6 Iced mounted receipts"
