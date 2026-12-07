#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEFAULT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
MODE="full"
ROOT="$DEFAULT_ROOT"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --manifest-only)
      MODE="manifest"
      shift
      ;;
    --root)
      ROOT="$2"
      shift 2
      ;;
    *)
      echo "unsupported argument: $1" >&2
      exit 2
      ;;
  esac
done

CONSTRUCTION_FAILED=1
allowed_dependencies=("ratcore" "blake3")

trim() {
  local value="$1"
  value="${value#"${value%%[![:space:]]*}"}"
  value="${value%"${value##*[![:space:]]}"}"
  printf '%s' "$value"
}

is_allowed_dependency() {
  local dependency="$1"
  local allowed
  for allowed in "${allowed_dependencies[@]}"; do
    if [[ "$dependency" == "$allowed" ]]; then
      return 0
    fi
  done
  return 1
}

check_manifest() {
  local manifest="$ROOT/crates/rats-sim/Cargo.toml"
  local status=0
  if [[ ! -f "$manifest" ]]; then
    echo "rats-sim boundary violation: missing $manifest" >&2
    return "$CONSTRUCTION_FAILED"
  fi
  if ! grep -Eq '^name[[:space:]]*=[[:space:]]*"rats-sim"' "$manifest"; then
    echo "rats-sim boundary violation: package name must be rats-sim" >&2
    status="$CONSTRUCTION_FAILED"
  fi

  local section=""
  local line
  while IFS= read -r line; do
    line="${line%$'\r'}"
    if [[ "$line" =~ ^[[:space:]]*\[(.+)\][[:space:]]*$ ]]; then
      section="${BASH_REMATCH[1]}"
      continue
    fi
    if [[ -z "$(trim "$line")" || "$(trim "$line")" == \#* ]]; then
      continue
    fi
    if [[ "$section" == *"dependencies"* && "$line" == *=* ]]; then
      local dependency
      dependency="$(trim "${line%%=*}")"
      dependency="${dependency%%.*}"
      dependency="$(trim "$dependency")"
      if ! is_allowed_dependency "$dependency"; then
        echo "rats-sim boundary violation: rats-sim must not depend on $dependency" >&2
        status="$CONSTRUCTION_FAILED"
      fi
    fi
  done < "$manifest"

  if [[ "$status" -eq 0 ]]; then
    echo "rats-sim manifest boundary passed: dependencies=${allowed_dependencies[*]}"
  fi
  return "$status"
}

check_moved_modules() {
  local status=0
  if [[ -d "$ROOT/ratcore/src/simulation" || -d "$ROOT/ratcore/src/evidence" ]]; then
    echo "rats-sim boundary violation: simulation or replay source remains under ratcore/src" >&2
    status="$CONSTRUCTION_FAILED"
  fi
  if [[ -d "$ROOT/crates/rats-sim/src/evidence" ]]; then
    echo "rats-sim boundary violation: replay source must live in crates/rats-sim/src/interaction_replay" >&2
    status="$CONSTRUCTION_FAILED"
  fi
  if grep -Eq '^pub mod (deterministic_simulation|interaction_replay)' "$ROOT/ratcore/src/lib.rs"; then
    echo "rats-sim boundary violation: ratcore still re-exports moved simulation or replay modules" >&2
    status="$CONSTRUCTION_FAILED"
  fi
  if ! grep -Eq '^rats-sim[[:space:]]+public-library[[:space:]]+preview[[:space:]]+not-approved([[:space:]]|$)' \
    "$ROOT/docs/package-inventory.tsv"; then
    echo "rats-sim boundary violation: docs/package-inventory.tsv must classify rats-sim public-library preview not-approved" >&2
    status="$CONSTRUCTION_FAILED"
  fi
  if [[ "$status" -eq 0 ]]; then
    echo "rats-sim migration boundary passed: ratcore no longer owns simulation or replay"
  fi
  return "$status"
}

check_ambient_sources() {
  local status=0
  local pattern='Instant::now|SystemTime|std::env|std::fs|std::process|rand::|getrandom|thread_rng|std::thread|sleep\(|spawn\(|crossterm::|ratatui::|iced::|dioxus::|web_sys::|wasm_bindgen::'
  local renderer_imports='^[[:space:]]*use[[:space:]]+(ratatui|iced|dioxus|crossterm|web_sys|wasm_bindgen)::'
  if command -v rg >/dev/null 2>&1; then
    if rg -n "$pattern" "$ROOT/crates/rats-sim/src" --glob '*.rs' --glob '!**/tests.rs'; then
      echo "rats-sim boundary violation: ambient, filesystem, thread, or renderer source entered rats-sim" >&2
      status="$CONSTRUCTION_FAILED"
    fi
    if rg -n "$renderer_imports" "$ROOT/crates/rats-sim/src" --glob '*.rs' --glob '!**/tests.rs'; then
      echo "rats-sim boundary violation: renderer import entered rats-sim" >&2
      status="$CONSTRUCTION_FAILED"
    fi
  else
    if grep -REn "$pattern" "$ROOT/crates/rats-sim/src" --include='*.rs' --exclude='tests.rs'; then
      echo "rats-sim boundary violation: ambient, filesystem, thread, or renderer source entered rats-sim" >&2
      status="$CONSTRUCTION_FAILED"
    fi
    if grep -REn "$renderer_imports" "$ROOT/crates/rats-sim/src" --include='*.rs' --exclude='tests.rs'; then
      echo "rats-sim boundary violation: renderer import entered rats-sim" >&2
      status="$CONSTRUCTION_FAILED"
    fi
  fi
  if [[ "$status" -eq 0 ]]; then
    echo "rats-sim ambient-source boundary passed"
  fi
  return "$status"
}

run_self_test() {
  local temp_root
  temp_root="$(mktemp -d)"
  trap 'rm -rf "$temp_root"' RETURN
  local positive="$temp_root/positive"
  mkdir -p "$positive/crates/rats-sim"
  cat > "$positive/crates/rats-sim/Cargo.toml" <<'MANIFEST'
[package]
name = "rats-sim"

[dependencies]
blake3.workspace = true
ratcore.workspace = true
MANIFEST
  if ! "$0" --manifest-only --root "$positive" >/dev/null; then
    echo "rats-sim boundary self-test failed: allowed dependency probe was rejected" >&2
    return "$CONSTRUCTION_FAILED"
  fi

  local renderer
  for renderer in ratatui iced; do
    local probe="$temp_root/$renderer"
    mkdir -p "$probe/crates/rats-sim"
    cat > "$probe/crates/rats-sim/Cargo.toml" <<MANIFEST
[package]
name = "rats-sim"

[dependencies]
blake3.workspace = true
ratcore.workspace = true
$renderer.workspace = true
MANIFEST
    local log_file="$probe/probe.log"
    if "$0" --manifest-only --root "$probe" >"$log_file" 2>&1; then
      echo "rats-sim boundary self-test failed: $renderer probe passed" >&2
      return "$CONSTRUCTION_FAILED"
    fi
    if ! grep -Fq "rats-sim must not depend on $renderer" "$log_file"; then
      echo "rats-sim boundary self-test failed: $renderer probe diagnostic missing" >&2
      cat "$log_file" >&2
      return "$CONSTRUCTION_FAILED"
    fi
  done
  echo "rats-sim boundary self-test passed: ratatui and iced probes rejected"
}

if [[ "$MODE" == "manifest" ]]; then
  check_manifest
  exit $?
fi

status=0
check_manifest || status="$CONSTRUCTION_FAILED"
check_moved_modules || status="$CONSTRUCTION_FAILED"
check_ambient_sources || status="$CONSTRUCTION_FAILED"
run_self_test || status="$CONSTRUCTION_FAILED"
if [[ "$status" -eq 0 ]]; then
  echo "rats-sim boundary check passed"
fi
exit "$status"
