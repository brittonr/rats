#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

for command_name in cargo rustc rustfmt dx chromium git jq rg awk sort cmp; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "Meteorite showcase web runtime requires $command_name" >&2
    exit 65
  }
done

dioxus_version="$(awk -F '"' '/^dioxus = "/ { print $2; exit }' "$ROOT/meteorite/Cargo.toml")"
dx_version="$(dx --version | awk '{ print $2 }')"
if [[ -z "$dioxus_version" || "$dx_version" != "$dioxus_version" ]]; then
  echo "Meteorite showcase requires dx $dioxus_version, but the dev shell provides $dx_version" >&2
  exit 65
fi

TARGET="${CARGO_TARGET_DIR:-$ROOT/target/meteorite-showcase-web}"
CRATE="$ROOT/meteorite/crates/met-showcase"
DIST="$TARGET/dx/met-showcase/debug/web/public"
HARNESS_SOURCE="$ROOT/tools/meteorite-showcase-browser-smoke.rs"
HARNESS_BIN="$TARGET/meteorite-showcase-browser-smoke"
HARNESS_TESTS="$TARGET/meteorite-showcase-browser-smoke-tests"
ARTIFACTS="$TARGET/runtime-artifacts"
CHECKED_RECEIPT="$ROOT/docs/generated/meteorite-web-runtime/receipt.json"
TMP="$TARGET/runtime-check"
mkdir -p "$TARGET" "$TMP" "$ARTIFACTS" "$(dirname "$CHECKED_RECEIPT")"

rustfmt --edition 2024 --check "$HARNESS_SOURCE"
rustfmt --edition 2024 --check --config-path "$ROOT/meteorite/rustfmt.toml" \
  "$ROOT/meteorite/crates/met-showcase/src/main.rs"
cargo test --locked -p met-showcase
cargo check --locked --target wasm32-unknown-unknown -p met-showcase
rustc --edition=2024 --test "$HARNESS_SOURCE" -o "$HARNESS_TESTS"
"$HARNESS_TESTS"
rustc --edition=2024 "$HARNESS_SOURCE" -o "$HARNESS_BIN"
(
  cd "$CRATE"
  CARGO_TARGET_DIR="$TARGET" dx build --platform web
)

[[ -f "$DIST/index.html" ]] || { echo "Meteorite showcase bundle has no index.html" >&2; exit 1; }
[[ -f "$DIST/wasm/met-showcase_bg.wasm" ]] || { echo "Meteorite showcase bundle has no WASM" >&2; exit 1; }
[[ -f "$DIST/wasm/met-showcase.js" ]] || { echo "Meteorite showcase bundle has no JS glue" >&2; exit 1; }

normalize_scenario() {
  local dom="$1"
  local output="$2"
  rg -o 'data-(met-[a-z-]+|interaction-smoke|met-overlay-open-observed)="[^"]*"' "$dom" \
    | sort -u >"$output"
}

rm -rf "$ARTIFACTS"
for run in one two; do
  "$HARNESS_BIN" "$DIST" chromium "$ARTIFACTS/$run-render" render
  "$HARNESS_BIN" "$DIST" chromium "$ARTIFACTS/$run-interaction" enter
  normalize_scenario "$ARTIFACTS/$run-render/browser-smoke-dom.html" "$TMP/$run-render.txt"
  normalize_scenario "$ARTIFACTS/$run-interaction/browser-smoke-dom.html" "$TMP/$run-interaction.txt"
done
cmp "$TMP/one-render.txt" "$TMP/two-render.txt"
cmp "$TMP/one-interaction.txt" "$TMP/two-interaction.txt"

for marker in \
  'data-met-showcase-ready="true"' \
  'data-met-showcase-theme="light"' \
  'data-met-runtime-pointer="1"' \
  'data-met-runtime-keyboard="1"' \
  'data-met-runtime-tab="details"' \
  'data-met-runtime-dialog="closed"' \
  'data-met-runtime-rejected="0"' \
  'data-met-overlay-open-observed="true"'; do
  rg -F --quiet "$marker" "$ARTIFACTS/one-interaction/browser-smoke-dom.html" || {
    echo "Meteorite runtime evidence missed marker: $marker" >&2
    exit 1
  }
done

# Missing browser and missing bundle are typed non-passing infrastructure cases
# and must not leave a successful marker artifact.
rm -rf "$TMP/missing-browser" "$TMP/missing-bundle"
if "$HARNESS_BIN" "$DIST" missing-meteorite-browser "$TMP/missing-browser" render >/dev/null 2>&1; then
  echo "missing browser unexpectedly passed Meteorite runtime evidence" >&2
  exit 1
fi
if mkdir -p "$TMP/empty-dist" && "$HARNESS_BIN" "$TMP/empty-dist" chromium "$TMP/missing-bundle" render >/dev/null 2>&1; then
  echo "missing bundle unexpectedly passed Meteorite runtime evidence" >&2
  exit 1
fi
[[ ! -f "$TMP/missing-browser/browser-smoke-rendered.txt" ]] || {
  echo "failed browser run published success artifact" >&2
  exit 1
}

source_hash="$({
  git ls-files --cached --others --exclude-standard -- \
    meteorite/crates/met-showcase Cargo.toml Cargo.lock \
    tools/meteorite-showcase-browser-smoke.rs \
    tools/check-meteorite-showcase-web.sh
} | sort -u | while IFS= read -r path; do
  [[ -f "$path" ]] && printf '%s\t%s\n' "$(git hash-object -- "$path")" "$path"
done | git hash-object --stdin)"
command_text='cargo test -p met-showcase; cargo check --target wasm32-unknown-unknown -p met-showcase; dx build --platform web; exact Chromium render and interaction x2'
command_hash="$(printf '%s\n' "$command_text" | git hash-object --stdin)"
bundle_hash="$(find "$DIST" -type f -printf '%P\n' | sort | while IFS= read -r path; do
  printf '%s\t%s\n' "$(git hash-object -- "$DIST/$path")" "$path"
done | git hash-object --stdin)"
package_set_hash="$(awk -F '\t' '$1 == "meteorite-showcase-web" { print $7; exit }' docs/generated/host-portability-matrix/profiles.tsv)"
[[ -n "$package_set_hash" ]] || { echo "missing generated meteorite-showcase-web profile" >&2; exit 1; }
browser_version="$(chromium --version | awk '{$1=$1; print}')"
runner="$(rustc -vV | awk '/^host:/ { print $2 }')"
revision="$(git rev-parse HEAD)"

jq -nS \
  --arg source_hash "$source_hash" \
  --arg command_hash "$command_hash" \
  --arg bundle_hash "$bundle_hash" \
  --arg package_set_hash "$package_set_hash" \
  --arg browser "$browser_version" \
  --arg runner "$runner" \
  --arg revision "$revision" \
  '{
    schema: "rats.meteorite-showcase-web-runtime.v1",
    profile: "meteorite-showcase-web",
    package: "met-showcase",
    target: "wasm32-unknown-unknown",
    runner: $runner,
    browser: $browser,
    source_revision: $revision,
    source_hash: $source_hash,
    package_set_hash: $package_set_hash,
    command_id: "meteorite-showcase-web.v1",
    command_hash: $command_hash,
    bundle_hash: $bundle_hash,
    grades: {
      compile: "pass",
      bundle: "pass",
      mounted_render: "pass",
      interaction: "pass",
      console_runtime: "pass",
      cleanup: "pass"
    },
    scenarios: {
      theme: "dark-to-light",
      overlay: "open-observed-then-closed",
      keyboard: "enter-count-1",
      pointer: "click-count-1",
      selection: "details",
      rejected_disabled: "preserved-count-0"
    },
    limitations: [
      "not all components",
      "not another browser engine or operating system",
      "not accessibility-tree, screen-reader, visual, security, release, or downstream evidence"
    ]
  }' >"$TMP/receipt.json"

if [[ "${UPDATE_METEORITE_SHOWCASE_RECEIPT:-0}" == "1" ]]; then
  cp "$TMP/receipt.json" "$CHECKED_RECEIPT"
fi
[[ -f "$CHECKED_RECEIPT" ]] || { echo "missing checked Meteorite runtime receipt" >&2; exit 1; }
cmp "$CHECKED_RECEIPT" "$TMP/receipt.json"
if rg -n '/home/|/tmp/|user-data-dir|timestamp|credential|console text|browser profile|raw DOM|raw stderr' "$CHECKED_RECEIPT"; then
  echo "private, volatile, or unbounded data entered Meteorite runtime receipt" >&2
  exit 1
fi

echo "Meteorite showcase exact WASM bundle, mounted Chromium interactions, failures, cleanup, and receipt passed"
