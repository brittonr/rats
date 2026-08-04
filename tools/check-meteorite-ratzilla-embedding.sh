#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

TARGET_ROOT="${CARGO_TARGET_DIR:-$ROOT/target}"
TARGET="$TARGET_ROOT/meteorite-ratzilla-embedding"
DIST="$TARGET/dx/met-showcase/debug/web/public"
HARNESS_SOURCE="$ROOT/tools/meteorite-showcase-browser-smoke.rs"
HARNESS_BIN="$TARGET/meteorite-showcase-browser-smoke"
HARNESS_TESTS="$TARGET/meteorite-showcase-browser-smoke-tests"
ARTIFACTS="$TARGET/runtime-artifacts"
TMP="$TARGET/normalized"
RECEIPT="$ROOT/docs/generated/meteorite-ratzilla-embedding/receipt.json"
SCENARIOS="$ROOT/docs/generated/meteorite-ratzilla-embedding/scenarios.tsv"
BROWSER="${METEORITE_RATZILLA_BROWSER:-chromium}"
EXPECTED_BROWSER="Chromium 149.0.7827.53"
COMMAND_TEXT="./tools/check-workspace.sh meteorite-ratzilla-embedding"
MODES=(embedded-render embedded-input embedded-resize embedded-fixture embedded-remount embedded-cleanup)

for command_name in cargo rustc rustfmt dx jq rg awk sort cmp sha256sum "$BROWSER"; do
  command -v "$command_name" >/dev/null 2>&1 || {
    printf 'Meteorite Ratzilla embedding requires %s\n' "$command_name" >&2
    exit 65
  }
done

source_hash() {
  {
    find "$ROOT/subwayrat/crates/rat-ratzilla" -type f -print
    printf '%s\n' \
      "$ROOT/Cargo.lock" \
      "$ROOT/Cargo.toml" \
      "$ROOT/meteorite/Cargo.toml" \
      "$ROOT/meteorite/crates/met-showcase/Cargo.toml" \
      "$ROOT/meteorite/crates/met-showcase/src/main.rs" \
      "$ROOT/meteorite/crates/met-showcase/src/ratzilla_embed.rs" \
      "$HARNESS_SOURCE" \
      "$ROOT/tools/check-workspace.sh" \
      "$ROOT/tools/check-meteorite-ratzilla-embedding.sh" \
      "$ROOT/docs/meteorite-ratzilla-embedding.md" \
      "$ROOT/docs/renderer-parity-matrix.md" \
      "$SCENARIOS"
  } | LC_ALL=C sort -u | while IFS= read -r path; do
    relative="${path#"$ROOT/"}"
    printf '%s\0' "$relative"
    sha256sum "$path" | awk '{print $1}' | tr -d '\n'
    printf '\0'
  done | sha256sum | awk '{print $1}'
}

normalize() {
  local dom="$1"
  local output="$2"
  rg -o 'data-(ratzilla-[a-z-]+|meteorite-native-dom-parity|embedded-ratzilla-smoke)="[^"]*"' "$dom" \
    | sort -u >"$output"
}

rm -rf "$TARGET"
mkdir -p "$TARGET" "$TMP"
rustfmt --edition 2024 --check "$HARNESS_SOURCE"
rustfmt --edition 2024 --check --config-path "$ROOT/meteorite/rustfmt.toml" \
  "$ROOT/meteorite/crates/met-showcase/src/main.rs" \
  "$ROOT/meteorite/crates/met-showcase/src/ratzilla_embed.rs"
cargo test --locked -p rat-ratzilla
cargo test --locked -p met-showcase
cargo clippy --locked -p rat-ratzilla --all-targets --no-deps -- -D warnings
cargo clippy --locked -p met-showcase --all-targets --no-deps -- -D warnings
cargo check --locked --target wasm32-unknown-unknown -p rat-ratzilla -p met-showcase
wasm_tree="$(cargo tree --locked -p met-showcase --target wasm32-unknown-unknown)"
printf '%s\n' "$wasm_tree" | rg -q '^├── rat-ratzilla '
if printf '%s\n' "$wasm_tree" | rg -q 'crossterm'; then
  echo 'combined browser dependency graph contains Crossterm' >&2
  exit 65
fi
if cargo tree --locked -p met-showcase | rg -q '^├── rat-ratzilla '; then
  echo 'native met-showcase graph unexpectedly activates target-gated rat-ratzilla' >&2
  exit 65
fi
rustc --edition=2024 --test "$HARNESS_SOURCE" -o "$HARNESS_TESTS"
"$HARNESS_TESTS"
rustc --edition=2024 "$HARNESS_SOURCE" -o "$HARNESS_BIN"
(
  cd "$ROOT/meteorite/crates/met-showcase"
  CARGO_TARGET_DIR="$TARGET" dx build --platform web
)
[[ -f "$DIST/index.html" ]] || { echo 'combined bundle has no index.html' >&2; exit 65; }
[[ -f "$DIST/wasm/met-showcase_bg.wasm" ]] || { echo 'combined bundle has no WASM' >&2; exit 65; }

for run in one two; do
  for mode in "${MODES[@]}"; do
    artifact="$ARTIFACTS/$run-$mode"
    "$HARNESS_BIN" "$DIST" "$BROWSER" "$artifact" "$mode"
    normalize "$artifact/browser-smoke-dom.html" "$TMP/$run-$mode.tsv"
  done
done
for mode in "${MODES[@]}"; do
  cmp "$TMP/one-$mode.tsv" "$TMP/two-$mode.tsv"
done

if "$HARNESS_BIN" "$TARGET/missing-bundle" "$BROWSER" "$TARGET/negative-missing-bundle" embedded-render >/dev/null 2>&1; then
  echo 'missing combined bundle negative unexpectedly passed' >&2
  exit 65
fi
if "$HARNESS_BIN" "$DIST" missing-ratzilla-browser "$TARGET/negative-missing-browser" embedded-render >/dev/null 2>&1; then
  echo 'missing exact browser negative unexpectedly passed' >&2
  exit 65
fi

[[ -f "$SCENARIOS" ]] || { echo 'missing embedding scenario matrix' >&2; exit 65; }
[[ "$(( $(wc -l < "$SCENARIOS") - 1 ))" -eq 9 ]] || { echo 'unexpected embedding scenario count' >&2; exit 65; }
if [[ "$(tail -n +2 "$SCENARIOS" | cut -f1)" != "$(tail -n +2 "$SCENARIOS" | cut -f1 | sort)" ]]; then
  echo 'embedding scenario matrix is not sorted' >&2
  exit 65
fi

observed_browser="$($BROWSER --version | head -n 1 | xargs)"
[[ "$observed_browser" == "$EXPECTED_BROWSER" ]] || {
  printf 'unexpected embedding browser identity: expected=%s observed=%s\n' "$EXPECTED_BROWSER" "$observed_browser" >&2
  exit 65
}
expected_source="$(source_hash)"
expected_command="$(printf '%s' "$COMMAND_TEXT" | sha256sum | awk '{print $1}')"
expected_scenarios="$(sha256sum "$SCENARIOS" | awk '{print $1}')"
[[ -f "$RECEIPT" ]] || { echo 'missing embedding receipt' >&2; exit 65; }
jq -e \
  --arg browser "$EXPECTED_BROWSER" \
  --arg source "$expected_source" \
  --arg command "$expected_command" \
  --arg scenarios "$expected_scenarios" \
  '.schema == "rats.meteorite-ratzilla-embedding-receipt.v1"
   and .profile == "meteorite-ratzilla-embedding"
   and .target == "wasm32-unknown-unknown"
   and .browser == $browser
   and .dioxus_renderer == "dioxus-web-0.7.9"
   and .embedded_renderer == "ratzilla-dom-0.3.1"
   and .source_sha256 == $source
   and .command_sha256 == $command
   and .scenarios_sha256 == $scenarios
   and .verdict == "PASS"
   and (.direct_scenarios | length == 6)
   and (.non_claims | length >= 8)' "$RECEIPT" >/dev/null || {
  echo 'stale or malformed Meteorite Ratzilla embedding receipt' >&2
  printf 'expected source_sha256=%s command_sha256=%s scenarios_sha256=%s\n' \
    "$expected_source" "$expected_command" "$expected_scenarios" >&2
  exit 65
}

if rg -n '/home/|/Users/|127\.0\.0\.1:[0-9]+|browser-smoke-dom|Chrome command' "$RECEIPT"; then
  echo 'embedding receipt contains private/runtime content' >&2
  exit 65
fi

printf 'Meteorite Ratzilla embedding passed: browser=%s scenarios=%s source_sha256=%s\n' \
  "$observed_browser" "${#MODES[@]}" "$expected_source"
