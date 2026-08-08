#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="${1:-policy}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/performance-evidence}"
HARNESS="$TARGET/release/rat-performance-evidence"
DIST="$TARGET/rat-ratzilla-dist"
SMOKE="$TARGET/subwayrat-browser-performance-smoke"
TMP="$TARGET/current"
NATIVE_BASELINE="$ROOT/docs/generated/performance/native-linux.json"
BROWSER_BASELINE="$ROOT/docs/generated/performance/browser-chromium-linux.json"

fail() { echo "performance evidence check: $*" >&2; exit 1; }
native_source_hash() {
  git hash-object \
    subwayrat/crates/rat-performance-evidence/src/main.rs \
    subwayrat/crates/rat-performance-evidence/Cargo.toml \
    subwayrat/crates/rat-starter/src/lib.rs \
    ratcore/src/action/registry.rs \
    ratcore/src/action/surfaces.rs \
    ratcore/src/evidence/core.rs \
    ratcore/src/evidence/runner.rs \
    ratcore/src/evidence/widgets/hierarchy.rs \
    subwayrat/crates/rat-table/src/lib.rs \
    subwayrat/crates/rat-table/src/render.rs \
    subwayrat/crates/rat-tree/src/model.rs \
    subwayrat/crates/rat-tree/src/render.rs \
    subwayrat/crates/rat-editor/src/lib.rs \
    subwayrat/crates/rat-editor/src/render.rs \
    tools/check-performance-evidence.sh | git hash-object --stdin
}
browser_source_hash() {
  git hash-object \
    tools/check-performance-evidence.sh \
    tools/subwayrat-web-browser-smoke.rs \
    subwayrat/crates/rat-ratzilla/Cargo.toml \
    subwayrat/crates/rat-ratzilla/Trunk.toml \
    subwayrat/crates/rat-ratzilla/src/browser_runtime.rs \
    subwayrat/crates/rat-ratzilla/src/embedded_runtime.rs \
    subwayrat/crates/rat-ratzilla/src/lib.rs \
    subwayrat/crates/rat-ratzilla/src/knowledge.rs \
    subwayrat/crates/rat-ratzilla/src/main.rs \
    subwayrat/crates/rat-ratzilla/src/tests.rs \
    subwayrat/crates/rat-ratzilla/src/web_mount.rs \
    subwayrat/Cargo.lock | git hash-object --stdin
}
extract_attr() {
  local file="$1" name="$2" value
  value="$(rg -o "$name=\"[0-9.]+\"" "$file" | head -1 | cut -d '"' -f 2)"
  [[ -n "$value" ]] || fail "missing browser measurement $name in $file"
  printf '%s' "$value"
}

check_policy() {
  for file in \
    "$ROOT/docs/performance-evidence.md" \
    "$ROOT/docs/performance-scenarios.tsv" \
    "$ROOT/docs/performance-native-budgets.tsv" \
    "$ROOT/docs/performance-browser-budgets.tsv" \
    "$NATIVE_BASELINE" \
    "$BROWSER_BASELINE" \
    "$ROOT/subwayrat/crates/rat-performance-evidence/Cargo.toml"; do
    [[ -f "$file" ]] || fail "missing required file: $file"
  done
  [[ "$(($(wc -l < "$ROOT/docs/performance-scenarios.tsv") - 1))" -eq 10 ]] \
    || fail "scenario inventory must contain exactly 10 bounded scenarios"
  [[ "$(($(wc -l < "$ROOT/docs/performance-native-budgets.tsv") - 1))" -eq 7 ]] \
    || fail "native budget inventory must contain exactly 7 scenarios"
  [[ "$(($(wc -l < "$ROOT/docs/performance-browser-budgets.tsv") - 1))" -eq 3 ]] \
    || fail "browser budget inventory must contain exactly 3 scenarios"
  cargo metadata --locked --format-version 1 | jq -e '
    def package($name): .packages[] | select(.name == $name);
    ([package("rat-performance-evidence").dependencies[].name] | sort ==
      ["blake3", "rat-editor", "rat-starter", "rat-table", "rat-tree", "ratatui", "ratcore", "serde_json"]) and
    ([.packages[] | select(.name != "rat-performance-evidence") | .dependencies[] | select(.name == "rat-performance-evidence")] | length == 0)
  ' >/dev/null || fail "performance dependencies entered a production package graph"
  rg -q 'data-performance-accepted-render' "$ROOT/tools/subwayrat-web-browser-smoke.rs" \
    || fail "browser accepted-render marker missing"
  rg -q 'data-performance-interaction-ms' "$ROOT/tools/subwayrat-web-browser-smoke.rs" \
    || fail "browser interaction measurement missing"
  for claim in \
    'do not prove performance on Windows' \
    'do not show that Rats is faster than another framework' \
    'does not prove speed' \
    'Neither profile rewrites the accepted reports'; do
    rg -Fq "$claim" "$ROOT/docs/performance-evidence.md" \
      || fail "performance claim boundary missing: $claim"
  done
  echo "performance inventory/dependency/privacy/claim boundaries passed"
}

run_native() {
  mkdir -p "$TMP"
  cargo test -p rat-performance-evidence
  cargo build --release -p rat-performance-evidence
  "$HARNESS" self-check
  RATS_SOURCE_HASH="$(native_source_hash)" \
  RATS_RUNNER="$(rustc -vV | awk '/^host:/ {print $2}')" \
  RATS_RUSTC="$(rustc --version | awk '{$1=$1; print}')" \
    "$HARNESS" native "$TMP/native-linux.json"
  "$HARNESS" gate-native "$TMP/native-linux.json" "$NATIVE_BASELINE" \
    "$ROOT/docs/performance-native-budgets.tsv"
  local baseline_hash
  baseline_hash="$(git hash-object "$NATIVE_BASELINE")"
  jq '.scenarios[0].semantic_hash = "stale-seed"' "$TMP/native-linux.json" >"$TMP/native-stale.json"
  if "$HARNESS" gate-native "$TMP/native-stale.json" "$NATIVE_BASELINE" \
    "$ROOT/docs/performance-native-budgets.tsv" >/dev/null 2>&1; then
    fail "stale native semantic output unexpectedly passed"
  fi
  jq '.scenarios[0].median_us = 1000000000' "$TMP/native-linux.json" >"$TMP/native-over-budget.json"
  if "$HARNESS" gate-native "$TMP/native-over-budget.json" "$NATIVE_BASELINE" \
    "$ROOT/docs/performance-native-budgets.tsv" >/dev/null 2>&1; then
    fail "over-budget native sample unexpectedly passed"
  fi
  [[ "$(git hash-object "$NATIVE_BASELINE")" == "$baseline_hash" ]] \
    || fail "native negative rewrote the accepted baseline"
  check_policy
  echo "short release performance evidence passed"
}

run_browser() {
  for command_name in cargo rustc rustfmt trunk chromium jq rg git; do
    command -v "$command_name" >/dev/null 2>&1 || fail "extended browser profile requires $command_name"
  done
  run_native
  rm -rf "$DIST" "$TMP/browser-artifacts"
  mkdir -p "$DIST" "$TMP/browser-artifacts"
  (
    cd "$ROOT/subwayrat/crates/rat-ratzilla"
    trunk build --release --config Trunk.toml --dist "$DIST"
  )
  [[ -f "$DIST/index.html" ]] || fail "release browser bundle is missing"
  rustc --edition=2024 --test "$ROOT/tools/subwayrat-web-browser-smoke.rs" -o "$TARGET/browser-smoke-tests"
  "$TARGET/browser-smoke-tests"
  rustc --edition=2024 "$ROOT/tools/subwayrat-web-browser-smoke.rs" -o "$SMOKE"
  mkdir -p "$TMP/empty-bundle"
  if "$SMOKE" "$TMP/empty-bundle" chromium "$TMP/missing-bundle" render >/dev/null 2>&1; then
    fail "missing browser bundle unexpectedly passed"
  fi
  if "$SMOKE" "$DIST" rats-browser-that-does-not-exist "$TMP/missing-browser" render >/dev/null 2>&1; then
    fail "missing browser executable unexpectedly passed"
  fi
  local samples="$TMP/browser-samples.tsv"
  printf 'scenario\tstartup_ms\tfirst_render_ms\tinteraction_ms\taccepted\n' >"$samples"
  local mode artifact dom startup first interaction output_mode attempts accepted_count
  for mode in render enter; do
    attempts=0
    accepted_count=0
    while (( accepted_count < 7 )); do
      attempts=$((attempts + 1))
      (( attempts <= 10 )) || fail "fewer than seven accepted $mode samples after ten bounded attempts"
      artifact="$TMP/browser-artifacts/$mode-$attempts"
      if ! "$SMOKE" "$DIST" chromium "$artifact" "$mode"; then
        continue
      fi
      dom="$artifact/browser-smoke-dom.html"
      if ! rg -Fq 'data-performance-accepted-render="done"' "$dom"; then
        continue
      fi
      startup="$(extract_attr "$dom" data-performance-startup-ms)"
      first="$(extract_attr "$dom" data-performance-first-render-ms)"
      interaction='-'
      output_mode="$mode"
      if [[ "$mode" == enter ]]; then
        if ! rg -Fq 'data-interaction-smoke="done"' "$dom"; then
          continue
        fi
        interaction="$(extract_attr "$dom" data-performance-interaction-ms)"
        output_mode='interaction'
      fi
      printf '%s\t%s\t%s\t%s\taccepted\n' "$output_mode" "$startup" "$first" "$interaction" >>"$samples"
      accepted_count=$((accepted_count + 1))
    done
  done
  local browser runner bundle_hash
  browser="$(chromium --version | awk '{$1=$1; print}')"
  runner="$(rustc -vV | awk '/^host:/ {print $2}')"
  bundle_hash="$(find "$DIST" -type f -print0 | sort -z | xargs -0 git hash-object | git hash-object --stdin)"
  RATS_BROWSER="$browser" RATS_RUNNER="$runner" RATS_SOURCE_HASH="$(browser_source_hash)" \
    RATS_BUNDLE_HASH="$bundle_hash" "$HARNESS" evaluate-browser "$samples" "$TMP/browser.json"
  "$HARNESS" gate-browser "$TMP/browser.json" "$BROWSER_BASELINE" \
    "$ROOT/docs/performance-browser-budgets.tsv"
  local browser_baseline_hash
  browser_baseline_hash="$(git hash-object "$BROWSER_BASELINE")"
  jq '.bundle_hash = "stale-bundle-seed"' "$TMP/browser.json" >"$TMP/browser-stale.json"
  if "$HARNESS" gate-browser "$TMP/browser-stale.json" "$BROWSER_BASELINE" \
    "$ROOT/docs/performance-browser-budgets.tsv" >/dev/null 2>&1; then
    fail "stale browser bundle unexpectedly passed"
  fi
  jq '.scenarios[0].accepted_marker = false' "$TMP/browser.json" >"$TMP/browser-missing-marker.json"
  if "$HARNESS" gate-browser "$TMP/browser-missing-marker.json" "$BROWSER_BASELINE" \
    "$ROOT/docs/performance-browser-budgets.tsv" >/dev/null 2>&1; then
    fail "missing accepted browser marker unexpectedly passed"
  fi
  [[ "$(git hash-object "$BROWSER_BASELINE")" == "$browser_baseline_hash" ]] \
    || fail "browser negative rewrote the accepted baseline"
  echo "extended exact-Chromium performance evidence passed"
}

case "$MODE" in
  policy) check_policy ;;
  native) run_native ;;
  browser) run_browser ;;
  *) fail "usage: check-performance-evidence.sh [policy|native|browser]" ;;
esac
