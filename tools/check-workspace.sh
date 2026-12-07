#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET_ROOT="$ROOT/target/workspace-validation/no-rustc-wrapper"
TMP_ROOT="$TARGET_ROOT/tmp"
EX_USAGE=64
EX_DATAERR=65
SUPPORTED_CHECKS=(metadata ratcore ratcore-format met-showcase mobile-android mobile-iced-android mobile-folio rat-showcase starter consumer-test-kit performance-short performance-extended subwayrat-web meteorite-showcase-web meteorite-ratzilla-embedding browser-delivery iced-showcase headless-components headless-conformance date-picker-model mounted-tabs-policy mounted-tabs-runtime docking-identities spreadsheet-addresses text-selection prompt-completion host-portability reusable-host-effects backend-neutral-input wasm-library-coverage host-portability-matrix-policy host-portability-matrix browser-accessibility-runtime downstream-authority downstream-authority-compat terminal-image-boundary terminal-glyph-boundary terminal-integrity arlan-vault-port-catalog arlan-vault-batches arlan-vault-showcase arlan-vault-runtime component-ir-pilot application-persistence browser-persistence-runtime browser-application-effects editor-document-view-evaluation component-inspection-evaluation accessibility-evals simulation-hooks showcase-coverage hygiene quality all)
DOCS_PATH="docs/workspace-validation.md"
WASM_TARGET="wasm32-unknown-unknown"
RATZILLA_PACKAGE="rat-ratzilla"
WEB_SHELL_PATH="$ROOT/meteorite"
WEB_WORKDIR="$ROOT/subwayrat/crates/rat-ratzilla"
WEB_BUNDLE_DIST="$TARGET_ROOT/rat-ratzilla-dist"
WEB_BUNDLER="${SUBWAYRAT_WEB_BUNDLER:-trunk}"
WEB_BROWSER="${SUBWAYRAT_WEB_BROWSER:-chromium}"
WEB_SMOKE_SCRIPT="$ROOT/tools/subwayrat-web-browser-smoke.rs"
WEB_SMOKE_BIN="$TARGET_ROOT/subwayrat-web-browser-smoke"
WEB_SMOKE_TEST_BIN="$TARGET_ROOT/subwayrat-web-browser-smoke-tests"
WEB_SMOKE_ARTIFACT_DIR="$TARGET_ROOT/rat-ratzilla-browser-smoke"
WEB_INTERACTION_ARTIFACT_DIR="$TARGET_ROOT/rat-ratzilla-browser-interaction-smoke"
CRITICAL_SECTION_SYMBOL_PATTERN='_critical_section_1_0_(acquire|release)'

supported_checks_csv() {
  local joined=""
  local label
  for label in "${SUPPORTED_CHECKS[@]}"; do
    if [[ -n "$joined" ]]; then
      joined+=", "
    fi
    joined+="$label"
  done
  printf '%s' "$joined"
}

usage() {
  cat <<'USAGE'
Usage: tools/check-workspace.sh <check> [<check> ...]

Supported checks:
  metadata       run root cargo metadata through the ratcore devshell
  ratcore        format and test the shared pure-logic crate
  ratcore-format format-check only the shared pure-logic crate
  met-showcase   test the Meteorite showcase through the Meteorite devshell
  mobile-android build the Meteorite Android APK with host dx/Android SDK/JDK
  mobile-iced-android build the Iced Android APK with host cargo/Android SDK/JDK
  mobile-folio   build the Iced shell under Folio's Play identity (APK)
  rat-showcase   check the Subwayrat showcase through the root workspace toolchain
  starter        test the Linux starter, inventory/docs policy, strict lint, and direct PTY lifecycle
  consumer-test-kit test the bounded driver, two application consumers, snapshots, privacy, and dependency boundaries
  performance-short run release Linux semantic/timing samples and immutable reviewed budgets
  performance-extended run the short suite plus repeated exact-Chromium release-bundle samples
  subwayrat-web  run wasm typecheck, linked wasm build, browser bundle, headless browser render/interaction smoke, and native Ratzilla smoke tests
  meteorite-showcase-web build and mount the production Meteorite showcase with exact Chromium interactions
  meteorite-ratzilla-embedding mount the Ratzilla DOM terminal in the Meteorite-owned Dioxus host
  browser-delivery build repeated self-contained release bundles and verify budgets, paths, headers, and exact engines
  iced-showcase  format/test the Iced packages, verify evidence/boundaries, and run the bounded X11 (Xvfb) native smoke; ICED_WAYLAND_SMOKE=1 adds the Wayland smoke
  headless-components test the shared checklist, tabs pilot, thin adapters, boundaries, and parity evidence
  headless-conformance verify Core 10 canonical scripts, checked family/mounted receipts, the adapter rail, and the Iced table receipt
  date-picker-model test the shared date-picker reducer, projection, adapters, authority boundary, and strict adapter lint
  mounted-tabs-policy validate closed mounted-tabs scenarios, checked receipt roles, privacy, and boundaries
  mounted-tabs-runtime rebuild and repeat exact Chromium DOM-focus and Linux PTY tabs receipts
  docking-identities test canonical IDs, insertion positions, ratios, v1 persistence, boundaries, and evidence
  spreadsheet-addresses test typed coordinates, A1/ranges, state keys, header targets, and migration evidence
  text-selection test grapheme/display-cell snapshots, exact extraction, Unicode runs, adapters, and clipboard isolation
  prompt-completion test shared prompt sessions, supplied snapshots, two adapters, replay, and privacy boundaries
  host-portability validate package/effect classification, role/capability policy, source/dependency scans, and generated inventories
  reusable-host-effects test typed clipboard/terminal/filesystem/history/time boundaries, portable builds, defaults, and authority
  backend-neutral-input test logical keymaps/widgets, terminal/browser adapters, portable graphs, replay, and capability gaps
  wasm-library-coverage compile every generated reusable Subwayrat and Meteorite component package for exact browser WASM
  host-portability-matrix-policy validate exact profiles, normalized receipts, malformed seeds, CI selection, and generated matrix freshness
  host-portability-matrix run the policy rail and require every maintained direct-host/browser matrix cell to pass
  browser-accessibility-runtime build mounted Meteorite semantics and capture pinned Chromium AX-tree evidence
  downstream-authority validate owner matrix, nominal IDs, one-way intents, and downstream-free boundaries
  downstream-authority-compat explicitly compile a clean pinned TILE_SOURCE as non-promoting evidence
  terminal-image-boundary validate finite image admission, staged protocols, explicit writers, and content authority
  terminal-glyph-boundary validate checked Glyph Protocol frames, writer, audit, and authority boundary
  terminal-integrity run reference-oracle unit tests plus repeated starter, Kitty, and renderer PTY cases against a checked receipt
  arlan-vault-port-catalog validate the immutable 39-entry source/port contract and exact batch split
  arlan-vault-batches validate the three effect-specific semantic batches and authority boundaries
  arlan-vault-showcase validate all 39 shared Vault fixtures, exact edge states, receipts, and 117 target-grade rows
  arlan-vault-runtime rebuild repeated Linux PTY and pinned Chromium Vault gallery receipts
  component-ir-pilot validate the measured alternatives-gate rejection without creating generator authority
  application-persistence validate isolated native Amethystate and target-gated browser storage boundaries
  browser-persistence-runtime mount the production local-storage hook through repeated exact Chromium scenarios
  browser-application-effects run authorized clipboard-write and bounded file import/export through exact Chromium
  editor-document-view-evaluation validate private multi-view/position studies and the no-public-API defer decision
  component-inspection-evaluation validate private bounded candidates and the no-public-API defer decision
  accessibility-evals execute the #10 controlled-widget rail/render receipt and the #15/#40/#49 decision rails
  simulation-hooks test the provider-neutral hooks/evidence/boundaries and explicit ChaosControl compatibility harness
  showcase-coverage require every reusable component name in its own showcase source
  hygiene        run workspace hygiene inventory and stale-pattern checks
  quality        run the Octet/TigerStyle pre-commit quality gate
  all            run metadata, ratcore, showcases, headless/docking/spreadsheet/prompt, host-portability, reusable-host-effects, backend-neutral-input, portability-matrix policy, authority, terminal-image, terminal-integrity, evaluation profiles, then hygiene
USAGE
}

emit_receipt() {
  local profile="$1"
  local scope="$2"
  local command_text="$3"
  local result="$4"
  local blocker="$5"
  printf 'validation receipt: profile=%s scope=%s command=%q result=%s blocker=%q docs=%s\n' \
    "$profile" "$scope" "$command_text" "$result" "$blocker" "$DOCS_PATH"
}

require_command() {
  local profile="$1"
  local scope="$2"
  local command_name="$3"
  if ! command -v "$command_name" >/dev/null 2>&1; then
    printf 'missing prerequisite: %s; requested profile=%s scope=%s; supported checks: %s\n' \
      "$command_name" "$profile" "$scope" "$(supported_checks_csv)" >&2
    return "$EX_DATAERR"
  fi
}

require_devshell_command() {
  local profile="$1"
  local scope="$2"
  local shell_path="$3"
  local command_name="$4"
  local setup_path="$5"
  require_command "$profile" "$scope" nix
  mkdir -p "$TMP_ROOT"
  local command_status
  set +e
  TMPDIR="$TMP_ROOT" nix develop "$shell_path" -c sh -c 'command -v "$1" >/dev/null 2>&1' sh "$command_name"
  command_status="$?"
  set -e
  if [[ "$command_status" -ne 0 ]]; then
    printf 'missing prerequisite: %s; requested profile=%s scope=%s; supported setup path=%s; supported checks: %s\n' \
      "$command_name" "$profile" "$scope" "$setup_path" "$(supported_checks_csv)" >&2
    return "$EX_DATAERR"
  fi
}

run_devshell_command() {
  local profile="$1"
  local scope="$2"
  local shell_path="$3"
  local workdir="$4"
  shift 4
  require_command "$profile" "$scope" nix
  mkdir -p "$TARGET_ROOT" "$TMP_ROOT"
  local log_file
  log_file="$(mktemp "$TARGET_ROOT/devshell-output.XXXXXX.log")"
  local command_status
  set +e
  (
    cd "$workdir"
    TMPDIR="$TMP_ROOT" nix develop "$shell_path" -c env \
      CARGO_TARGET_DIR="$TARGET_ROOT" \
      RUSTC_WRAPPER= \
      RUSTC_WORKSPACE_WRAPPER= \
      "$@"
  ) 2>&1 | tee "$log_file"
  command_status="${PIPESTATUS[0]}"
  set -e
  if [[ "$command_status" -ne 0 ]]; then
    echo "devshell command failed with status $command_status: $*" >&2
    return "$command_status"
  fi
}

run_cargo() {
  local profile="$1"
  local scope="$2"
  local shell_path="$3"
  local workdir="$4"
  shift 4
  require_command "$profile" "$scope" nix
  mkdir -p "$TARGET_ROOT" "$TMP_ROOT"
  local log_file
  log_file="$(mktemp "$TARGET_ROOT/cargo-output.XXXXXX.log")"
  local cargo_status
  set +e
  (
    cd "$workdir"
    TMPDIR="$TMP_ROOT" nix develop "$shell_path" -c env \
      CARGO_TARGET_DIR="$TARGET_ROOT" \
      RUSTC_WRAPPER= \
      RUSTC_WORKSPACE_WRAPPER= \
      cargo "$@"
  ) 2>&1 | tee "$log_file"
  cargo_status="${PIPESTATUS[0]}"
  set -e
  if [[ "$cargo_status" -ne 0 ]]; then
    if grep -Eq "$CRITICAL_SECTION_SYMBOL_PATTERN" "$log_file"; then
      echo "missing wasm critical-section backend for profile=$profile scope=$scope; rat-ratzilla must provide a wasm-compatible critical-section implementation" >&2
    fi
    echo "cargo command failed with status $cargo_status: cargo $*" >&2
    return "$cargo_status"
  fi
  if grep -q 'error: extern location .* does not exist' "$log_file"; then
    echo "cargo emitted missing extern-location diagnostics despite a zero exit: cargo $*" >&2
    echo "workspace validation clears inherited rustc wrappers; treat this as a package check failure" >&2
    return "$EX_DATAERR"
  fi
}

check_metadata() {
  local command_text="cargo metadata --locked --no-deps --format-version 1"
  echo "== metadata: root cargo metadata =="
  run_cargo metadata workspace "$ROOT/ratcore" "$ROOT" metadata --locked --no-deps --format-version 1
  emit_receipt metadata workspace "$command_text" pass "-"
  # The per-project workspaces are what trunk and dx build from; they must load on their own.
  echo "== metadata: legacy subwayrat workspace =="
  run_cargo metadata workspace "$ROOT/ratcore" "$ROOT/subwayrat" metadata --locked --no-deps --format-version 1
  emit_receipt metadata workspace "cargo metadata --locked --no-deps (subwayrat)" pass "-"
  echo "== metadata: legacy meteorite workspace =="
  run_cargo metadata workspace "$ROOT/ratcore" "$ROOT/meteorite" metadata --locked --no-deps --format-version 1
  emit_receipt metadata workspace "cargo metadata --locked --no-deps (meteorite)" pass "-"
}

check_ratcore_format() {
  local command_text="cargo fmt --check -p ratcore"
  echo "== ratcore-format: fmt --check =="
  run_cargo ratcore-format ratcore "$ROOT/ratcore" "$ROOT" fmt --check -p ratcore
  emit_receipt ratcore-format ratcore "$command_text" pass "-"
}

check_ratcore() {
  check_ratcore_format
  local command_text="cargo test -p ratcore"
  echo "== ratcore: test =="
  run_cargo ratcore ratcore "$ROOT/ratcore" "$ROOT" test -p ratcore
  emit_receipt ratcore ratcore "$command_text" pass "-"
}

check_met_showcase() {
  local command_text="cargo test -p met-showcase"
  echo "== met-showcase: test =="
  run_cargo met-showcase met-showcase "$ROOT/meteorite" "$ROOT/meteorite" test -p met-showcase
  emit_receipt met-showcase met-showcase "$command_text" pass "-"
}

check_mobile_android() {
  local command_text="bash tools/build-mobile-android.sh"
  require_command mobile-android build dx
  echo "== mobile-android: build the Meteorite Android APK =="
  bash "$ROOT/tools/build-mobile-android.sh"
  emit_receipt mobile-android build "$command_text" pass "-"
}

check_mobile_iced_android() {
  local command_text="bash tools/build-mobile-iced-android.sh"
  require_command mobile-iced-android build cargo
  echo "== mobile-iced-android: build the Iced Android APK =="
  bash "$ROOT/tools/build-mobile-iced-android.sh"
  emit_receipt mobile-iced-android build "$command_text" pass "-"
}

check_mobile_folio() {
  local command_text="bash tools/build-mobile-folio-android.sh --apk"
  require_command mobile-folio build cargo
  echo "== mobile-folio: build the Iced shell under Folio's Play identity =="
  bash "$ROOT/tools/build-mobile-folio-android.sh" --apk
  emit_receipt mobile-folio build "$command_text" pass "-"
}

check_rat_showcase() {
  local command_text="cargo check -p rat-showcase"
  echo "== rat-showcase: check =="
  run_cargo rat-showcase rat-showcase "$ROOT/ratcore" "$ROOT" check -p rat-showcase
  emit_receipt rat-showcase rat-showcase "$command_text" pass "-"
}

check_starter() {
  local fmt_command_text="cargo fmt --check -p rat-starter"
  local test_command_text="cargo test -p rat-starter --all-targets"
  local clippy_command_text="cargo clippy -p rat-starter --all-targets --no-deps -- -D warnings"
  local policy_command_text="bash tools/check-linux-terminal-starter.sh policy"
  local runtime_command_text="bash tools/check-linux-terminal-starter.sh runtime <rat-starter>"
  echo "== starter: focused format =="
  run_cargo starter format "$ROOT/ratcore" "$ROOT" fmt --check -p rat-starter
  emit_receipt starter format "$fmt_command_text" pass "-"
  echo "== starter: pure transitions and shell adapter tests =="
  run_cargo starter tests "$ROOT/ratcore" "$ROOT" test -p rat-starter --all-targets
  emit_receipt starter tests "$test_command_text" pass "-"
  echo "== starter: strict package lint =="
  run_cargo starter clippy "$ROOT/ratcore" "$ROOT" clippy -p rat-starter --all-targets --no-deps -- -D warnings
  emit_receipt starter clippy "$clippy_command_text" pass "-"
  echo "== starter: package inventory, metadata, docs, license, and malformed seeds =="
  run_devshell_command starter policy "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-linux-terminal-starter.sh" policy
  emit_receipt starter policy "$policy_command_text" pass "-"
  echo "== starter: Linux binary and direct PTY lifecycle =="
  run_cargo starter binary "$ROOT/ratcore" "$ROOT" build -p rat-starter --bin rat-starter
  run_devshell_command starter runtime "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-linux-terminal-starter.sh" runtime \
    "$TARGET_ROOT/debug/rat-starter"
  emit_receipt starter runtime "$runtime_command_text" pass "-"
}

check_consumer_test_kit() {
  local fmt_command_text="cargo fmt --check -p rat-test-kit -p rat-starter -p rat-showcase; rustfmt met-widgets test adapter"
  local test_command_text="cargo test -p rat-test-kit -p rat-starter -p rat-showcase; cargo test -p met-widgets --test test_kit_snapshot"
  local clippy_command_text="cargo clippy -p rat-test-kit --all-targets --no-deps -- -D warnings"
  local boundary_command_text="bash tools/check-consumer-test-kit.sh"
  echo "== consumer-test-kit: focused format =="
  run_cargo consumer-test-kit format "$ROOT/ratcore" "$ROOT" fmt --check \
    -p rat-test-kit -p rat-starter -p rat-showcase
  run_devshell_command consumer-test-kit meteorite-format "$ROOT/meteorite" "$ROOT" \
    rustfmt --edition 2024 --check \
    "$ROOT/meteorite/crates/met-widgets/tests/test_kit_snapshot.rs"
  emit_receipt consumer-test-kit format "$fmt_command_text" pass "-"
  echo "== consumer-test-kit: self-tests and application adoption =="
  run_cargo consumer-test-kit subwayrat-tests "$ROOT/ratcore" "$ROOT" test \
    -p rat-test-kit -p rat-starter -p rat-showcase
  run_cargo consumer-test-kit meteorite-projection "$ROOT/meteorite" "$ROOT" test \
    -p met-widgets --test test_kit_snapshot
  emit_receipt consumer-test-kit tests "$test_command_text" pass "-"
  echo "== consumer-test-kit: strict pure-package lint =="
  run_cargo consumer-test-kit clippy "$ROOT/ratcore" "$ROOT" clippy \
    -p rat-test-kit --all-targets --no-deps -- -D warnings
  emit_receipt consumer-test-kit clippy "$clippy_command_text" pass "-"
  echo "== consumer-test-kit: metadata, privacy, snapshots, adoption, and dependency boundaries =="
  run_devshell_command consumer-test-kit boundaries "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-consumer-test-kit.sh"
  emit_receipt consumer-test-kit boundaries "$boundary_command_text" pass "-"
}

check_performance_short() {
  local command_text="bash tools/check-performance-evidence.sh native"
  echo "== performance-short: focused format =="
  run_cargo performance-short format "$ROOT/ratcore" "$ROOT" fmt --check -p rat-performance-evidence
  run_devshell_command performance-short smoke-format "$ROOT/meteorite" "$ROOT" \
    rustfmt --edition 2024 --check "$ROOT/tools/subwayrat-web-browser-smoke.rs"
  echo "== performance-short: strict evidence-package lint =="
  run_cargo performance-short clippy "$ROOT/ratcore" "$ROOT" clippy \
    -p rat-performance-evidence --all-targets --no-deps -- -D warnings
  echo "== performance-short: direct release samples, semantics, failure seeds, budgets, and boundaries =="
  run_devshell_command performance-short evidence "$ROOT/meteorite" "$ROOT" \
    env CARGO_TARGET_DIR="$TARGET_ROOT/performance-evidence" \
    bash "$ROOT/tools/check-performance-evidence.sh" native
  emit_receipt performance-short evidence "$command_text" pass "-"
}

check_performance_extended() {
  local command_text="bash tools/check-performance-evidence.sh browser"
  require_devshell_command performance-extended bundler "$ROOT/meteorite" trunk "nix develop ./meteorite"
  require_devshell_command performance-extended browser "$ROOT/meteorite" chromium "nix develop ./meteorite"
  echo "== performance-extended: short suite plus release bundle and repeated exact Chromium =="
  run_devshell_command performance-extended evidence "$ROOT/meteorite" "$ROOT" \
    env CARGO_TARGET_DIR="$TARGET_ROOT/performance-evidence" \
    bash "$ROOT/tools/check-performance-evidence.sh" browser
  emit_receipt performance-extended evidence "$command_text" pass "-"
}

check_subwayrat_web() {
  local typecheck_command_text="cargo check --target $WASM_TARGET -p ratcore -p rat-canvas -p rat-widgets -p $RATZILLA_PACKAGE"
  local link_command_text="cargo build --target $WASM_TARGET -p $RATZILLA_PACKAGE"
  local native_command_text="cargo test -p $RATZILLA_PACKAGE"
  local clippy_command_text="cargo clippy -p $RATZILLA_PACKAGE --all-targets --no-deps -- -D warnings"
  local bundle_command_text="$WEB_BUNDLER build --config Trunk.toml --dist $WEB_BUNDLE_DIST"
  local smoke_core_command_text="rustc --edition=2024 --test tools/subwayrat-web-browser-smoke.rs -o $WEB_SMOKE_TEST_BIN && $WEB_SMOKE_TEST_BIN"
  local smoke_command_text="rustc --edition=2024 tools/subwayrat-web-browser-smoke.rs -o $WEB_SMOKE_BIN && $WEB_SMOKE_BIN $WEB_BUNDLE_DIST $WEB_BROWSER $WEB_SMOKE_ARTIFACT_DIR"
  local interaction_command_text="$WEB_SMOKE_BIN $WEB_BUNDLE_DIST $WEB_BROWSER $WEB_INTERACTION_ARTIFACT_DIR/{enter,escape,pointer,fixture-dialog,fixture-chrome,fixture-knowledge,fixture-theme,geometry-resize,wheel,drag,drag-cancel,focus,meta,touch-unavailable,composition,repeat,remount,lifecycle} {enter,escape,pointer,fixture-dialog,fixture-chrome,fixture-knowledge,fixture-theme,geometry-resize,wheel,drag,drag-cancel,focus,meta,touch-unavailable,composition,repeat,remount,lifecycle}"
  require_devshell_command subwayrat-web browser-bundle "$WEB_SHELL_PATH" "$WEB_BUNDLER" "nix develop ./meteorite"
  require_devshell_command subwayrat-web browser-smoke "$WEB_SHELL_PATH" rustc "nix develop ./meteorite"
  require_devshell_command subwayrat-web browser-smoke "$WEB_SHELL_PATH" "$WEB_BROWSER" "nix develop ./meteorite or SUBWAYRAT_WEB_BROWSER=<browser>"
  echo "== subwayrat-web: knowledge authority boundary =="
  bash "$ROOT/tools/check-ratzilla-knowledge-workflow.sh"
  emit_receipt subwayrat-web knowledge-boundary "bash tools/check-ratzilla-knowledge-workflow.sh" pass "-"
  echo "== subwayrat-web: wasm typecheck =="
  run_cargo subwayrat-web wasm-typecheck "$WEB_SHELL_PATH" "$ROOT" \
    check --target "$WASM_TARGET" -p ratcore -p rat-canvas -p rat-widgets -p "$RATZILLA_PACKAGE"
  emit_receipt subwayrat-web wasm-typecheck "$typecheck_command_text" pass "-"
  echo "== subwayrat-web: linked wasm build =="
  run_cargo subwayrat-web wasm-link "$WEB_SHELL_PATH" "$ROOT" \
    build --target "$WASM_TARGET" -p "$RATZILLA_PACKAGE"
  emit_receipt subwayrat-web wasm-link "$link_command_text" pass "-"
  echo "== subwayrat-web: native Ratzilla smoke tests =="
  run_cargo subwayrat-web native-smoke "$ROOT/ratcore" "$ROOT" \
    test -p "$RATZILLA_PACKAGE"
  emit_receipt subwayrat-web native-smoke "$native_command_text" pass "-"
  echo "== subwayrat-web: strict no-dependency Clippy =="
  run_cargo subwayrat-web strict-clippy "$ROOT/ratcore" "$ROOT" \
    clippy -p "$RATZILLA_PACKAGE" --all-targets --no-deps -- -D warnings
  emit_receipt subwayrat-web strict-clippy "$clippy_command_text" pass "-"
  echo "== subwayrat-web: browser bundle =="
  rm -rf "$WEB_BUNDLE_DIST"
  run_devshell_command subwayrat-web browser-bundle "$WEB_SHELL_PATH" "$WEB_WORKDIR" \
    "$WEB_BUNDLER" build --config Trunk.toml --dist "$WEB_BUNDLE_DIST"
  if [[ ! -f "$WEB_BUNDLE_DIST/index.html" ]]; then
    printf 'browser bundle artifact missing: %s; requested profile=subwayrat-web scope=browser-bundle\n' \
      "$WEB_BUNDLE_DIST/index.html" >&2
    return "$EX_DATAERR"
  fi
  emit_receipt subwayrat-web browser-bundle "$bundle_command_text" pass "-"
  echo "== subwayrat-web: browser smoke runner tests =="
  run_devshell_command subwayrat-web browser-smoke-core "$WEB_SHELL_PATH" "$ROOT" \
    rustc --edition=2024 --test "$WEB_SMOKE_SCRIPT" -o "$WEB_SMOKE_TEST_BIN"
  run_devshell_command subwayrat-web browser-smoke-core "$WEB_SHELL_PATH" "$ROOT" \
    "$WEB_SMOKE_TEST_BIN"
  emit_receipt subwayrat-web browser-smoke-core "$smoke_core_command_text" pass "-"
  echo "== subwayrat-web: headless browser smoke =="
  run_devshell_command subwayrat-web browser-smoke "$WEB_SHELL_PATH" "$ROOT" \
    rustc --edition=2024 "$WEB_SMOKE_SCRIPT" -o "$WEB_SMOKE_BIN"
  rm -rf "$WEB_SMOKE_ARTIFACT_DIR"
  run_devshell_command subwayrat-web browser-smoke "$WEB_SHELL_PATH" "$ROOT" \
    "$WEB_SMOKE_BIN" "$WEB_BUNDLE_DIST" "$WEB_BROWSER" "$WEB_SMOKE_ARTIFACT_DIR"
  if [[ ! -f "$WEB_SMOKE_ARTIFACT_DIR/browser-smoke-rendered.txt" ]]; then
    printf 'browser smoke artifact missing: %s; requested profile=subwayrat-web scope=browser-smoke\n' \
      "$WEB_SMOKE_ARTIFACT_DIR/browser-smoke-rendered.txt" >&2
    return "$EX_DATAERR"
  fi
  emit_receipt subwayrat-web browser-smoke "$smoke_command_text" pass "-"
  echo "== subwayrat-web: headless browser interaction smoke =="
  rm -rf "$WEB_INTERACTION_ARTIFACT_DIR"
  local scenario attempt scenario_passed
  for scenario in enter escape pointer fixture-dialog fixture-chrome fixture-knowledge fixture-theme \
    geometry-resize wheel drag drag-cancel focus meta touch-unavailable composition repeat \
    remount lifecycle; do
    scenario_passed=false
    for attempt in 1 2 3; do
      rm -rf "$WEB_INTERACTION_ARTIFACT_DIR/$scenario"
      if run_devshell_command subwayrat-web browser-interaction-smoke "$WEB_SHELL_PATH" "$ROOT" \
        "$WEB_SMOKE_BIN" "$WEB_BUNDLE_DIST" "$WEB_BROWSER" "$WEB_INTERACTION_ARTIFACT_DIR/$scenario" "$scenario"; then
        scenario_passed=true
        break
      fi
      printf 'browser interaction retry: scenario=%s attempt=%s/3\n' "$scenario" "$attempt" >&2
    done
    if [[ "$scenario_passed" != true ]] || \
      [[ ! -f "$WEB_INTERACTION_ARTIFACT_DIR/$scenario/browser-smoke-rendered.txt" ]]; then
      printf 'browser interaction smoke artifact missing or rejected: %s; requested profile=subwayrat-web scope=browser-interaction-smoke scenario=%s\n' \
        "$WEB_INTERACTION_ARTIFACT_DIR/$scenario/browser-smoke-rendered.txt" "$scenario" >&2
      return "$EX_DATAERR"
    fi
  done
  emit_receipt subwayrat-web browser-interaction-smoke "$interaction_command_text" pass "-"
  echo "== subwayrat-web: missing-redraw negative =="
  local missing_redraw_dir="$WEB_INTERACTION_ARTIFACT_DIR/missing-redraw"
  if run_devshell_command subwayrat-web browser-missing-redraw-negative "$WEB_SHELL_PATH" "$ROOT" \
    "$WEB_SMOKE_BIN" "$WEB_BUNDLE_DIST" "$WEB_BROWSER" "$missing_redraw_dir" missing-redraw; then
    printf 'missing-redraw browser negative unexpectedly passed; requested profile=subwayrat-web scope=browser-missing-redraw-negative\n' >&2
    return "$EX_DATAERR"
  fi
  if [[ ! -f "$missing_redraw_dir/browser-smoke-rendered.txt" ]]; then
    printf 'missing-redraw browser negative did not mount and capture rendered output: %s\n' \
      "$missing_redraw_dir/browser-smoke-rendered.txt" >&2
    return "$EX_DATAERR"
  fi
  emit_receipt subwayrat-web browser-missing-redraw-negative \
    "$WEB_SMOKE_BIN $WEB_BUNDLE_DIST $WEB_BROWSER $missing_redraw_dir missing-redraw (expected failure)" \
    pass "accepted-state redraw marker absent and detected"
  echo "== subwayrat-web: checked extended-input receipt =="
  run_devshell_command subwayrat-web extended-input-receipt "$WEB_SHELL_PATH" "$ROOT" \
    bash "$ROOT/tools/check-ratzilla-browser-input-evidence.sh"
  emit_receipt subwayrat-web extended-input-receipt \
    "bash tools/check-ratzilla-browser-input-evidence.sh" pass "-"
}

check_meteorite_showcase_web() {
  local command_text="bash tools/check-meteorite-showcase-web.sh"
  require_devshell_command meteorite-showcase-web bundle "$ROOT/meteorite" dx "nix develop ./meteorite"
  require_devshell_command meteorite-showcase-web browser "$ROOT/meteorite" chromium "nix develop ./meteorite"
  echo "== meteorite-showcase-web: production build, mounted render/interactions, failures, cleanup, and receipt =="
  run_devshell_command meteorite-showcase-web runtime "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-meteorite-showcase-web.sh"
  emit_receipt meteorite-showcase-web runtime "$command_text" pass "-"
}

check_iced_showcase() {
  local fmt_command_text="cargo fmt --check -p iced-widgets -p iced-showcase"
  local test_command_text="cargo test -p iced-widgets -p iced-showcase --all-targets"
  local build_command_text="cargo build -p iced-showcase --bin iced-showcase"
  local evidence_command_text="iced-showcase --validate-evidence"
  local boundary_command_text="bash tools/check-iced-boundaries.sh"
  local boundary_self_test_command_text="bash tools/check-iced-boundaries.sh --self-test"
  local smoke_command_text="bash tools/run-iced-native-smoke.sh"
  local wayland_smoke_command_text="bash tools/run-iced-wayland-smoke.sh"
  echo "== iced-showcase: format =="
  run_cargo iced-showcase format "$ROOT/ratcore" "$ROOT" fmt --check -p iced-widgets -p iced-showcase
  emit_receipt iced-showcase format "$fmt_command_text" pass "-"
  echo "== iced-showcase: tests =="
  run_cargo iced-showcase tests "$ROOT/ratcore" "$ROOT" test -p iced-widgets -p iced-showcase --all-targets
  emit_receipt iced-showcase tests "$test_command_text" pass "-"
  echo "== iced-showcase: native binary build =="
  run_cargo iced-showcase native-build "$ROOT/ratcore" "$ROOT" build -p iced-showcase --bin iced-showcase
  emit_receipt iced-showcase native-build "$build_command_text" pass "-"
  echo "== iced-showcase: checked evidence =="
  run_devshell_command iced-showcase evidence "$ROOT/ratcore" "$ROOT" \
    "$TARGET_ROOT/debug/iced-showcase" --validate-evidence
  emit_receipt iced-showcase evidence "$evidence_command_text" pass "-"
  echo "== iced-showcase: dependency boundary =="
  run_devshell_command iced-showcase dependency-boundary "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-iced-boundaries.sh"
  emit_receipt iced-showcase dependency-boundary "$boundary_command_text" pass "-"
  echo "== iced-showcase: dependency boundary negatives =="
  run_devshell_command iced-showcase dependency-boundary-negatives "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-iced-boundaries.sh" --self-test
  emit_receipt iced-showcase dependency-boundary-negatives "$boundary_self_test_command_text" pass "-"
  echo "== iced-showcase: bounded X11 native render smoke =="
  run_devshell_command iced-showcase native-smoke "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/run-iced-native-smoke.sh" \
    "$TARGET_ROOT/debug/iced-showcase" "$TARGET_ROOT/iced-native-smoke-x11-receipt.json"
  emit_receipt iced-showcase native-smoke "$smoke_command_text" pass "-"
  if [[ "${ICED_WAYLAND_SMOKE:-0}" == "1" ]]; then
    echo "== iced-showcase: bounded Wayland native render smoke =="
    run_devshell_command iced-showcase wayland-smoke "$ROOT/ratcore" "$ROOT" \
      bash "$ROOT/tools/run-iced-wayland-smoke.sh" \
      "$TARGET_ROOT/debug/iced-showcase" "$TARGET_ROOT/iced-native-smoke-wayland-receipt.json"
    emit_receipt iced-showcase wayland-smoke "$wayland_smoke_command_text" pass "-"
  else
    echo "== iced-showcase: Wayland native render smoke not run; ICED_WAYLAND_SMOKE=1 opens a window on the compositor named by WAYLAND_DISPLAY =="
  fi
}

check_headless_components() {
  local core_fmt_command_text="cargo fmt --check -p ratcore -p rat-widgets"
  local meteorite_fmt_command_text="rustfmt --edition 2024 --check --config skip_children=true <touched met-widgets files>"
  local ratcore_test_command_text="cargo test -p ratcore shared_behavior::tests"
  local meteorite_test_command_text="cargo test -p met-widgets tabs"
  local subwayrat_test_command_text="cargo test -p rat-widgets tab"
  local boundary_command_text="bash tools/check-headless-components.sh"
  echo "== headless-components: Ratcore and Subwayrat format =="
  run_cargo headless-components core-format "$ROOT/ratcore" "$ROOT" fmt --check \
    -p ratcore -p rat-widgets -p rat-tree
  emit_receipt headless-components core-format "$core_fmt_command_text" pass "-"
  echo "== headless-components: touched Meteorite format =="
  run_devshell_command headless-components meteorite-format "$ROOT/meteorite" "$ROOT/meteorite" \
    rustfmt --edition 2024 --check --config skip_children=true \
    crates/met-widgets/src/chrome/accessibility.rs \
    crates/met-widgets/src/tabs.rs \
    crates/met-widgets/src/tabs/behavior.rs \
    crates/met-widgets/src/tabs/behavior/tests.rs \
    crates/met-widgets/examples/meteorite_headless_tabs_receipt.rs \
    crates/met-tree/src/tree.rs
  emit_receipt headless-components meteorite-format "$meteorite_fmt_command_text" pass "-"
  echo "== headless-components: Ratcore contracts and tabs pilot =="
  run_cargo headless-components ratcore-tests "$ROOT/ratcore" "$ROOT" \
    test -p ratcore shared_behavior::tests
  emit_receipt headless-components ratcore-tests "$ratcore_test_command_text" pass "-"
  echo "== headless-components: Meteorite adapter =="
  run_cargo headless-components meteorite-tests "$ROOT/meteorite" "$ROOT" \
    test -p met-widgets tabs
  emit_receipt headless-components meteorite-tests "$meteorite_test_command_text" pass "-"
  echo "== headless-components: Subwayrat adapter =="
  run_cargo headless-components subwayrat-tests "$ROOT/ratcore" "$ROOT" \
    test -p rat-widgets tab
  emit_receipt headless-components subwayrat-tests "$subwayrat_test_command_text" pass "-"
  echo "== headless-components: dependency boundary and cross-adapter evidence =="
  run_devshell_command headless-components boundaries "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-headless-components.sh"
  emit_receipt headless-components boundaries "$boundary_command_text" pass "-"
}

check_headless_conformance() {
  local command_text="bash tools/check-headless-conformance.sh"
  echo "== headless-conformance: Core 10 canonical scripts, adapter rail, and mounted coverage =="
  run_devshell_command headless-conformance verify "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-headless-conformance.sh"
  emit_receipt headless-conformance verify "$command_text" pass "-"
}

check_date_picker_model() {
  local fmt_command_text="cargo fmt --check -p ratcore -p rat-datepicker -p met-datepicker"
  local check_command_text="bash tools/check-date-picker-model.sh"
  echo "== date-picker-model: touched package format =="
  run_cargo date-picker-model format "$ROOT/ratcore" "$ROOT" fmt --check \
    -p ratcore -p rat-datepicker -p met-datepicker
  emit_receipt date-picker-model format "$fmt_command_text" pass "-"
  echo "== date-picker-model: reducer, projection, adapters, boundaries, and strict lint =="
  run_devshell_command date-picker-model verification "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-date-picker-model.sh"
  emit_receipt date-picker-model verification "$check_command_text" pass "-"
}

check_docking_identities() {
  local fmt_command_text="cargo fmt --check -p ratcore -p met-docking"
  local ratcore_test_command_text="cargo test -p ratcore arrange_core::tests"
  local meteorite_test_command_text="cargo test -p met-docking"
  local boundary_command_text="bash tools/check-docking-identities.sh"
  echo "== docking-identities: touched package format =="
  run_cargo docking-identities format "$ROOT/ratcore" "$ROOT" fmt --check -p ratcore -p met-docking
  emit_receipt docking-identities format "$fmt_command_text" pass "-"
  echo "== docking-identities: Ratcore typed docking tests =="
  run_cargo docking-identities ratcore-tests "$ROOT/ratcore" "$ROOT" \
    test -p ratcore arrange_core::tests
  emit_receipt docking-identities ratcore-tests "$ratcore_test_command_text" pass "-"
  echo "== docking-identities: Meteorite migration and persistence tests =="
  run_cargo docking-identities meteorite-tests "$ROOT/meteorite" "$ROOT" \
    test -p met-docking
  emit_receipt docking-identities meteorite-tests "$meteorite_test_command_text" pass "-"
  echo "== docking-identities: static boundaries and checked evidence =="
  run_devshell_command docking-identities boundaries "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-docking-identities.sh"
  emit_receipt docking-identities boundaries "$boundary_command_text" pass "-"
}

check_browser_accessibility_runtime() {
  local fmt_command_text="rustfmt --edition 2024 --check <browser accessibility touched Rust files and harness modules>"
  local ordinary_command_text="cargo check -p ratcore -p met-widgets -p met-accessibility-runtime-fixture -p rat-widgets"
  local focused_test_command_text="cargo test -p ratcore attention_core::accessibility::tests; cargo test -p met-widgets chrome::accessibility::tests; cargo test -p met-widgets mounted_knowledge_graph; cargo clippy --manifest-path tools/browser-accessibility-harness/Cargo.toml --all-targets -- -D warnings"
  local runtime_command_text="bash tools/check-browser-accessibility-runtime.sh"
  local boundary_command_text="bash tools/check-browser-accessibility-boundaries.sh"
  require_devshell_command browser-accessibility-runtime fixture-build "$ROOT/meteorite" dx "nix develop ./meteorite"
  require_devshell_command browser-accessibility-runtime browser-runtime "$ROOT/meteorite" "${METEORITE_ACCESSIBILITY_BROWSER:-chromium}" "nix develop ./meteorite or METEORITE_ACCESSIBILITY_BROWSER=<browser>"
  echo "== browser-accessibility-runtime: focused format =="
  run_devshell_command browser-accessibility-runtime package-format "$ROOT/meteorite" "$ROOT" \
    rustfmt --edition 2024 --check --config-path "$ROOT/meteorite/rustfmt.toml" \
    "$ROOT/meteorite/crates/met-widgets/src/browser_accessibility.rs" \
    "$ROOT/meteorite/crates/met-widgets/src/mounted_knowledge_graph.rs" \
    "$ROOT/meteorite/crates/met-widgets/examples/browser_accessibility_manifest.rs" \
    "$ROOT/meteorite/crates/met-accessibility-runtime-fixture/src/main.rs"
  run_devshell_command browser-accessibility-runtime harness-format "$ROOT/ratcore" "$ROOT" \
    rustfmt --edition 2024 --check \
    "$ROOT/tools/browser-accessibility-harness/src/main.rs" \
    "$ROOT/tools/browser-accessibility-harness/src/harness/core.rs" \
    "$ROOT/tools/browser-accessibility-harness/src/harness/input.rs" \
    "$ROOT/tools/browser-accessibility-harness/src/harness/validation.rs" \
    "$ROOT/tools/browser-accessibility-harness/src/harness/capture.rs" \
    "$ROOT/tools/browser-accessibility-harness/src/harness/normalization.rs" \
    "$ROOT/tools/browser-accessibility-harness/src/harness/runtime.rs" \
    "$ROOT/tools/browser-accessibility-harness/src/harness/self_test.rs"
  emit_receipt browser-accessibility-runtime format "$fmt_command_text" pass "-"
  echo "== browser-accessibility-runtime: ordinary package independence =="
  run_cargo browser-accessibility-runtime ordinary-build "$ROOT/meteorite" "$ROOT" \
    check -p ratcore -p met-widgets -p met-accessibility-runtime-fixture -p rat-widgets
  emit_receipt browser-accessibility-runtime ordinary-build "$ordinary_command_text" pass "-"
  echo "== browser-accessibility-runtime: semantic/action, production projection, and strict harness checks =="
  run_cargo browser-accessibility-runtime semantic-tests "$ROOT/ratcore" "$ROOT" \
    test -p ratcore attention_core::accessibility::tests
  run_cargo browser-accessibility-runtime projection-tests "$ROOT/meteorite" "$ROOT" \
    test -p met-widgets chrome::accessibility::tests
  run_cargo browser-accessibility-runtime mounted-knowledge-graph-tests "$ROOT/meteorite" "$ROOT" \
    test -p met-widgets mounted_knowledge_graph
  run_devshell_command browser-accessibility-runtime harness-clippy "$ROOT/ratcore" "$ROOT" \
    cargo clippy --manifest-path "$ROOT/tools/browser-accessibility-harness/Cargo.toml" \
    --all-targets -- -D warnings
  emit_receipt browser-accessibility-runtime focused-tests "$focused_test_command_text" pass "-"
  echo "== browser-accessibility-runtime: mounted fixture, pinned browser, negatives, and freshness =="
  run_devshell_command browser-accessibility-runtime runtime "$ROOT/meteorite" "$ROOT" \
    env METEORITE_ACCESSIBILITY_BROWSER="${METEORITE_ACCESSIBILITY_BROWSER:-chromium}" \
    bash "$ROOT/tools/check-browser-accessibility-runtime.sh"
  emit_receipt browser-accessibility-runtime runtime "$runtime_command_text" pass "-"
  echo "== browser-accessibility-runtime: dependency and authority boundaries =="
  run_devshell_command browser-accessibility-runtime boundaries "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-browser-accessibility-boundaries.sh"
  emit_receipt browser-accessibility-runtime boundaries "$boundary_command_text" pass "-"
}

check_backend_neutral_input() {
  local boundary_command_text="bash tools/check-backend-neutral-input.sh"
  local wasm_command_text="cargo check --locked --target wasm32-unknown-unknown -p rat-keymap -p rat-tree -p rat-leaderkey"
  local browser_command_text="workspace subwayrat-web profile"
  echo "== backend-neutral-input: logical maps, widget reducers, adapters, dependency graphs, replay, and evidence =="
  run_devshell_command backend-neutral-input boundaries "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-backend-neutral-input.sh"
  emit_receipt backend-neutral-input boundaries "$boundary_command_text" pass "-"
  echo "== backend-neutral-input: portable reusable WASM graph =="
  run_cargo backend-neutral-input wasm "$ROOT/meteorite" "$ROOT" \
    check --locked --target wasm32-unknown-unknown -p rat-keymap -p rat-tree -p rat-leaderkey
  emit_receipt backend-neutral-input wasm "$wasm_command_text" pass "-"
  echo "== backend-neutral-input: linked WASM and mounted Ratzilla browser behavior =="
  check_subwayrat_web
  emit_receipt backend-neutral-input browser "$browser_command_text" pass "-"
}

check_wasm_library_coverage() {
  local command_text="bash tools/check-wasm-library-coverage.sh"
  echo "== wasm-library-coverage: generated profiles, caller-owned IDs, exact WASM compile, and native regressions =="
  run_devshell_command wasm-library-coverage policy "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-wasm-library-coverage.sh"
  emit_receipt wasm-library-coverage policy "$command_text" pass "-"
}

check_host_portability_matrix_policy() {
  local command_text="bash tools/check-host-portability-matrix.sh policy"
  echo "== host-portability-matrix-policy: profiles, receipts, malformed seeds, workflow, and generated freshness =="
  run_devshell_command host-portability-matrix-policy policy "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-host-portability-matrix.sh" policy
  emit_receipt host-portability-matrix-policy policy "$command_text" pass "-"
}

check_host_portability_matrix() {
  local command_text="bash tools/check-host-portability-matrix.sh gate"
  check_host_portability_matrix_policy
  echo "== host-portability-matrix: all exact maintained cells =="
  run_devshell_command host-portability-matrix aggregate "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-host-portability-matrix.sh" gate
  emit_receipt host-portability-matrix aggregate "$command_text" pass "-"
}

check_downstream_authority() {
  local fmt_command_text="rustfmt --edition 2024 --check tools/downstream-authority-examples.rs"
  local test_command_text="bash tools/check-downstream-authority.sh"
  local build_command_text="cargo check -p ratcore -p rat-widgets -p met-widgets"
  echo "== downstream-authority: example format =="
  run_devshell_command downstream-authority format "$ROOT/ratcore" "$ROOT" \
    rustfmt --edition 2024 --check "$ROOT/tools/downstream-authority-examples.rs"
  emit_receipt downstream-authority format "$fmt_command_text" pass "-"
  echo "== downstream-authority: inventory, matrix, examples, negatives, and metadata boundary =="
  run_devshell_command downstream-authority contract "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-downstream-authority.sh"
  emit_receipt downstream-authority contract "$test_command_text" pass "-"
  echo "== downstream-authority: ordinary reusable package builds =="
  run_cargo downstream-authority packages "$ROOT/meteorite" "$ROOT" \
    check -p ratcore -p rat-widgets -p met-widgets
  emit_receipt downstream-authority packages "$build_command_text" pass "-"
}

check_downstream_authority_compat() {
  local source="${TILE_SOURCE:-}"
  if [[ -z "$source" ]]; then
    echo "TILE_SOURCE is required; absent optional downstream evidence is non-passing" >&2
    return "$EX_DATAERR"
  fi
  require_devshell_command downstream-authority-compat tile-cargo "$source" cargo \
    "TILE_SOURCE=/absolute/path/to/clean/pinned/tile nix develop \$TILE_SOURCE"
  echo "== downstream-authority-compat: clean pinned Tile source compile only =="
  run_devshell_command downstream-authority-compat tile-tui "$source" "$ROOT" \
    env TILE_SOURCE="$source" bash "$ROOT/tools/check-tile-compatibility.sh"
  emit_receipt downstream-authority-compat tile-tui \
    "TILE_SOURCE=<clean-pinned-source> cargo check --locked -p tile-tui" pass "-"
}

check_spreadsheet_addresses() {
  local format_command_text="cargo fmt --check -p rat-spreadsheet -p rat-showcase"
  local test_command_text="cargo test -p rat-spreadsheet --all-features"
  local clippy_command_text="cargo clippy -p rat-spreadsheet --all-features --all-targets -- -D warnings"
  local showcase_command_text="cargo check -p rat-showcase"
  local evidence_command_text="bash tools/check-spreadsheet-addresses.sh"
  echo "== spreadsheet-addresses: focused package formatting =="
  run_cargo spreadsheet-addresses format "$ROOT/ratcore" "$ROOT" fmt --check -p rat-spreadsheet -p rat-showcase
  emit_receipt spreadsheet-addresses format "$format_command_text" pass "-"
  echo "== spreadsheet-addresses: package tests and typed migration =="
  run_cargo spreadsheet-addresses tests "$ROOT/ratcore" "$ROOT" test -p rat-spreadsheet --all-features
  emit_receipt spreadsheet-addresses tests "$test_command_text" pass "-"
  echo "== spreadsheet-addresses: strict package lint =="
  run_cargo spreadsheet-addresses clippy "$ROOT/ratcore" "$ROOT" clippy -p rat-spreadsheet --all-features --all-targets -- -D warnings
  emit_receipt spreadsheet-addresses clippy "$clippy_command_text" pass "-"
  echo "== spreadsheet-addresses: downstream showcase compile =="
  run_cargo spreadsheet-addresses showcase "$ROOT/ratcore" "$ROOT" check -p rat-showcase
  emit_receipt spreadsheet-addresses showcase "$showcase_command_text" pass "-"
  echo "== spreadsheet-addresses: inventory, negative signatures, and checked receipt =="
  run_devshell_command spreadsheet-addresses evidence "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-spreadsheet-addresses.sh"
  emit_receipt spreadsheet-addresses evidence "$evidence_command_text" pass "-"
}

check_text_selection() {
  local command_text="bash tools/check-text-selection.sh"
  echo "== text-selection: grapheme/cell snapshots, exact extraction, Unicode runs, adapter and clipboard boundaries =="
  run_devshell_command text-selection contract "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-text-selection.sh"
  emit_receipt text-selection contract "$command_text" pass "-"
}

check_prompt_completion() {
  local ratcore_command_text="cargo test -p ratcore interaction_core::tests; cargo test -p ratcore command_palette"
  local subway_command_text="cargo test -p rat-fuzzy"
  local meteorite_command_text="cargo test -p met-command-palette; cargo test -p met-hooks"
  local evidence_command_text="bash tools/check-prompt-completion.sh"
  echo "== prompt-completion: focused formatting =="
  run_cargo prompt-completion format "$ROOT/ratcore" "$ROOT" fmt --check -p ratcore -p rat-fuzzy -p met-command-palette
  emit_receipt prompt-completion format "cargo fmt --check -p ratcore -p rat-fuzzy -p met-command-palette" pass "-"
  echo "== prompt-completion: Ratcore session and action-adapter reducers =="
  run_cargo prompt-completion ratcore-session "$ROOT/ratcore" "$ROOT" test -p ratcore interaction_core::tests
  run_cargo prompt-completion ratcore-action "$ROOT/ratcore" "$ROOT" test -p ratcore command_palette
  emit_receipt prompt-completion ratcore "$ratcore_command_text" pass "-"
  echo "== prompt-completion: Subwayrat production fuzzy adapter =="
  run_cargo prompt-completion subwayrat "$ROOT/ratcore" "$ROOT" test -p rat-fuzzy
  emit_receipt prompt-completion subwayrat "$subway_command_text" pass "-"
  echo "== prompt-completion: Meteorite production action adapter and controlled binding =="
  run_cargo prompt-completion meteorite-palette "$ROOT/meteorite" "$ROOT" test -p met-command-palette
  run_cargo prompt-completion meteorite-hooks "$ROOT/meteorite" "$ROOT" test -p met-hooks
  emit_receipt prompt-completion meteorite "$meteorite_command_text" pass "-"
  echo "== prompt-completion: source, inventory, replay, privacy, and dependency boundaries =="
  run_devshell_command prompt-completion evidence "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-prompt-completion.sh"
  emit_receipt prompt-completion evidence "$evidence_command_text" pass "-"
}

check_host_portability() {
  local format_command_text="cargo fmt --check -p ratcore"
  local test_command_text="cargo test -p ratcore host_portability"
  local boundary_command_text="bash tools/check-host-portability.sh"
  echo "== host-portability: Ratcore format =="
  run_cargo host-portability format "$ROOT/ratcore" "$ROOT" fmt --check -p ratcore
  emit_receipt host-portability format "$format_command_text" pass "-"
  echo "== host-portability: pure policy, malformed seeds, and evidence grades =="
  run_cargo host-portability tests "$ROOT/ratcore" "$ROOT" test -p ratcore host_portability
  emit_receipt host-portability tests "$test_command_text" pass "-"
  echo "== host-portability: metadata, source/dependency, purity, and generated boundaries =="
  run_devshell_command host-portability boundaries "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-host-portability.sh"
  emit_receipt host-portability boundaries "$boundary_command_text" pass "-"
}

check_reusable_host_effects() {
  local format_command_text="cargo fmt --check for affected Subwayrat packages plus touched Meteorite rustfmt"
  local subway_test_command_text="cargo test for rat-selection/rat-image/rat-widgets/rat-diff/rat-inline plus rat-showcase check"
  local meteorite_test_command_text="focused met-overlay toast and met-widgets searchable-select tests"
  local clippy_command_text="cargo clippy --no-deps -D warnings for pure touched Subwayrat packages"
  local default_command_text="cargo check default and no-default reusable profiles"
  local wasm_command_text="cargo check --target wasm32-unknown-unknown for reusable and web profiles"
  local windows_command_text="cargo check -Z build-std=std,panic_abort --target x86_64-pc-windows-msvc -p rat-image"
  local boundary_command_text="bash tools/check-reusable-host-effects.sh plus portability/terminal/authority rails"
  echo "== reusable-host-effects: affected package format =="
  run_cargo reusable-host-effects format "$ROOT/ratcore" "$ROOT" fmt --check \
    -p rat-selection -p rat-image -p rat-widgets -p rat-diff -p rat-inline -p rat-showcase
  run_devshell_command reusable-host-effects meteorite-format "$ROOT/meteorite" "$ROOT" \
    rustfmt --edition 2024 --check \
    "$ROOT/meteorite/crates/met-overlay/src/toast.rs" \
    "$ROOT/meteorite/crates/met-widgets/src/searchable_select.rs"
  emit_receipt reusable-host-effects format "$format_command_text" pass "-"
  echo "== reusable-host-effects: Subwayrat pure contracts and native adapter =="
  run_cargo reusable-host-effects subwayrat-tests "$ROOT/ratcore" "$ROOT" test --locked \
    -p rat-selection -p rat-image -p rat-widgets -p rat-diff -p rat-inline
  run_cargo reusable-host-effects native-shell "$ROOT/ratcore" "$ROOT" check --locked -p rat-showcase
  emit_receipt reusable-host-effects subwayrat "$subway_test_command_text" pass "-"
  echo "== reusable-host-effects: strict pure-package Clippy =="
  run_cargo reusable-host-effects clippy "$ROOT/ratcore" "$ROOT" clippy --locked \
    -p rat-selection -p rat-widgets -p rat-diff --all-targets --no-deps -- -D warnings
  emit_receipt reusable-host-effects clippy "$clippy_command_text" pass "-"
  echo "== reusable-host-effects: focused Meteorite supplied-time and no-executor behavior =="
  run_cargo reusable-host-effects meteorite-toast "$ROOT/meteorite" "$ROOT" test --locked -p met-overlay toast
  run_cargo reusable-host-effects meteorite-select "$ROOT/meteorite" "$ROOT" test --locked -p met-widgets searchable_select
  emit_receipt reusable-host-effects meteorite "$meteorite_test_command_text" pass "-"
  echo "== reusable-host-effects: default/no-default ownership =="
  run_cargo reusable-host-effects default "$ROOT/ratcore" "$ROOT" check --locked \
    -p rat-selection -p rat-image -p rat-widgets -p rat-diff
  run_cargo reusable-host-effects no-default "$ROOT/ratcore" "$ROOT" check --locked --no-default-features \
    -p rat-selection -p rat-image -p rat-widgets -p rat-diff
  emit_receipt reusable-host-effects defaults "$default_command_text" pass "-"
  echo "== reusable-host-effects: WASM reusable and web profiles =="
  run_cargo reusable-host-effects wasm-reusable "$ROOT/meteorite" "$ROOT" check --locked \
    --target "$WASM_TARGET" --no-default-features \
    -p rat-selection -p rat-image -p rat-widgets -p rat-diff
  run_cargo reusable-host-effects wasm-meteorite "$ROOT/meteorite" "$ROOT" check --locked \
    --target "$WASM_TARGET" -p met-widgets -p met-overlay \
    --features met-widgets/web,met-overlay/web
  emit_receipt reusable-host-effects wasm "$wasm_command_text" pass "-"
  echo "== reusable-host-effects: exact Windows rat-image compile =="
  run_cargo reusable-host-effects windows-rat-image "$ROOT/meteorite" "$ROOT" check \
    -Z build-std=std,panic_abort --locked --target x86_64-pc-windows-msvc -p rat-image --lib
  emit_receipt reusable-host-effects windows "$windows_command_text" pass "-"
  echo "== reusable-host-effects: source/dependency, portability, terminal-image, and authority rails =="
  run_devshell_command reusable-host-effects boundaries "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-reusable-host-effects.sh"
  run_devshell_command reusable-host-effects portability "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-host-portability.sh"
  run_devshell_command reusable-host-effects terminal-image "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-terminal-image-boundary.sh"
  run_devshell_command reusable-host-effects authority "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-downstream-authority.sh"
  emit_receipt reusable-host-effects boundaries "$boundary_command_text" pass "-"
}

check_mounted_tabs_policy() {
  local command_text="bash tools/check-mounted-tabs-conformance.sh policy"
  echo "== mounted-tabs-policy: closed scenarios, checked receipts, privacy, and boundaries =="
  run_devshell_command mounted-tabs-policy policy "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-mounted-tabs-conformance.sh" policy
  emit_receipt mounted-tabs-policy policy "$command_text" pass "-"
}

check_mounted_tabs_runtime() {
  local command_text="bash tools/check-mounted-tabs-conformance.sh runtime"
  require_devshell_command mounted-tabs-runtime bundle "$ROOT/meteorite" dx "nix develop ./meteorite"
  require_devshell_command mounted-tabs-runtime browser "$ROOT/meteorite" chromium "nix develop ./meteorite"
  echo "== mounted-tabs-runtime: exact Chromium and Linux PTY direct receipts =="
  run_devshell_command mounted-tabs-runtime runtime "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-mounted-tabs-conformance.sh" runtime
  emit_receipt mounted-tabs-runtime runtime "$command_text" pass "-"
}

check_terminal_image_boundary() {
  local command_text="bash tools/check-terminal-image-boundary.sh"
  echo "== terminal-image-boundary: finite admission, preparation, writer, dependencies, and authority =="
  run_devshell_command terminal-image-boundary contract "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-terminal-image-boundary.sh"
  emit_receipt terminal-image-boundary contract "$command_text" pass "-"
}

check_terminal_glyph_boundary() {
  local boundary_command="bash tools/check-terminal-glyph-boundary.sh"
  local test_command="cargo test -p rat-glyph"
  echo "== terminal-glyph-boundary: checked Glyph Protocol writer =="
  run_devshell_command terminal-glyph-boundary contract "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-terminal-glyph-boundary.sh"
  emit_receipt terminal-glyph-boundary contract "$boundary_command" pass "-"
  run_cargo terminal-glyph-boundary rat-glyph "$ROOT/ratcore" "$ROOT" test -p rat-glyph
  emit_receipt terminal-glyph-boundary rat-glyph "$test_command" pass "-"
}

check_terminal_integrity() {
  local command_text="bash tools/check-terminal-integrity.sh runtime"
  echo "== terminal-integrity: reference oracle, Kitty, starter PTY, and renderer PTY cases =="
  run_devshell_command terminal-integrity runtime "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-terminal-integrity.sh" runtime
  emit_receipt terminal-integrity runtime "$command_text" pass "-"
}

check_arlan_vault_port_catalog() {
  local command_text="bash tools/check-arlan-vault-port-catalog.sh"
  echo "== arlan-vault-port-catalog: immutable snapshot and 39-row contract =="
  bash "$ROOT/tools/check-arlan-vault-port-catalog.sh"
  emit_receipt arlan-vault-port-catalog contract "$command_text" pass "-"
}

check_arlan_vault_batches() {
  local command_text="bash tools/check-arlan-vault-batches.sh"
  echo "== arlan-vault-batches: semantic ports and authority boundaries =="
  bash "$ROOT/tools/check-arlan-vault-batches.sh"
  emit_receipt arlan-vault-batches contract "$command_text" pass "-"
}

check_arlan_vault_showcase() {
  local command_text="bash tools/check-arlan-vault-runtime.sh policy"
  echo "== arlan-vault-showcase: shared fixtures, receipts, edge states, and target-grade matrix =="
  run_devshell_command arlan-vault-showcase policy "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-arlan-vault-runtime.sh" policy
  emit_receipt arlan-vault-showcase policy "$command_text" pass "-"
}

check_arlan_vault_runtime() {
  local command_text="bash tools/check-arlan-vault-runtime.sh runtime"
  require_devshell_command arlan-vault-runtime bundle "$ROOT/meteorite" dx "nix develop ./meteorite"
  require_devshell_command arlan-vault-runtime browser "$ROOT/meteorite" chromium "nix develop ./meteorite"
  echo "== arlan-vault-runtime: repeated exact Linux PTY and pinned Chromium receipts =="
  run_devshell_command arlan-vault-runtime runtime "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-arlan-vault-runtime.sh" runtime
  emit_receipt arlan-vault-runtime runtime "$command_text" pass "-"
}

check_component_ir_pilot() {
  local command_text="bash tools/check-component-ir-pilot.sh"
  echo "== component-ir-pilot: inventory, alternatives gate, unchanged adapters, and absence boundaries =="
  run_devshell_command component-ir-pilot evaluation "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-component-ir-pilot.sh"
  emit_receipt component-ir-pilot evaluation "$command_text" pass "-"
}

check_application_persistence() {
  local native_command_text="bash tools/check-application-persistence.sh"
  local browser_command_text="cargo test/clippy/check --target wasm32-unknown-unknown -p met-hooks"
  echo "== application-persistence: private native adapter, migration, messages, and authority =="
  run_devshell_command application-persistence native "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-application-persistence.sh"
  emit_receipt application-persistence native "$native_command_text" pass "-"
  echo "== application-persistence: truthful native and wasm browser hook =="
  run_cargo application-persistence browser-native "$ROOT/meteorite" "$ROOT" test -p met-hooks
  run_cargo application-persistence browser-clippy "$ROOT/meteorite" "$ROOT" clippy -p met-hooks --all-targets -- -D warnings
  run_cargo application-persistence browser-wasm "$ROOT/meteorite" "$ROOT" check --locked -p met-hooks --target wasm32-unknown-unknown
  emit_receipt application-persistence browser "$browser_command_text" pass "-"
}

check_browser_persistence_runtime() {
  local command_text="bash tools/check-browser-persistence-runtime.sh"
  require_devshell_command browser-persistence-runtime bundle "$ROOT/meteorite" dx "nix develop ./meteorite"
  require_devshell_command browser-persistence-runtime browser "$ROOT/meteorite" chromium "nix develop ./meteorite"
  echo "== browser-persistence-runtime: production hook, exact bundle/browser scenarios, failures, and receipt =="
  run_devshell_command browser-persistence-runtime runtime "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-browser-persistence-runtime.sh"
  emit_receipt browser-persistence-runtime runtime "$command_text" pass "-"
}

check_meteorite_ratzilla_embedding() {
  local command_text="bash tools/check-meteorite-ratzilla-embedding.sh"
  require_devshell_command meteorite-ratzilla-embedding bundle "$ROOT/meteorite" dx "nix develop ./meteorite"
  require_devshell_command meteorite-ratzilla-embedding browser "$ROOT/meteorite" chromium "nix develop ./meteorite"
  echo "== meteorite-ratzilla-embedding: combined Dioxus host, Ratzilla mount/input/resize/remount/cleanup, and receipt =="
  run_devshell_command meteorite-ratzilla-embedding runtime "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-meteorite-ratzilla-embedding.sh"
  emit_receipt meteorite-ratzilla-embedding runtime "$command_text" pass "-"
}

check_browser_delivery() {
  local command_text="bash tools/check-browser-delivery-evidence.sh"
  require_devshell_command browser-delivery release "$ROOT/meteorite" dx "nix develop ./meteorite"
  require_devshell_command browser-delivery chromium "$ROOT/meteorite" chromium "nix develop ./meteorite"
  require_devshell_command browser-delivery firefox "$ROOT/meteorite" firefox "nix develop ./meteorite"
  require_devshell_command browser-delivery webdriver "$ROOT/meteorite" geckodriver "nix develop ./meteorite"
  echo "== browser-delivery: repeated release manifests, self-contained assets, budgets, paths, headers, and engines =="
  run_devshell_command browser-delivery release-runtime "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-browser-delivery-evidence.sh"
  emit_receipt browser-delivery release-runtime "$command_text" pass "-"
}

check_browser_application_effects() {
  local command_text="bash tools/check-browser-application-effects.sh"
  require_devshell_command browser-application-effects bundle "$ROOT/meteorite" dx "nix develop ./meteorite"
  require_devshell_command browser-application-effects browser "$ROOT/meteorite" chromium "nix develop ./meteorite"
  echo "== browser-application-effects: authority, direct clipboard/import/export, invalid state, cleanup, and receipt =="
  run_devshell_command browser-application-effects runtime "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-browser-application-effects.sh"
  emit_receipt browser-application-effects runtime "$command_text" pass "-"
}

check_editor_document_view_evaluation() {
  local fmt_command_text="rustfmt --edition 2024 --check tools/editor-document-view-evaluation.rs"
  local evaluation_command_text="bash tools/check-editor-document-view-evaluation.sh"
  echo "== editor-document-view-evaluation: private fixture format =="
  run_devshell_command editor-document-view-evaluation format "$ROOT/ratcore" "$ROOT" \
    rustfmt --edition 2024 --check "$ROOT/tools/editor-document-view-evaluation.rs"
  emit_receipt editor-document-view-evaluation format "$fmt_command_text" pass "-"
  echo "== editor-document-view-evaluation: inventory, positions, authority, and decision =="
  run_devshell_command editor-document-view-evaluation evidence "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-editor-document-view-evaluation.sh"
  emit_receipt editor-document-view-evaluation evidence "$evaluation_command_text" pass "-"
}

check_component_inspection_evaluation() {
  local fmt_command_text="rustfmt --edition 2024 --check tools/component-inspection-evaluation.rs"
  local evaluation_command_text="bash tools/check-component-inspection-evaluation.sh"
  echo "== component-inspection-evaluation: private fixture format =="
  run_devshell_command component-inspection-evaluation format "$ROOT/ratcore" "$ROOT" \
    rustfmt --edition 2024 --check "$ROOT/tools/component-inspection-evaluation.rs"
  emit_receipt component-inspection-evaluation format "$fmt_command_text" pass "-"
  echo "== component-inspection-evaluation: inventory, candidates, neutrality, boundaries, and decision =="
  run_devshell_command component-inspection-evaluation evidence "$ROOT/ratcore" "$ROOT" \
    bash "$ROOT/tools/check-component-inspection-evaluation.sh"
  emit_receipt component-inspection-evaluation evidence "$evaluation_command_text" pass "-"
}

check_accessibility_evals() {
  local command_text="bash tools/check-accessibility-evals.sh"
  echo "== accessibility-evals: #10 rail/receipt, #15 defer, #40 no-go, #49 local-A1 decision =="
  run_devshell_command accessibility-evals evidence "$ROOT/meteorite" "$ROOT" \
    bash "$ROOT/tools/check-accessibility-evals.sh"
  emit_receipt accessibility-evals evidence "$command_text" pass "-"
}

check_simulation_hooks() {
  local fmt_command_text="cargo fmt --check -p rats-sim"
  local test_command_text="cargo test -p rats-sim"
  local evidence_command_text="cargo run -p rats-sim --example deterministic_simulation_evidence -- --check"
  local boundary_command_text="bash tools/check-simulation-boundaries.sh"
  local bridge_command_text="CHAOSCONTROL_SOURCE=<reviewed-checkout> bash tools/check-chaoscontrol-bridge.sh --check"
  if [[ -z "${CHAOSCONTROL_SOURCE:-}" ]]; then
    echo "missing prerequisite: CHAOSCONTROL_SOURCE; requested profile=simulation-hooks scope=chaoscontrol-bridge; supported setup path=CHAOSCONTROL_SOURCE=../chaoscontrol" >&2
    return "$EX_DATAERR"
  fi
  echo "== simulation-hooks: rats-sim format =="
  run_cargo simulation-hooks format "$ROOT" "$ROOT" fmt --check -p rats-sim
  emit_receipt simulation-hooks format "$fmt_command_text" pass "-"
  echo "== simulation-hooks: focused provider-neutral tests =="
  run_cargo simulation-hooks tests "$ROOT" "$ROOT" test -p rats-sim
  emit_receipt simulation-hooks tests "$test_command_text" pass "-"
  echo "== simulation-hooks: checked headless evidence =="
  run_cargo simulation-hooks evidence "$ROOT" "$ROOT" run -p rats-sim \
    --example deterministic_simulation_evidence -- --check
  emit_receipt simulation-hooks evidence "$evidence_command_text" pass "-"
  echo "== simulation-hooks: dependency and ambient-source boundary =="
  run_devshell_command simulation-hooks dependency-boundary "$ROOT" "$ROOT" \
    bash "$ROOT/tools/check-simulation-boundaries.sh"
  emit_receipt simulation-hooks dependency-boundary "$boundary_command_text" pass "-"
  echo "== simulation-hooks: explicit ChaosControl SDK compatibility =="
  run_devshell_command simulation-hooks chaoscontrol-bridge "$ROOT/ratcore" "$ROOT" \
    env CHAOSCONTROL_SOURCE="$CHAOSCONTROL_SOURCE" bash "$ROOT/tools/check-chaoscontrol-bridge.sh" --check
  emit_receipt simulation-hooks chaoscontrol-bridge "$bridge_command_text" pass "-"
}

check_hygiene() {
  local command_text="bash tools/check-workspace-hygiene.sh ."
  echo "== hygiene: workspace inventory =="
  bash "$ROOT/tools/check-workspace-hygiene.sh" "$ROOT"
  emit_receipt hygiene workspace "$command_text" pass "-"
}

check_showcase_coverage() {
  local command_text="bash tools/check-showcase-components.sh"
  echo "== showcase-coverage: every component has an example =="
  bash "$ROOT/tools/check-showcase-components.sh"
  emit_receipt showcase-coverage workspace "$command_text" pass "-"
}

check_quality() {
  local command_text="bash tools/pre-commit-octet.sh"
  echo "== quality: Octet/TigerStyle pre-commit gate =="
  if [[ ! -f "$ROOT/tools/pre-commit-octet.sh" ]]; then
    printf 'missing prerequisite: tools/pre-commit-octet.sh; requested profile=quality scope=workspace; supported checks: %s\n' \
      "$(supported_checks_csv)" >&2
    return "$EX_DATAERR"
  fi
  bash "$ROOT/tools/pre-commit-octet.sh"
  emit_receipt quality workspace "$command_text" pass "-"
}

run_check() {
  local label="$1"
  case "$label" in
    metadata)
      check_metadata
      ;;
    ratcore)
      check_ratcore
      ;;
    ratcore-format)
      check_ratcore_format
      ;;
    met-showcase)
      check_met_showcase
      ;;
    mobile-android)
      check_mobile_android
      ;;
    mobile-iced-android)
      check_mobile_iced_android
      ;;
    mobile-folio)
      check_mobile_folio
      ;;
    rat-showcase)
      check_rat_showcase
      ;;
    starter)
      check_starter
      ;;
    consumer-test-kit)
      check_consumer_test_kit
      ;;
    performance-short)
      check_performance_short
      ;;
    performance-extended)
      check_performance_extended
      ;;
    subwayrat-web)
      check_subwayrat_web
      ;;
    meteorite-showcase-web)
      check_meteorite_showcase_web
      ;;
    meteorite-ratzilla-embedding)
      check_meteorite_ratzilla_embedding
      ;;
    browser-delivery)
      check_browser_delivery
      ;;
    iced-showcase)
      check_iced_showcase
      ;;
    headless-components)
      check_headless_components
      ;;
    headless-conformance)
      check_headless_conformance
      ;;
    date-picker-model)
      check_date_picker_model
      ;;
    mounted-tabs-policy)
      check_mounted_tabs_policy
      ;;
    mounted-tabs-runtime)
      check_mounted_tabs_runtime
      ;;
    docking-identities)
      check_docking_identities
      ;;
    spreadsheet-addresses)
      check_spreadsheet_addresses
      ;;
    text-selection)
      check_text_selection
      ;;
    prompt-completion)
      check_prompt_completion
      ;;
    host-portability)
      check_host_portability
      ;;
    reusable-host-effects)
      check_reusable_host_effects
      ;;
    backend-neutral-input)
      check_backend_neutral_input
      ;;
    wasm-library-coverage)
      check_wasm_library_coverage
      ;;
    host-portability-matrix-policy)
      check_host_portability_matrix_policy
      ;;
    host-portability-matrix)
      check_host_portability_matrix
      ;;
    browser-accessibility-runtime)
      check_browser_accessibility_runtime
      ;;
    downstream-authority)
      check_downstream_authority
      ;;
    downstream-authority-compat)
      check_downstream_authority_compat
      ;;
    terminal-image-boundary)
      check_terminal_image_boundary
      ;;
    terminal-glyph-boundary)
      check_terminal_glyph_boundary
      ;;
    terminal-integrity)
      check_terminal_integrity
      ;;
    arlan-vault-port-catalog)
      check_arlan_vault_port_catalog
      ;;
    arlan-vault-batches)
      check_arlan_vault_batches
      ;;
    arlan-vault-showcase)
      check_arlan_vault_showcase
      ;;
    arlan-vault-runtime)
      check_arlan_vault_runtime
      ;;
    component-ir-pilot)
      check_component_ir_pilot
      ;;
    application-persistence)
      check_application_persistence
      ;;
    browser-persistence-runtime)
      check_browser_persistence_runtime
      ;;
    browser-application-effects)
      check_browser_application_effects
      ;;
    editor-document-view-evaluation)
      check_editor_document_view_evaluation
      ;;
    component-inspection-evaluation)
      check_component_inspection_evaluation
      ;;
    accessibility-evals)
      check_accessibility_evals
      ;;
    simulation-hooks)
      check_simulation_hooks
      ;;
    hygiene)
      check_hygiene
      ;;
    showcase-coverage)
      check_showcase_coverage
      ;;
    quality)
      check_quality
      ;;
    all)
      check_metadata
      check_ratcore
      check_met_showcase
      check_rat_showcase
      check_iced_showcase
      check_starter
      check_consumer_test_kit
      check_performance_short
      check_headless_components
      check_date_picker_model
      check_mounted_tabs_policy
      check_docking_identities
      check_spreadsheet_addresses
      check_text_selection
      check_prompt_completion
      check_host_portability
      check_reusable_host_effects
      check_backend_neutral_input
      check_wasm_library_coverage
      check_host_portability_matrix_policy
      check_downstream_authority
      check_terminal_image_boundary
      check_terminal_glyph_boundary
      check_terminal_integrity
      check_arlan_vault_port_catalog
      check_arlan_vault_batches
      check_arlan_vault_showcase
      check_component_ir_pilot
      check_editor_document_view_evaluation
      check_component_inspection_evaluation
      check_accessibility_evals
      check_showcase_coverage
      check_hygiene
      ;;
    -h|--help|help)
      usage
      ;;
    *)
      echo "unsupported workspace check: requested profile=$label; supported checks: $(supported_checks_csv)" >&2
      usage >&2
      return "$EX_USAGE"
      ;;
  esac
}

if [[ "$#" -eq 0 ]]; then
  usage >&2
  exit "$EX_USAGE"
fi

for label in "$@"; do
  run_check "$label"
done
