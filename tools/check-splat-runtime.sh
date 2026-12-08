#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
MODE="${1:-policy}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/splat-runtime}"
TMP="$TARGET/check"
RECEIPT="$ROOT/docs/generated/splat/terminal-runtime-receipt.txt"
CAPABILITY="$ROOT/docs/generated/splat/backend-capability-receipt.txt"
mkdir -p "$TMP"

fail() { printf 'splat-runtime conformance error: %s\n' "$*" >&2; exit 65; }
[[ "$MODE" == policy || "$MODE" == runtime ]] || fail 'expected policy or runtime mode'
for command_name in cargo rg; do
  command -v "$command_name" >/dev/null 2>&1 || fail "missing prerequisite $command_name"
done
[[ -f "$RECEIPT" ]] || fail "missing checked receipt $RECEIPT"
[[ -f "$CAPABILITY" ]] || fail "missing backend capability receipt $CAPABILITY"

rg -q '^schema=rats\.splat-backend-capability\.v1$' "$CAPABILITY" \
  || fail 'capability schema missing'
rg -q '^core_sh_degrees=0-3$' "$CAPABILITY" || fail 'SH degree range mismatch'
rg -q '^target_caps=terminal=16384,web=1048576,desktop=5000000$' "$CAPABILITY" \
  || fail 'target cap roster mismatch'
rg -q '^gpu_sort=stable-radix-bitonic-cpu-selectable$' "$CAPABILITY" \
  || fail 'GPU sort availability claim mismatch'
rg -q '^gpu_sh=degrees-0-3-iced-only$' "$CAPABILITY" || fail 'GPU SH claim mismatch'
rg -q '^gpu_raster=offscreen-2m-mesh-and-64k-soft-recorded$' "$CAPABILITY" \
  || fail 'GPU raster receipt claim missing'
rg -q '^met_soft_triangle=glsl-window-relu-phi-sigma$' "$CAPABILITY" \
  || fail 'met-splat soft-triangle window claim missing'
rg -q '^scene_licence=in-repo-mit-no-downloaded-assets$' "$CAPABILITY" \
  || fail 'scene-licence claim missing'
rg -q '^chunked_partitioning=unavailable-per-primitive-culling-only$' "$CAPABILITY" \
  || fail 'chunked partitioning decision missing'
rg -q '^iced_gpu_path=none$' "$CAPABILITY" || fail 'iced GPU receipt mismatch'
rg -q '^met_webgl2_sh_degree=0$' "$CAPABILITY" || fail 'met WebGL2 SH receipt mismatch'
rg -q '^sog=unavailable-no-webp-decoder$' "$CAPABILITY" || fail 'SOG decision missing'
rg -q '^webp_export=unavailable-png-handoff$' "$CAPABILITY" || fail 'WebP decision missing'
rg -q '^measured_5m_lod_budget=recorded-in-benchmark-receipt$' "$CAPABILITY" \
  || fail 'measured 5M LOD budget must point at the benchmark receipt'
rg -q '^measured_2m_triangle_budget=recorded-in-benchmark-receipt$' "$CAPABILITY" \
  || fail 'measured 2M triangle budget must point at the benchmark receipt'
rg -q '^benchmark_receipt=docs/generated/splat/benchmark-receipt\.txt$' "$CAPABILITY" \
  || fail 'benchmark receipt path missing from the capability receipt'
rg -q '^benchmark_grade=single-local-release-observation$' "$CAPABILITY" \
  || fail 'benchmark evidence grade mismatch'

for crate in splat-core rat-splat; do
  cargo fmt --check -p "$crate" >/dev/null || fail "crate $crate is not rustfmt-clean"
done
cargo test -p splat-core -p rat-image -p rat-splat >/dev/null \
  || fail 'splat-core, rat-image or rat-splat tests failed'
cargo test -p rat-showcase --bin rat-showcase splat >/dev/null \
  || fail 'rat-showcase splat receipt tests failed'

rg -q '^schema=rats\.splat-terminal-runtime\.v2$' "$RECEIPT" || fail 'receipt schema missing'
rg -q '^target=subwayrat\.linux-pty$' "$RECEIPT" || fail 'receipt target mismatch'
rg -q '^adapter=rat-showcase\.splat\.v2$' "$RECEIPT" || fail 'receipt adapter mismatch'
rg -q '^fixtures=gaussian-cloud-96,soft-triangle-cloud-24,triangle-mesh-12$' "$RECEIPT" \
  || fail 'receipt fixture roster mismatch'
rg -q '^cell_size=[1-9][0-9]*x[1-9][0-9]*$' "$RECEIPT" || fail 'receipt cell size missing'
rg -q '^pixel_size=[1-9][0-9]*x[1-9][0-9]*$' "$RECEIPT" || fail 'receipt pixel size missing'
rg -q '^camera_steps=initial,orbit-left,zoom-in,reset$' "$RECEIPT" || fail 'camera steps missing'
for fixture in gaussian-cloud-96 soft-triangle-cloud-24 triangle-mesh-12; do
  rg -q "^fixture_hashes=${fixture}:[0-9a-f]{64}(,[0-9a-f]{64}){3}$" "$RECEIPT" \
    || fail "missing frame hashes for $fixture"
done
[[ "$(rg -c '^fixture_hashes=' "$RECEIPT")" -eq 3 ]] || fail 'unexpected fixture hash rows'
rg -q '^renders=12$' "$RECEIPT" || fail 'render count mismatch'
rg -q '^protocol=half-block-truecolor$' "$RECEIPT" || fail 'half-block protocol missing'
rg -q '^image_path=rat-image-checked$' "$RECEIPT" \
  || fail 'splat image path is not the checked rat-image boundary'
rg -q '^image_bounds=[1-9][0-9]*x[1-9][0-9]*c$' "$RECEIPT" || fail 'image bounds missing'
rg -q '^image_protocols=kitty,iterm2,sixel$' "$RECEIPT" || fail 'image protocol roster mismatch'
rg -q '^image_limits=conservative$' "$RECEIPT" || fail 'image limit profile missing'
rg -q '^image_fallback=none-protocol-or-refused$' "$RECEIPT" \
  || fail 'image fallback policy missing'
for fixture in gaussian-cloud-96 soft-triangle-cloud-24 triangle-mesh-12; do
  rg -q "^fixture_prepared=${fixture}:kitty:[0-9a-f]{64},iterm2:[0-9a-f]{64},sixel:[0-9a-f]{64}$" \
    "$RECEIPT" || fail "missing prepared image hashes for $fixture"
done
[[ "$(rg -c '^fixture_prepared=' "$RECEIPT")" -eq 3 ]] || fail 'unexpected prepared image rows'
rg -q '^rendering=update-path$' "$RECEIPT" || fail 'update-path claim missing'
rg -q '^blended=front-to-back-alpha$' "$RECEIPT" || fail 'blended path claim missing'
rg -q '^opaque=z-buffer-unsorted$' "$RECEIPT" || fail 'opaque mesh path claim missing'
rg -q '^cleanup=pass$' "$RECEIPT" || fail 'cleanup is not recorded'
rg -q '^evidence_grade=mounted-terminal-runtime$' "$RECEIPT" || fail 'evidence grade missing'
rg -q '^visual_grade=approximate-or-static$' "$RECEIPT" || fail 'visual grade overclaims fidelity'
rg -q '^body_hash=[0-9a-f]{64}$' "$RECEIPT" || fail 'body hash missing'

if rg -n '/home/|/tmp/|timestamp|elapsed|credential|environment' "$RECEIPT"; then
  fail 'private, volatile, or ambient material entered the splat receipt'
fi
if rg -n 'SystemTime|Instant::now|thread_rng|rand::|std::env' \
  "$ROOT/splat/crates/splat-core/src" "$ROOT/subwayrat/crates/rat-splat/src"; then
  fail 'clock, RNG, or environment authority entered the renderer-neutral core'
fi

if [[ "$MODE" == runtime ]]; then
  command -v script >/dev/null 2>&1 || fail 'runtime mode requires util-linux script'
  cargo build -p rat-showcase >/dev/null || fail 'rat-showcase binary build failed'
  binary="$TARGET/debug/rat-showcase"
  [[ -x "$binary" ]] || fail "missing rat-showcase binary at $binary"
  for run in one two; do
    rm -f "$TMP/terminal-$run.txt"
    script -qefc "stty rows 24 cols 80; $binary --splat-receipt $TMP/terminal-$run.txt" \
      /dev/null >/dev/null
  done
  cmp "$TMP/terminal-one.txt" "$TMP/terminal-two.txt" || fail 'repeated PTY receipts differ'
  cmp "$RECEIPT" "$TMP/terminal-one.txt" || fail 'checked receipt is stale'
  [[ "$(sed -n 's/^cell_size=//p' "$TMP/terminal-one.txt")" == "80x24" ]] \
    || fail 'PTY receipt did not observe the pinned cell grid'

  regular="$TMP/terminal-regular-file.txt"
  rm -f "$regular"
  if "$binary" --splat-receipt "$regular" >/dev/null 2>&1; then
    fail 'regular-file splat run unexpectedly passed'
  fi
  [[ ! -e "$regular" ]] || fail 'failed splat run published stale evidence'
  if "$binary" --splat-receipt >/dev/null 2>&1; then
    fail 'splat receipt without an output path unexpectedly passed'
  fi
  if "$binary" --splat extra >/dev/null 2>&1; then
    fail 'splat with an extra argument unexpectedly passed'
  fi
fi

printf 'splat-runtime %s conformance: pass (half-block PTY receipt and checked rat-image presentation)\n' "$MODE"
