#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
MODE="${1:-policy}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/splat-bench}"
TMP="$TARGET/check"
RECEIPT="$ROOT/docs/generated/splat/benchmark-receipt.txt"
mkdir -p "$TMP"

fail() { printf 'splat-bench conformance error: %s\n' "$*" >&2; exit 65; }
[[ "$MODE" == policy || "$MODE" == bench ]] || fail 'expected policy or bench mode'
for command_name in cargo rg awk rustfmt; do
  command -v "$command_name" >/dev/null 2>&1 || fail "missing prerequisite $command_name"
done
[[ -f "$RECEIPT" ]] || fail "missing checked receipt $RECEIPT"

for line in \
  'schema=rats.splat-bench.v1' \
  'profile=release' \
  'target=x86_64-linux' \
  'backend=cpu' \
  'warmups=2' \
  'samples=9' \
  'sample_timeout_ms=5000' \
  'camera=orbit-default-z4-fov55' \
  'viewports=core-80x48,core-400x120,half-block-80x24,half-block-200x60' \
  'fixture=gaussian-cloud-100k seed=7 primitives=100000' \
  'fixture=gaussian-cloud-1m seed=7 primitives=1000000' \
  'fixture=gaussian-cloud-5m seed=7 primitives=5000000' \
  'fixture=soft-triangle-cloud-64k seed=11 primitives=65536' \
  'fixture=triangle-mesh-1001 seed=3 vertices=1002001 triangles=2000000' \
  'gpu_sort=stable-radix-parity-measured-in-iced-splat-gpu-tests' \
  'gpu_raster=offscreen-triangle-frames-in-gpu-receipt' \
  'lod_5m_frame_80x48=blocked-sample-timeout-5s' \
  'lod_5m_frame_400x120=blocked-sample-timeout-5s' \
  'webp_export=blocked-no-webp-encoder' \
  'sog_loader=blocked-no-webp-decoder' \
  'claim=single-local-observation-not-a-performance-budget'; do
  rg -Fqx "$line" "$RECEIPT" || fail "missing receipt line: $line"
done

for id in \
  sort-gaussians-100k \
  raster-gaussians-100k-80x48 \
  raster-gaussians-100k-400x120 \
  sort-gaussians-1m \
  raster-gaussians-1m-80x48 \
  raster-gaussians-1m-400x120 \
  sort-soft-triangles-64k \
  raster-soft-triangles-64k-80x48 \
  raster-soft-triangles-64k-400x120 \
  frame-soft-triangles-64k-80x24 \
  order-opaque-mesh-2m \
  raster-opaque-mesh-2m-80x48 \
  raster-opaque-mesh-2m-400x120 \
  frame-gaussians-1m-80x24 \
  frame-gaussians-1m-200x60 \
  sort-gaussians-5m \
  lod-gaussians-5m-400x120; do
  rg -q "^measurement=${id} " "$RECEIPT" || fail "missing measurement $id"
done
[[ "$(rg -c '^measurement=' "$RECEIPT")" -eq 17 ]] || fail 'unexpected measurement count'

awk '
  /^measurement=/ {
    delete field
    for (i = 1; i <= NF; i++) {
      split($i, pair, "=")
      field[pair[1]] = pair[2]
    }
    if (field["warmups"] != "2" || field["samples"] != "9") exit 1
    if (field["min_us"] + 0 <= 0) exit 1
    if (field["min_us"] + 0 > field["median_us"] + 0) exit 1
    if (field["median_us"] + 0 > field["p95_us"] + 0) exit 1
    if (field["p95_us"] + 0 > field["max_us"] + 0) exit 1
    if (length(field["semantic_hash"]) != 16) exit 1
    if (field["semantic_hash"] !~ /^[0-9a-f]+$/) exit 1
    if (field["coverage"] == "") exit 1
    rows++
  }
  END { if (rows != 17) exit 1 }
' "$RECEIPT" || fail 'measurement rows violate the bounded timing protocol'

if rg -n '/home/|/tmp/|timestamp|elapsed|hostname|rustc' "$RECEIPT"; then
  fail 'private, volatile, or ambient material entered the benchmark receipt'
fi

for file in \
  splat/crates/splat-core/src/fixture.rs \
  splat/crates/splat-core/tests/fixture_and_loaders.rs \
  subwayrat/crates/rat-splat/examples/splat_bench.rs \
  subwayrat/crates/rat-splat/tests/bench_receipt.rs; do
  rustfmt --check --edition 2024 "$ROOT/$file" >/dev/null \
    || fail "$file is not rustfmt-clean"
done
cargo test --offline -p splat-core --test fixture_and_loaders \
  extended_triangle_mesh_is_bounded_and_index_safe >/dev/null \
  || fail 'large triangle fixture test failed'
cargo test --offline -p rat-splat --test bench_receipt >/dev/null \
  || fail 'benchmark receipt structure test failed'

if [[ "$MODE" == bench ]]; then
  before="$(git hash-object "$RECEIPT")"
  CARGO_TARGET_DIR="$TARGET" cargo build --release --offline \
    -p rat-splat --example splat_bench >/dev/null || fail 'benchmark build failed'
  "$TARGET/release/examples/splat_bench" >"$TMP/current.txt" \
    || fail 'benchmark run failed'
  normalize() {
    sed -E 's/ (min_us|median_us|p95_us|max_us)=[0-9]+/ \1=<measured>/g' "$1"
  }
  diff <(normalize "$RECEIPT") <(normalize "$TMP/current.txt") \
    || fail 'checked receipt is stale; regenerate it with the documented example command'
  if "$TARGET/release/examples/splat_bench" 1 >/dev/null 2>&1; then
    fail 'a one-sample run unexpectedly produced a passing benchmark receipt'
  fi
  if "$TARGET/release/examples/splat_bench" 9 extra >/dev/null 2>&1; then
    fail 'an unexpected argument was accepted'
  fi
  [[ "$(git hash-object "$RECEIPT")" == "$before" ]] \
    || fail 'benchmark verification rewrote the checked receipt'
fi

printf 'splat-bench %s conformance: pass (CPU sort, raster, mesh and half-block receipt)\n' "$MODE"
