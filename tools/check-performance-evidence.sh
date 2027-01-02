#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="${1:-policy}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/performance-evidence}"
BROWSER_CARGO_TARGET="$TARGET/browser-cargo-target"
BROWSER_BUILD_ROOT="/tmp/rats-performance-browser-source-v1"
BROWSER_BUILD_LOCK="/tmp/rats-performance-browser-source-v1.lock"
HARNESS="$TARGET/release/rat-performance-evidence"
DIST="$TARGET/rat-ratzilla-dist"
SMOKE="$TARGET/subwayrat-browser-performance-smoke"
TMP="$TARGET/current"
NATIVE_BASELINE="$ROOT/docs/generated/performance/native-linux.json"
BROWSER_BASELINE="$ROOT/docs/generated/performance/browser-chromium-linux.json"
BROWSER_TRIM_PATHS="all"
RUST_REMAP="--remap-path-prefix=$BROWSER_CARGO_TARGET=cargo-target --remap-path-prefix=$BROWSER_BUILD_ROOT=. --remap-path-prefix=$ROOT=checkout --remap-path-prefix=$HOME/.cargo=cargo --remap-path-prefix=/nix/store=nix-store --remap-path-prefix=/rustc=rustc --remap-path-prefix=/rust=rust"

fail() { echo "performance evidence check: $*" >&2; exit 1; }
cleanup_browser_build_root() {
  rm -rf "$BROWSER_BUILD_ROOT"
}
validate_rust_remap() {
  local flags="$1" rule
  for rule in \
    "--remap-path-prefix=$BROWSER_CARGO_TARGET=cargo-target" \
    "--remap-path-prefix=$BROWSER_BUILD_ROOT=." \
    "--remap-path-prefix=$ROOT=checkout" \
    "--remap-path-prefix=$HOME/.cargo=cargo" \
    "--remap-path-prefix=/nix/store=nix-store" \
    "--remap-path-prefix=/rustc=rustc" \
    "--remap-path-prefix=/rust=rust"; do
    [[ " $flags " == *" $rule "* ]] || return 1
  done
}
normalize_ratzilla_bundle_names() {
  local dist="$1" generated_js generated_wasm
  generated_js="$(find "$dist" -maxdepth 1 -type f -name 'rat-ratzilla-*.js' -printf '%f\n')"
  generated_wasm="$(find "$dist" -maxdepth 1 -type f -name 'rat-ratzilla-*_bg.wasm' -printf '%f\n')"
  [[ -n "$generated_js" && "$generated_js" != *$'\n'* ]] \
    || fail "release bundle does not contain exactly one generated JavaScript file"
  [[ -n "$generated_wasm" && "$generated_wasm" != *$'\n'* ]] \
    || fail "release bundle does not contain exactly one generated WASM file"
  mv "$dist/$generated_js" "$dist/rat-ratzilla.js"
  mv "$dist/$generated_wasm" "$dist/rat-ratzilla_bg.wasm"
  sed -i "s|$generated_js|rat-ratzilla.js|g; s|$generated_wasm|rat-ratzilla_bg.wasm|g" \
    "$dist/index.html"
}
bundle_hash() {
  local dist="$1" path
  [[ -d "$dist" ]] || fail "bundle directory is missing: $dist"
  while IFS= read -r -d '' path; do
    printf '%s\t%s\n' "$(git hash-object -- "$dist/$path")" "$path"
  done < <(find "$dist" -type f -printf '%P\0' | sort -z) | git hash-object --stdin
}
self_test_bundle_identity() {
  local temporary first second first_hash second_hash changed_hash renamed_hash generated_one generated_two
  temporary="$(mktemp -d)"
  first="$temporary/checkout-one/dist"
  second="$temporary/checkout-two/dist"
  mkdir -p "$first/assets" "$second/assets"
  printf '%s\n' '<html>fixture</html>' >"$first/index.html"
  printf '%s\n' 'wasm-fixture' >"$first/assets/app.wasm"
  cp -R "$first"/. "$second"/
  first_hash="$(bundle_hash "$first")"
  second_hash="$(bundle_hash "$second")"
  [[ "$first_hash" == "$second_hash" ]] || fail "bundle identity depends on the checkout path"
  printf '%s\n' 'changed-wasm-fixture' >"$second/assets/app.wasm"
  changed_hash="$(bundle_hash "$second")"
  [[ "$changed_hash" != "$first_hash" ]] || fail "bundle identity ignored changed content"
  cp "$first/assets/app.wasm" "$second/assets/renamed.wasm"
  rm "$second/assets/app.wasm"
  renamed_hash="$(bundle_hash "$second")"
  [[ "$renamed_hash" != "$first_hash" ]] || fail "bundle identity ignored a renamed file"
  generated_one="$temporary/generated-one"
  generated_two="$temporary/generated-two"
  mkdir -p "$generated_one" "$generated_two"
  printf '%s\n' '<script src="rat-ratzilla-path-one.js">rat-ratzilla-path-one_bg.wasm</script>' >"$generated_one/index.html"
  printf '%s\n' '<script src="rat-ratzilla-path-two.js">rat-ratzilla-path-two_bg.wasm</script>' >"$generated_two/index.html"
  printf '%s\n' 'same-js' >"$generated_one/rat-ratzilla-path-one.js"
  printf '%s\n' 'same-js' >"$generated_two/rat-ratzilla-path-two.js"
  printf '%s\n' 'same-wasm' >"$generated_one/rat-ratzilla-path-one_bg.wasm"
  printf '%s\n' 'same-wasm' >"$generated_two/rat-ratzilla-path-two_bg.wasm"
  normalize_ratzilla_bundle_names "$generated_one"
  normalize_ratzilla_bundle_names "$generated_two"
  [[ "$(bundle_hash "$generated_one")" == "$(bundle_hash "$generated_two")" ]] \
    || fail "normalized Trunk asset names changed the bundle identity"
  rm -rf "$temporary"
  validate_rust_remap "$RUST_REMAP" || fail "release build path remap is incomplete"
  [[ "$BROWSER_TRIM_PATHS" == "all" ]] || fail "release build path trimming is incomplete"
  if validate_rust_remap "--remap-path-prefix=$ROOT=."; then
    fail "incomplete path-remap negative unexpectedly passed"
  fi
}
native_source_hash() {
  git hash-object \
    subwayrat/crates/rat-performance-evidence/src/main.rs \
    subwayrat/crates/rat-performance-evidence/Cargo.toml \
    subwayrat/crates/rat-starter/src/lib.rs \
    ratcore/src/action/registry.rs \
    ratcore/src/action/surfaces.rs \
    crates/rats-verify/src/interaction_replay/mod.rs \
    crates/rats-verify/src/interaction_replay/runner.rs \
    crates/rats-verify/src/interaction_replay/widgets/hierarchy.rs \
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
  self_test_bundle_identity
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
      ["blake3", "rat-editor", "rat-starter", "rat-table", "rat-tree", "ratatui", "ratcore", "rats-verify", "serde_json"]) and
    ([.packages[] | select(.name != "rat-performance-evidence") | .dependencies[] | select(.name == "rat-performance-evidence")] | length == 0) and
    ([.packages[] | select(.name != "rats-telemetry") | .dependencies[] | select(.name == "rats-telemetry")] | length == 0)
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
  jq '.scenarios |= .[1:]' "$TMP/native-linux.json" >"$TMP/native-missing.json"
  if "$HARNESS" gate-native "$TMP/native-missing.json" "$NATIVE_BASELINE" \
    "$ROOT/docs/performance-native-budgets.tsv" >/dev/null 2>&1; then
    fail "native report missing an accepted scenario unexpectedly passed"
  fi
  [[ "$(git hash-object "$NATIVE_BASELINE")" == "$baseline_hash" ]] \
    || fail "native negative rewrote the accepted baseline"
  check_policy
  echo "short release performance evidence passed"
}

run_browser() {
  for command_name in cargo rustc rustfmt trunk chromium jq rg git flock tar; do
    command -v "$command_name" >/dev/null 2>&1 || fail "extended browser profile requires $command_name"
  done
  run_native
  rm -rf "$BROWSER_CARGO_TARGET" "$DIST" "$TMP/browser-artifacts"
  mkdir -p "$DIST" "$TMP/browser-artifacts"
  exec {browser_build_lock_fd}>"$BROWSER_BUILD_LOCK"
  flock -x "$browser_build_lock_fd"
  trap cleanup_browser_build_root EXIT
  cleanup_browser_build_root
  mkdir -m 0700 "$BROWSER_BUILD_ROOT"
  (
    cd "$ROOT"
    git ls-files -z --cached --others --exclude-standard \
      | tar --null --no-recursion --files-from=- --create --file=-
  ) | (
    cd "$BROWSER_BUILD_ROOT"
    tar --extract --file=-
  )
  (
    cd "$BROWSER_BUILD_ROOT/subwayrat/crates/rat-ratzilla"
    CARGO_TARGET_DIR="$BROWSER_CARGO_TARGET" \
      CARGO_UNSTABLE_TRIM_PATHS=true \
      CARGO_PROFILE_RELEASE_TRIM_PATHS="$BROWSER_TRIM_PATHS" \
      RUSTFLAGS="$RUST_REMAP" \
      trunk build --release --config Trunk.toml --dist "$DIST"
  )
  cleanup_browser_build_root
  trap - EXIT
  flock -u "$browser_build_lock_fd"
  [[ -f "$DIST/index.html" ]] || fail "release browser bundle is missing"
  normalize_ratzilla_bundle_names "$DIST"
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
  bundle_hash="$(bundle_hash "$DIST")"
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
