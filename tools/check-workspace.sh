#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET_ROOT="$ROOT/target/workspace-validation/no-rustc-wrapper"
EX_USAGE=64
EX_DATAERR=65
SUPPORTED_CHECKS=(metadata ratcore ratcore-format met-showcase rat-showcase hygiene quality all)
DOCS_PATH="docs/workspace-validation.md"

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
  rat-showcase   check the Subwayrat showcase through the root workspace toolchain
  hygiene        run workspace hygiene inventory and stale-pattern checks
  quality        run the Octet/TigerStyle pre-commit quality gate
  all            run metadata, ratcore, met-showcase, rat-showcase, then hygiene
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

run_cargo() {
  local profile="$1"
  local scope="$2"
  local shell_path="$3"
  local workdir="$4"
  shift 4
  require_command "$profile" "$scope" nix
  mkdir -p "$TARGET_ROOT"
  local log_file
  log_file="$(mktemp "$TARGET_ROOT/cargo-output.XXXXXX.log")"
  local cargo_status
  set +e
  (
    cd "$workdir"
    nix develop "$shell_path" -c env \
      CARGO_TARGET_DIR="$TARGET_ROOT" \
      RUSTC_WRAPPER= \
      RUSTC_WORKSPACE_WRAPPER= \
      cargo "$@"
  ) 2>&1 | tee "$log_file"
  cargo_status="${PIPESTATUS[0]}"
  set -e
  if [[ "$cargo_status" -ne 0 ]]; then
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

check_rat_showcase() {
  local command_text="cargo check -p rat-showcase"
  echo "== rat-showcase: check =="
  run_cargo rat-showcase rat-showcase "$ROOT/ratcore" "$ROOT" check -p rat-showcase
  emit_receipt rat-showcase rat-showcase "$command_text" pass "-"
}

check_hygiene() {
  local command_text="bash tools/check-workspace-hygiene.sh ."
  echo "== hygiene: workspace inventory =="
  bash "$ROOT/tools/check-workspace-hygiene.sh" "$ROOT"
  emit_receipt hygiene workspace "$command_text" pass "-"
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
    rat-showcase)
      check_rat_showcase
      ;;
    hygiene)
      check_hygiene
      ;;
    quality)
      check_quality
      ;;
    all)
      check_metadata
      check_ratcore
      check_met_showcase
      check_rat_showcase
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
