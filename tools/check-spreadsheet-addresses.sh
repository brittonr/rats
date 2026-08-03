#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
CRATE="$ROOT/subwayrat/crates/rat-spreadsheet"
COORDINATE="$CRATE/src/spreadsheet/coordinate.rs"
COORDINATE_TYPES="$CRATE/src/spreadsheet/coordinate/types.rs"
EVIDENCE="$ROOT/docs/generated/spreadsheet-addresses"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/spreadsheet-addresses}"

for file in inventory.tsv compatibility.tsv receipt.txt; do
  test -s "$EVIDENCE/$file" || { echo "missing spreadsheet address evidence: $file" >&2; exit 1; }
done

awk -F '\t' '
  NR == 1 { if ($0 != "area\tbefore\tafter\tclassification\tconversion_or_bound") exit 1; next }
  NF != 5 || $1 == "" || $2 == "" || $3 == "" || $4 == "" || $5 == "" { exit 1 }
  { seen[$4] = 1 }
  END {
    required[1]="logical-address"; required[2]="logical-range"; required[3]="logical-index-count";
    required[4]="logical-sum-target"; required[5]="compatibility-ingestion";
    required[6]="terminal-geometry"; required[7]="local-iteration"; required[8]="storage-representation";
    for (i in required) if (!seen[required[i]]) exit 1
  }
' "$EVIDENCE/inventory.tsv"

awk -F '\t' 'NR == 1 { if ($0 != "surface\tbefore\treplacement\tbehavior") exit 1; next }
  NF != 4 || $1 == "" || $2 == "" || $3 == "" || $4 == "" { exit 1 }
  END { if (NR < 12) exit 1 }
' "$EVIDENCE/compatibility.tsv"

for marker in 'coordinate_type!(RowIndex)' 'coordinate_type!(ColumnIndex)' \
  'coordinate_type!(RowCount)' 'coordinate_type!(ColumnCount)' \
  'pub struct CellAddr' 'pub struct CellRange' 'pub enum A1ParseError'; do
  if ! rg -Fq "$marker" "$COORDINATE" "$COORDINATE_TYPES"; then
    echo "missing typed address marker: $marker" >&2
    exit 1
  fi
done
for marker in 'pub enum HeaderTarget' 'Row(crate::RowIndex)' 'Column(crate::ColumnIndex)'; do
  rg -Fq "$marker" "$CRATE/src/render/chrome/commands.rs" || { echo "missing typed header target marker: $marker" >&2; exit 1; }
done

if rg -n 'pub (col|row): (usize|u64)|pub (index|col|row): u64|HashMap<u64, ValidatorCallback>|pub kind: super::HeaderAffordanceKind' \
  "$COORDINATE" "$COORDINATE_TYPES" "$CRATE/src/render/model.rs" "$CRATE/src/render/chrome/commands.rs"; then
  echo "raw public spreadsheet coordinate or split header target re-entered a typed boundary" >&2
  exit 1
fi
if rg -n '(min|clamp)\(u64::from\(u16::MAX\)\)|value\.min\(u64::from\(u16::MAX\)\)' \
  "$COORDINATE" "$COORDINATE_TYPES" "$CRATE/src/render/model.rs" "$CRATE/src/nav.rs"; then
  echo "logical coordinate ingestion silently clamps to renderer geometry" >&2
  exit 1
fi

mkdir -p "$TARGET/compile-fail/src"
cat > "$TARGET/compile-fail/Cargo.toml" <<TOML
[package]
name = "spreadsheet-address-compile-fail"
version = "0.0.0"
edition = "2024"

[dependencies]
rat-spreadsheet = { path = "$CRATE" }

[workspace]
TOML

expect_compile_fail() {
  local name="$1"
  local expected="$2"
  cat > "$TARGET/compile-fail/src/main.rs"
  if (cd "$TARGET/compile-fail" && cargo check --quiet >"$TARGET/$name.log" 2>&1); then
    echo "compile-fail fixture unexpectedly compiled: $name" >&2
    exit 1
  fi
  rg -q "$expected" "$TARGET/$name.log" || {
    echo "compile-fail fixture produced the wrong diagnostic: $name" >&2
    cat "$TARGET/$name.log" >&2
    exit 1
  }
}

expect_compile_fail axis-swap 'expected `ColumnIndex`, found `RowIndex`' <<'RS'
use rat_spreadsheet::{CellAddr, ColumnIndex, RowIndex};
fn main() {
    let row = RowIndex::try_from(1_u64).unwrap();
    let column = ColumnIndex::try_from(2_u64).unwrap();
    let _ = CellAddr::new(row, column);
}
RS
expect_compile_fail count-swap 'expected `ColumnCount`, found `RowCount`' <<'RS'
use rat_spreadsheet::{ColumnCount, Grid, RowCount};
fn main() {
    let rows = RowCount::try_from(2_u64).unwrap();
    let columns = ColumnCount::try_from(3_u64).unwrap();
    let _ = Grid::new(rows, columns);
}
RS
expect_compile_fail metadata-axis 'expected `ColumnIndex`, found `RowIndex`' <<'RS'
use rat_spreadsheet::{ColumnCount, RowCount, RowIndex, SpreadsheetState};
fn main() {
    let mut state = SpreadsheetState::new(
        ColumnCount::try_from(2_u64).unwrap(),
        RowCount::try_from(2_u64).unwrap(),
    );
    state.set_col_width(RowIndex::try_from(0_u64).unwrap(), 8);
}
RS
expect_compile_fail header-axis 'expected `ColumnIndex`, found `RowIndex`' <<'RS'
use rat_spreadsheet::{ColumnIndex, RowIndex};
use rat_spreadsheet::render::HeaderTarget;
fn main() {
    let _: HeaderTarget = HeaderTarget::Column(RowIndex::try_from(0_u64).unwrap());
}
RS

inventory_sha="$(sha256sum "$EVIDENCE/inventory.tsv" | awk '{print $1}')"
compatibility_sha="$(sha256sum "$EVIDENCE/compatibility.tsv" | awk '{print $1}')"
source_sha="$(cat "$COORDINATE" "$COORDINATE_TYPES" | sha256sum | awk '{print $1}')"
expected="$(printf 'profile=spreadsheet-addresses\ninventory_sha256=%s\ncompatibility_sha256=%s\ncoordinate_source_sha256=%s\ncompile_fail_fixtures=4\n' "$inventory_sha" "$compatibility_sha" "$source_sha")"
actual="$(cat "$EVIDENCE/receipt.txt")"
if [[ "$actual" != "$expected" ]]; then
  echo "spreadsheet address receipt is stale" >&2
  diff -u <(printf '%s\n' "$actual") <(printf '%s\n' "$expected") >&2 || true
  exit 1
fi

echo "typed spreadsheet addresses, ranges, state keys, and header targets passed"
