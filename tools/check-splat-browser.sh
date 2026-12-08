#!/usr/bin/env bash
# met-splat (#32) conformance: model/component policy plus the mounted-browser
# runtime receipt.
#
# policy:
#   - formatting and host tests for met-splat and met-showcase
#   - the wasm32 component check
#   - the checked receipt shape, with an assertion on every fact
#   - a denylist for private or volatile material in the receipt
#
# runtime (exact build commands):
#   (cd meteorite/crates/met-showcase && dx build --platform web)
#   (cd meteorite/crates/met-showcase && dx build --platform web --no-default-features --features web)
#   browser-effects-harness <dist> "$CHROME_BIN" splat <result>   (twice, cmp)
#
# The two dx builds produce the size delta recorded in
# docs/generated/splat/browser-runtime-receipt.json: the default build mounts
# the splat demo, the baseline build compiles it out with
# `--no-default-features --features web`.
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
MODE="${1:-policy}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/splat-browser}"
TMP="$TARGET/check"
HARNESS_MANIFEST="$ROOT/tools/browser-accessibility-harness/Cargo.toml"
HASH_BIN="$TARGET/harness/debug/browser-effects-harness"
RECEIPT="$ROOT/docs/generated/splat/browser-runtime-receipt.json"
SHOWCASE="$ROOT/meteorite/crates/met-showcase"
mkdir -p "$TMP"

fail() { printf 'splat browser conformance error: %s\n' "$*" >&2; exit 65; }
[[ "$MODE" == policy || "$MODE" == runtime ]] || fail 'expected policy or runtime mode'
for command_name in cargo jq rg cmp awk find; do
  command -v "$command_name" >/dev/null 2>&1 || fail "missing prerequisite $command_name"
done
[[ -f "$RECEIPT" ]] || fail "missing checked artifact $RECEIPT"

cargo fmt --check -p met-splat -p met-showcase
cargo test --offline -p met-splat
cargo test --offline -p met-showcase
cargo check --offline -p met-splat --target wasm32-unknown-unknown
CARGO_TARGET_DIR="$TARGET/harness" cargo build --quiet --manifest-path "$HARNESS_MANIFEST" --bin browser-effects-harness

jq -e '
  (.body | keys | sort) == ["browser_product", "facts", "nonclaims", "protocol_version", "scenario", "schema", "target"]
  and .body.schema == "rats.splat-browser-runtime.v1"
  and .body.scenario == "splat"
  and .body.target == "meteorite.chromium-linux"
  and .body.browser_product == "Chrome/149.0.7827.53"
  and .body.protocol_version == "1.3"
  and (.body.nonclaims | type) == "array" and (.body.nonclaims | length) == 4
  and (.body.nonclaims | index("software-readback-bound-not-a-display-frame-budget")) != null
  and (.body.nonclaims | index("webgl2-not-webgl1-only")) != null
  and (.body.nonclaims | index("242-triangle-mesh-not-2m-scene")) != null
  and (.body.nonclaims | index("mixed-primitive-set-order-not-claimed")) != null
  and (.body.facts | keys | sort) == [
    "canvas2d_fallback", "context_loss", "context_restore", "cpu_orders",
    "distinct_colors", "frame_gap_frames", "frame_gap_max_ms", "frame_gap_p95_ms",
    "frame_work_ms_max", "keyboard_orbit", "keyboard_zoom", "listener_delta",
    "mesh_canvas2d_fallback", "mesh_distinct_colors", "mesh_frame_under_100ms",
    "mesh_mode", "mesh_orbit", "mesh_pixels_non_background",
    "order_parity", "pixels_non_background", "project_ms_max", "render_path",
    "soft_canvas2d_fallback", "soft_distinct_colors",
    "soft_frame_under_100ms", "soft_mode", "soft_orbit", "soft_pixels_non_background",
    "sort_delivery_ms_max", "sort_keys_ms_max", "unmount_clean", "upload_ms_max",
    "wasm_baseline_bytes", "wasm_bytes", "wasm_delta_bytes",
    "webgl2", "webgl_adapter", "worker_orders", "worker_sort_ms_max"
  ]
  and .body.facts.webgl2 == true
  and (.body.facts.webgl_adapter | type) == "string" and (.body.facts.webgl_adapter | length) > 0
  and .body.facts.canvas2d_fallback == true
  and .body.facts.mesh_canvas2d_fallback == true
  and .body.facts.soft_canvas2d_fallback == true
  and .body.facts.mesh_mode == "webgl2-indexed-depth-test"
  and .body.facts.soft_mode == "glsl-relu-phi-sigma"
  and .body.facts.mesh_orbit == true
  and .body.facts.soft_orbit == true
  and .body.facts.mesh_frame_under_100ms == true
  and .body.facts.soft_frame_under_100ms == true
  and (.body.facts.mesh_pixels_non_background | type) == "number" and .body.facts.mesh_pixels_non_background > 0
  and (.body.facts.mesh_distinct_colors | type) == "number" and .body.facts.mesh_distinct_colors > 0
  and (.body.facts.soft_pixels_non_background | type) == "number" and .body.facts.soft_pixels_non_background > 0
  and (.body.facts.soft_distinct_colors | type) == "number" and .body.facts.soft_distinct_colors > 0
  and .body.facts.keyboard_orbit == true
  and .body.facts.keyboard_zoom == true
  and (.body.facts.frame_gap_frames | type) == "number" and .body.facts.frame_gap_frames > 0
  and (.body.facts.frame_gap_max_ms | type) == "number" and .body.facts.frame_gap_max_ms > 0
  and (.body.facts.frame_gap_p95_ms | type) == "number"
  and .body.facts.frame_gap_p95_ms >= 0
  and .body.facts.frame_gap_p95_ms <= .body.facts.frame_gap_max_ms
  and .body.facts.frame_gap_p95_ms <= 16
  # The #32 one-frame criterion: the whole animation-frame callback and the
  # sort-response task must each stay inside one 60 Hz frame. The values are
  # rounded up to an 8 ms grid, so 16 is a true bound on the raw maximum.
  and .body.facts.render_path == "gpu-transform"
  and (.body.facts.frame_work_ms_max | type) == "number" and .body.facts.frame_work_ms_max <= 16
  and (.body.facts.sort_delivery_ms_max | type) == "number" and .body.facts.sort_delivery_ms_max <= 16
  and (.body.facts.project_ms_max | type) == "number" and .body.facts.project_ms_max <= 16
  and (.body.facts.upload_ms_max | type) == "number" and .body.facts.upload_ms_max <= 16
  and (.body.facts.sort_keys_ms_max | type) == "number" and .body.facts.sort_keys_ms_max <= 16
  # A non-zero worker maximum proves the key build and sort ran off-thread.
  and (.body.facts.worker_sort_ms_max | type) == "number" and .body.facts.worker_sort_ms_max > 0
  and (.body.facts.worker_orders | type) == "number" and .body.facts.worker_orders > 0
  and .body.facts.cpu_orders == 0
  and .body.facts.order_parity == "worker-equals-cpu"
  and .body.facts.context_loss == "painted-canvas2d"
  and .body.facts.context_restore == "webgl2-remounted-once"
  and .body.facts.listener_delta == 0
  and .body.facts.unmount_clean == true
  and (.body.facts.pixels_non_background | type) == "number" and .body.facts.pixels_non_background > 0
  and (.body.facts.distinct_colors | type) == "number" and .body.facts.distinct_colors > 0
  and (.body.facts.wasm_bytes | type) == "number" and .body.facts.wasm_bytes > 0
  and (.body.facts.wasm_baseline_bytes | type) == "number" and .body.facts.wasm_baseline_bytes > 0
  and .body.facts.wasm_delta_bytes == (.body.facts.wasm_bytes - .body.facts.wasm_baseline_bytes)
  and .body.facts.wasm_delta_bytes > 0
  and (.artifact_hash | test("^[0-9a-f]{64}$"))
' "$RECEIPT" >/dev/null || fail 'checked receipt is incomplete or overclaims a runtime fact'

if rg -n '/home/|/tmp/|filename|timestamp|process id|pid[":= ]|screenshot|data:image|raw (DOM|markup|terminal)|<html|<!doctype|user-data-dir' "$RECEIPT"; then
  fail 'checked receipt carries private or volatile material'
fi
if rg -n '[A-Za-z0-9+/]{200,}={0,2}' "$RECEIPT"; then
  fail 'checked receipt carries an embedded blob'
fi

rg -q '__rats_splat_probe' "$ROOT/meteorite/crates/met-splat/src/probe.rs" || fail 'probe surface missing'
rg -q 'SOFT_TRIANGLE_FRAGMENT' "$ROOT/meteorite/crates/met-splat/src/webgl.rs" || fail 'GLSL soft-triangle window missing'
rg -q 'met-splat-soft-triangles' "$ROOT/meteorite/crates/met-showcase/src/splat.rs" || fail 'soft-triangle canvas id missing'
rg -q 'met-splat-mesh' "$ROOT/meteorite/crates/met-showcase/src/splat.rs" || fail 'opaque-mesh canvas id missing'
rg -q 'splat_1m=1' "$ROOT/meteorite/crates/met-showcase/src/splat.rs" || fail '1M query flag missing'
rg -q 'met-splat-gaussians-1m' "$ROOT/meteorite/crates/met-showcase/src/splat.rs" || fail '1M canvas id missing'
rg -q 'worker_order_covers_first_set' "$ROOT/meteorite/crates/met-splat/src/model.rs" || fail 'worker order fast path missing'
rg -q 'webglcontextlost' "$ROOT/meteorite/crates/met-splat/src/probe.rs" || fail 'context loss listener missing'
rg -q 'revoke_object_url' "$ROOT/meteorite/crates/met-splat/src/worker.rs" || fail 'worker URL revocation missing'

if [[ "$MODE" == runtime ]]; then
  [[ -n "${CHROME_BIN:-}" && -x "${CHROME_BIN}" ]] || fail 'CHROME_BIN must point at the pinned browser for runtime mode'
  # A release wasm bundle is the one a visitor loads, so both sides of the size
  # delta are release builds. The dist is cleared first because dx keeps
  # content-hashed assets from earlier builds in it.
  rm -rf "$TARGET/browser/dx/met-showcase/release"
  (
    cd "$SHOWCASE"
    CARGO_TARGET_DIR="$TARGET/browser" dx build --release --platform web
  )
  dist="$TARGET/browser/dx/met-showcase/release/web/public"
  [[ -f "$dist/index.html" ]] || fail 'default dist missing after build'
  wasm_bytes="$(find "$dist" -type f -name '*.wasm' -printf '%s\n' | awk '{ total += $1 } END { print total + 0 }')"
  [[ "$wasm_bytes" -gt 0 ]] || fail 'default dist has no wasm module'

  for run in one two; do
    "$HASH_BIN" "$dist" "$CHROME_BIN" splat "$TMP/splat-$run.json"
  done
  cmp "$TMP/splat-one.json" "$TMP/splat-two.json"
  [[ "$("$HASH_BIN" --hash "$TMP/splat-one.json")" == "$("$HASH_BIN" --hash "$TMP/splat-two.json")" ]] \
    || fail 'two fresh harness runs disagree'

  # The baseline reuses the same target directory: only the feature set of
  # met-showcase changes, so cargo rebuilds that crate and relinks.
  rm -rf "$TARGET/browser/dx/met-showcase/release"
  (
    cd "$SHOWCASE"
    CARGO_TARGET_DIR="$TARGET/browser" dx build --release --platform web --no-default-features --features web
  )
  baseline_dist="$TARGET/browser/dx/met-showcase/release/web/public"
  [[ -f "$baseline_dist/index.html" ]] || fail 'baseline dist missing after build'
  wasm_baseline_bytes="$(find "$baseline_dist" -type f -name '*.wasm' -printf '%s\n' | awk '{ total += $1 } END { print total + 0 }')"
  [[ "$wasm_baseline_bytes" -gt 0 ]] || fail 'baseline dist has no wasm module'
  [[ "$wasm_bytes" -gt "$wasm_baseline_bytes" ]] || fail 'splat build did not grow the wasm bundle'

  jq --argjson wasm "$wasm_bytes" --argjson baseline "$wasm_baseline_bytes" '
    .facts.wasm_bytes = $wasm
    | .facts.wasm_baseline_bytes = $baseline
    | .facts.wasm_delta_bytes = ($wasm - $baseline)
  ' "$TMP/splat-one.json" >"$TMP/splat-body.json"

  jq -S . "$TMP/splat-body.json" >"$TMP/splat-fresh.json"
  jq -S .body "$RECEIPT" >"$TMP/splat-checked.json"
  cmp "$TMP/splat-fresh.json" "$TMP/splat-checked.json" \
    || fail 'fresh runtime body differs from the checked receipt'
  [[ "$("$HASH_BIN" --hash "$TMP/splat-body.json")" == "$(jq -r .artifact_hash "$RECEIPT")" ]] \
    || fail 'checked receipt artifact hash is stale'

  if "$HASH_BIN" "$TMP/missing-dist" "$CHROME_BIN" splat "$TMP/missing-result.json" >/dev/null 2>&1; then
    fail 'missing splat bundle unexpectedly passed'
  fi
  if "$HASH_BIN" "$dist" missing-splat-browser splat "$TMP/missing-browser.json" >/dev/null 2>&1; then
    fail 'missing splat browser unexpectedly passed'
  fi
  [[ ! -e "$TMP/missing-result.json" && ! -e "$TMP/missing-browser.json" ]] \
    || fail 'failed browser infrastructure published stale evidence'
fi

printf 'splat browser %s conformance: pass (exact Chrome identity, worker order parity, listener and wasm deltas recorded)\n' "$MODE"
