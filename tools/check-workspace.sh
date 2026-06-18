#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET_ROOT="$ROOT/target/workspace-validation/no-rustc-wrapper"
EX_USAGE=64
EX_DATAERR=65

usage() {
  cat <<'USAGE'
Usage: tools/check-workspace.sh <check> [<check> ...]

Supported checks:
  ratcore       format and test the shared pure-logic crate
  met-showcase  test the Meteorite showcase through the Meteorite devshell
  rat-showcase  check the Subwayrat showcase through the root workspace toolchain
  hygiene       run workspace hygiene inventory and stale-pattern checks
  all           run ratcore, met-showcase, rat-showcase, then hygiene
USAGE
}

run_cargo() {
  local shell_path="$1"
  local workdir="$2"
  shift 2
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

check_ratcore() {
  echo "== ratcore: fmt --check =="
  run_cargo "$ROOT/ratcore" "$ROOT" fmt --check -p ratcore
  echo "== ratcore: test =="
  run_cargo "$ROOT/ratcore" "$ROOT" test -p ratcore
}

check_met_showcase() {
  echo "== met-showcase: test =="
  run_cargo "$ROOT/meteorite" "$ROOT/meteorite" test -p met-showcase
}

check_rat_showcase() {
  echo "== rat-showcase: check =="
  run_cargo "$ROOT/ratcore" "$ROOT" check -p rat-showcase
}

check_hygiene() {
  echo "== hygiene: workspace inventory =="
  bash "$ROOT/tools/check-workspace-hygiene.sh" "$ROOT"
}

run_check() {
  local label="$1"
  case "$label" in
    ratcore)
      check_ratcore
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
    all)
      check_ratcore
      check_met_showcase
      check_rat_showcase
      check_hygiene
      ;;
    -h|--help|help)
      usage
      ;;
    *)
      echo "unsupported workspace check: $label" >&2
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
