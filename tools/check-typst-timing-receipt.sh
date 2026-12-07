#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/typst-timing}"
TMP="$TARGET/check"
RECEIPT="$ROOT/docs/generated/typst/timing-receipt.txt"
mkdir -p "$TMP"

fail() { printf 'typst-timing conformance error: %s\n' "$*" >&2; exit 65; }
command -v cargo >/dev/null 2>&1 || fail 'missing prerequisite cargo'
[[ -f "$RECEIPT" ]] || fail "missing checked receipt $RECEIPT"
rg -q '^schema=rats\.typst-timing\.v1$' "$RECEIPT" || fail 'receipt schema missing'
rg -q '^viewport=80x24$' "$RECEIPT" || fail 'receipt viewport mismatch'
rg -q '^claim=single-local-observation-not-a-performance-budget$' "$RECEIPT" \
  || fail 'receipt claim missing'
[[ "$(rg -c '^fixture=' "$RECEIPT")" -eq 2 ]] || fail 'expected small and large fixture rows'
rg -q '^fixture=small pages=1 compile_us=[1-9][0-9]* raster_us=[1-9][0-9]* ' "$RECEIPT" \
  || fail 'small fixture row is incomplete'
rg -q '^fixture=large pages=([2-9]|[1-9][0-9]+) compile_us=[1-9][0-9]* raster_us=[1-9][0-9]* ' "$RECEIPT" \
  || fail 'large fixture is not multi-page'
rg -q ' content_hash=[0-9a-f]{64}$' "$RECEIPT" || fail 'receipt content hash missing'
if rg -n '/home/|/tmp/|timestamp|elapsed|credential|environment' "$RECEIPT"; then
  fail 'private, volatile, or ambient material entered the timing receipt'
fi

echo '== typst-timing: receipt structure =='
cargo test --offline -p rat-typst --features compiler --test timing_receipt \
  | tee "$TMP/receipt-test.log" >/dev/null
rg -q 'test result: ok\.' "$TMP/receipt-test.log" || fail 'timing receipt test did not pass'

echo '== typst-timing: regenerate and compare deterministic fields =='
CARGO_TARGET_DIR="$TARGET" cargo run --offline -p rat-typst --features compiler \
  --example typst_timing >"$TMP/receipt.txt" 2>"$TMP/example.log" \
  || fail 'timing example failed'
normalize() {
  sed -E 's/ compile_us=[0-9]+ raster_us=[0-9]+ / compile_us=<measured> raster_us=<measured> /' "$1"
}
diff <(normalize "$RECEIPT") <(normalize "$TMP/receipt.txt") \
  || fail 'checked receipt is stale; regenerate it with the documented example command'

printf 'typst-timing conformance: pass (80x24 small/large compile and raster receipt)\n'
