#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET_ROOT="$ROOT/target/workspace-validation/no-rustc-wrapper"
TMP_ROOT="$TARGET_ROOT/tmp"
EX_USAGE=64
EX_DATAERR=65
SUPPORTED_CHECKS=(metadata ratcore ratcore-format met-showcase mobile-android mobile-iced-android mobile-folio rat-showcase starter consumer-test-kit performance-short performance-extended subwayrat-web meteorite-showcase-web meteorite-ratzilla-embedding browser-delivery iced-showcase headless-components headless-conformance date-picker-model mounted-tabs-policy mounted-tabs-runtime docking-identities spreadsheet-addresses text-selection prompt-completion host-portability reusable-host-effects backend-neutral-input wasm-library-coverage host-portability-matrix-policy host-portability-matrix browser-accessibility-runtime downstream-authority downstream-authority-compat terminal-image-boundary terminal-glyph-boundary terminal-integrity arlan-vault-port-catalog arlan-vault-batches arlan-vault-showcase arlan-vault-runtime component-ir-pilot application-persistence browser-persistence-runtime browser-application-effects editor-document-view-evaluation component-inspection-evaluation accessibility-evals simulation-hooks showcase-coverage hygiene quality all)
DOCS_PATH="docs/workspace-validation.md"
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

Ported profiles run through `cargo xtask check <profile>`; this script keeps
the same labels and delegates them, including machine-readable blocked receipts.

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

mantle_profile_for_shell_path() {
  local shell_path="$1"
  case "$shell_path" in
    */ratcore) printf '%s' "ratcore" ;;
    */meteorite) printf '%s' "meteorite" ;;
    *) printf '%s' "default" ;;
  esac
}

use_mantle_devshell() {
  [[ "${RATS_USE_NIX:-0}" != "1" ]] \
    && command -v nu >/dev/null 2>&1 \
    && [[ -f "$ROOT/tools/mantle_shell.nu" ]]
}

run_devshell_command() {
  local profile="$1"
  local scope="$2"
  local shell_path="$3"
  local workdir="$4"
  shift 4
  if ! use_mantle_devshell; then
    require_command "$profile" "$scope" nix
  fi
  mkdir -p "$TARGET_ROOT" "$TMP_ROOT"
  local log_file
  log_file="$(mktemp "$TARGET_ROOT/devshell-output.XXXXXX.log")"
  local command_status
  set +e
  if use_mantle_devshell; then
    local mantle_profile
    mantle_profile="$(mantle_profile_for_shell_path "$shell_path")"
    (
      cd "$workdir"
      TMPDIR="$TMP_ROOT" nu "$ROOT/tools/mantle_shell.nu" \
        --repo-root "$ROOT" \
        --profile "$mantle_profile" \
        --exec env \
        TMPDIR="$TMP_ROOT" \
        CARGO_TARGET_DIR="$TARGET_ROOT" \
        RUSTC_WRAPPER= \
        RUSTC_WORKSPACE_WRAPPER= \
        "$@"
    ) 2>&1 | tee "$log_file"
    command_status="${PIPESTATUS[0]}"
  else
    (
      cd "$workdir"
      TMPDIR="$TMP_ROOT" nix develop "$shell_path" -c env \
        CARGO_TARGET_DIR="$TARGET_ROOT" \
        RUSTC_WRAPPER= \
        RUSTC_WORKSPACE_WRAPPER= \
        "$@"
    ) 2>&1 | tee "$log_file"
    command_status="${PIPESTATUS[0]}"
  fi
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
  if ! use_mantle_devshell; then
    require_command "$profile" "$scope" nix
  fi
  mkdir -p "$TARGET_ROOT" "$TMP_ROOT"
  local log_file
  log_file="$(mktemp "$TARGET_ROOT/cargo-output.XXXXXX.log")"
  local cargo_status
  set +e
  if use_mantle_devshell; then
    local mantle_profile
    mantle_profile="$(mantle_profile_for_shell_path "$shell_path")"
    (
      cd "$workdir"
      TMPDIR="$TMP_ROOT" nu "$ROOT/tools/mantle_shell.nu" \
        --repo-root "$ROOT" \
        --profile "$mantle_profile" \
        --exec env \
        TMPDIR="$TMP_ROOT" \
        CARGO_TARGET_DIR="$TARGET_ROOT" \
        RUSTC_WRAPPER= \
        RUSTC_WORKSPACE_WRAPPER= \
        cargo "$@"
    ) 2>&1 | tee "$log_file"
    cargo_status="${PIPESTATUS[0]}"
  else
    (
      cd "$workdir"
      TMPDIR="$TMP_ROOT" nix develop "$shell_path" -c env \
        CARGO_TARGET_DIR="$TARGET_ROOT" \
        RUSTC_WRAPPER= \
        RUSTC_WORKSPACE_WRAPPER= \
        cargo "$@"
    ) 2>&1 | tee "$log_file"
    cargo_status="${PIPESTATUS[0]}"
  fi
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

# Ported profiles execute through the typed CLI; this script keeps the same
# labels and devshell selection so existing invocations continue to work as
# wrappers. Pass a flake path to run from that devshell; omit it for host tools.
run_xtask_profile() {
  local profile="$1"
  local shell_path="${2:-}"
  require_command "$profile" xtask cargo
  if [[ -n "$shell_path" ]]; then
    printf '== %s: cargo xtask check %s (%s) ==\n' "$profile" "$profile" "$shell_path"
    run_devshell_command "$profile" xtask "$shell_path" "$ROOT" \
      cargo run --quiet --package rats-xtask -- check "$profile"
  else
    printf '== %s: cargo xtask check %s ==\n' "$profile" "$profile"
    (
      cd "$ROOT"
      cargo run --quiet --package rats-xtask -- check "$profile"
    )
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
  run_xtask_profile met-showcase "$ROOT/meteorite"
}

check_mobile_android() {
  run_xtask_profile mobile-android
}

check_mobile_iced_android() {
  run_xtask_profile mobile-iced-android
}

check_mobile_folio() {
  run_xtask_profile mobile-folio
}

check_rat_showcase() {
  run_xtask_profile rat-showcase "$ROOT/ratcore"
}

check_starter() {
  run_xtask_profile starter "$ROOT/ratcore"
}

check_consumer_test_kit() {
  run_xtask_profile consumer-test-kit "$ROOT/ratcore"
}

check_performance_short() {
  run_xtask_profile performance-short "$ROOT/meteorite"
}

check_performance_extended() {
  run_xtask_profile performance-extended "$ROOT/meteorite"
}

check_subwayrat_web() {
  run_xtask_profile subwayrat-web "$ROOT/meteorite"
}

check_meteorite_showcase_web() {
  run_xtask_profile meteorite-showcase-web "$ROOT/meteorite"
}

check_iced_showcase() {
  run_xtask_profile iced-showcase "$ROOT/ratcore"
}

check_headless_components() {
  run_xtask_profile headless-components "$ROOT/ratcore"
}

check_headless_conformance() {
  run_xtask_profile headless-conformance "$ROOT/ratcore"
}

check_date_picker_model() {
  run_xtask_profile date-picker-model "$ROOT/ratcore"
}

check_mounted_tabs_policy() {
  run_xtask_profile mounted-tabs-policy "$ROOT/ratcore"
}

check_mounted_tabs_runtime() {
  run_xtask_profile mounted-tabs-runtime "$ROOT/meteorite"
}

check_docking_identities() {
  run_xtask_profile docking-identities "$ROOT/ratcore"
}

check_browser_accessibility_runtime() {
  run_xtask_profile browser-accessibility-runtime "$ROOT/meteorite"
}

check_backend_neutral_input() {
  run_xtask_profile backend-neutral-input "$ROOT/ratcore"
}

check_wasm_library_coverage() {
  run_xtask_profile wasm-library-coverage "$ROOT/meteorite"
}

check_host_portability_matrix_policy() {
  run_xtask_profile host-portability-matrix-policy "$ROOT/ratcore"
}

check_host_portability_matrix() {
  run_xtask_profile host-portability-matrix "$ROOT/ratcore"
}

check_downstream_authority() {
  run_xtask_profile downstream-authority "$ROOT/ratcore"
}

check_downstream_authority_compat() {
  local source="${TILE_SOURCE:-}"
  if [[ -z "$source" ]]; then
    echo "TILE_SOURCE is required; absent optional downstream evidence is non-passing" >&2
    return "$EX_DATAERR"
  fi
  run_xtask_profile downstream-authority-compat "$source"
}

check_spreadsheet_addresses() {
  run_xtask_profile spreadsheet-addresses "$ROOT/ratcore"
}

check_text_selection() {
  run_xtask_profile text-selection "$ROOT/meteorite"
}

check_prompt_completion() {
  run_xtask_profile prompt-completion "$ROOT/ratcore"
}

check_host_portability() {
  run_xtask_profile host-portability "$ROOT/ratcore"
}

check_reusable_host_effects() {
  run_xtask_profile reusable-host-effects "$ROOT/ratcore"
}

check_terminal_image_boundary() {
  run_xtask_profile terminal-image-boundary "$ROOT/ratcore"
}

check_terminal_glyph_boundary() {
  run_xtask_profile terminal-glyph-boundary "$ROOT/ratcore"
}

check_terminal_integrity() {
  run_xtask_profile terminal-integrity "$ROOT/ratcore"
}

check_arlan_vault_port_catalog() {
  run_xtask_profile arlan-vault-port-catalog
}

check_arlan_vault_batches() {
  run_xtask_profile arlan-vault-batches
}

check_arlan_vault_showcase() {
  run_xtask_profile arlan-vault-showcase "$ROOT/meteorite"
}

check_arlan_vault_runtime() {
  run_xtask_profile arlan-vault-runtime "$ROOT/meteorite"
}

check_component_ir_pilot() {
  run_xtask_profile component-ir-pilot "$ROOT/ratcore"
}

check_application_persistence() {
  run_xtask_profile application-persistence "$ROOT/ratcore"
}

check_browser_persistence_runtime() {
  run_xtask_profile browser-persistence-runtime "$ROOT/meteorite"
}

check_meteorite_ratzilla_embedding() {
  run_xtask_profile meteorite-ratzilla-embedding "$ROOT/meteorite"
}

check_browser_delivery() {
  run_xtask_profile browser-delivery "$ROOT/meteorite"
}

check_browser_application_effects() {
  run_xtask_profile browser-application-effects "$ROOT/meteorite"
}

check_editor_document_view_evaluation() {
  run_xtask_profile editor-document-view-evaluation "$ROOT/ratcore"
}

check_component_inspection_evaluation() {
  run_xtask_profile component-inspection-evaluation "$ROOT/ratcore"
}

check_accessibility_evals() {
  run_xtask_profile accessibility-evals "$ROOT/meteorite"
}

check_simulation_hooks() {
  run_xtask_profile simulation-hooks "$ROOT"
}

check_hygiene() {
  local command_text="bash tools/check-workspace-hygiene.sh ."
  echo "== hygiene: workspace inventory =="
  bash "$ROOT/tools/check-workspace-hygiene.sh" "$ROOT"
  emit_receipt hygiene workspace "$command_text" pass "-"
}

check_showcase_coverage() {
  run_xtask_profile showcase-coverage
}

check_quality() {
  run_xtask_profile quality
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
