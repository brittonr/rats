#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEFAULT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
EX_DATAERR=65
CHECK_FAILED=1
SELF_TEST_FAILED=1

REQUIRED_DOC_PATH="docs/workspace-hygiene.md"
DOC_REQUIRED_TEXT=(
  "wh-001"
  "wh-002"
  "wh-003"
  "wh-004"
  "accepted compatibility"
  "actionable cleanup"
  "follow-up Cairn work"
)

report_violation() {
  local file="$1"
  local message="$2"
  printf 'workspace hygiene violation: %s: %s\n' "$file" "$message" >&2
}

active_files() {
  local root="$1"
  local name_pattern="$2"
  find "$root" \
    \( \
      -path "$root/.git" \
      -o -path "$root/.local-history" \
      -o -path "$root/.pi" \
      -o -path "$root/target" \
      -o -path "$root/.cairn/archive" \
      -o -path "$root/subwayrat/openspec/changes/archive" \
    \) -prune \
    -o -type f -name "$name_pattern" -print0
}

check_required_doc() {
  local root="$1"
  local doc="$root/$REQUIRED_DOC_PATH"
  local status=0

  if [[ ! -f "$doc" ]]; then
    report_violation "$REQUIRED_DOC_PATH" "missing workspace hygiene inventory"
    return "$CHECK_FAILED"
  fi

  local required
  for required in "${DOC_REQUIRED_TEXT[@]}"; do
    if ! grep -Fq "$required" "$doc"; then
      report_violation "$REQUIRED_DOC_PATH" "missing required inventory marker: $required"
      status="$CHECK_FAILED"
    fi
  done

  return "$status"
}

check_manifests() {
  local root="$1"
  local status=0
  local manifest

  while IFS= read -r -d '' manifest; do
    local display="${manifest#"$root/"}"
    if grep -Eq 'ratcore[[:space:]]*=.*(git@|ssh://)' "$manifest"; then
      report_violation "$display" "direct SSH ratcore dependency; use workspace/path ratcore dependency"
      status="$CHECK_FAILED"
    fi
    if grep -Eq '^[[:space:]]*name[[:space:]]*=[[:space:]]*"showcase"' "$manifest"; then
      report_violation "$display" "duplicate old showcase package name; use rat-showcase or met-showcase"
      status="$CHECK_FAILED"
    fi
  done < <(active_files "$root" 'Cargo.toml')

  return "$status"
}

check_markdown_commands() {
  local root="$1"
  local status=0
  local file

  while IFS= read -r -d '' file; do
    local display="${file#"$root/"}"
    if [[ "$display" == "$REQUIRED_DOC_PATH" ]]; then
      continue
    fi
    if grep -Eq 'cargo[[:space:]]+(check|test|run)[[:space:]][^`]*-p[[:space:]]+showcase([^[:alnum:]_-]|$)' "$file"; then
      report_violation "$display" "outdated showcase package command; use rat-showcase or met-showcase"
      status="$CHECK_FAILED"
    fi
    if grep -Eq 'cargo[[:space:]]+run[[:space:]]+--[[:space:]]+showcase([^[:alnum:]_-]|$)' "$file"; then
      report_violation "$display" "outdated cargo run -- showcase command; use cargo run -p rat-showcase"
      status="$CHECK_FAILED"
    fi
  done < <(active_files "$root" '*.md')

  return "$status"
}

run_check() {
  local root="$1"
  local status=0

  if [[ ! -d "$root" ]]; then
    printf 'workspace hygiene violation: %s: root directory does not exist\n' "$root" >&2
    return "$EX_DATAERR"
  fi

  check_required_doc "$root" || status="$CHECK_FAILED"
  check_manifests "$root" || status="$CHECK_FAILED"
  check_markdown_commands "$root" || status="$CHECK_FAILED"

  if [[ "$status" -eq 0 ]]; then
    printf 'workspace hygiene check passed: root=%s\n' "$root"
  fi

  return "$status"
}

write_minimal_doc() {
  local root="$1"
  mkdir -p "$root/docs"
  cat > "$root/$REQUIRED_DOC_PATH" <<'DOC'
# Workspace hygiene inventory

| ID | Status | Evidence | Decision | Next action |
| --- | --- | --- | --- | --- |
| wh-001 | accepted compatibility | AGENTS.md | Keep legacy files documented. | Review before deleting. |
| wh-002 | actionable cleanup | README.md | Replace stale commands. | Use supported labels. |
| wh-003 | follow-up Cairn work | docs/workspace-validation.md | Track wrapper gaps. | Create a change. |
| wh-004 | accepted compatibility | Cargo.toml | Keep ratcore path dependency. | Guard regressions. |
DOC
}

write_positive_fixture() {
  local root="$1"
  write_minimal_doc "$root"
  cat > "$root/Cargo.toml" <<'CARGO'
[workspace]
members = ["ratcore", "subwayrat/crates/rat-showcase", "meteorite/crates/met-showcase"]

[workspace.dependencies]
ratcore = { path = "ratcore" }
CARGO
  cat > "$root/README.md" <<'README'
# Fixture

Use `cargo check -p rat-showcase` or `cargo test -p met-showcase`.
README
}

expect_failure() {
  local name="$1"
  local expected="$2"
  local root="$3"
  local log_file="$root/self-test.log"
  set +e
  "$0" "$root" >"$log_file" 2>&1
  local status="$?"
  set -e
  if [[ "$status" -eq 0 ]]; then
    printf 'self-test failed: %s unexpectedly passed\n' "$name" >&2
    return "$SELF_TEST_FAILED"
  fi
  if ! grep -Fq "$expected" "$log_file"; then
    printf 'self-test failed: %s missing diagnostic %q\n' "$name" "$expected" >&2
    cat "$log_file" >&2
    return "$SELF_TEST_FAILED"
  fi
}

run_self_test() {
  local temp_root
  temp_root="$(mktemp -d)"
  trap 'rm -rf "$temp_root"' RETURN

  local positive_root="$temp_root/positive"
  mkdir -p "$positive_root"
  write_positive_fixture "$positive_root"
  "$0" "$positive_root" >/dev/null

  local ssh_root="$temp_root/ssh-ratcore"
  mkdir -p "$ssh_root"
  write_positive_fixture "$ssh_root"
  cat > "$ssh_root/Cargo.toml" <<'CARGO'
[workspace]
members = []

[workspace.dependencies]
ratcore = { git = "ssh://git@github.com/brittonr/ratcore.git" }
CARGO
  expect_failure "ssh ratcore dependency" "direct SSH ratcore dependency" "$ssh_root"

  local showcase_root="$temp_root/showcase-name"
  mkdir -p "$showcase_root/crates/showcase"
  write_positive_fixture "$showcase_root"
  cat > "$showcase_root/crates/showcase/Cargo.toml" <<'CARGO'
[package]
name = "showcase"
version = "0.1.0"
edition = "2024"
CARGO
  expect_failure "old showcase package name" "duplicate old showcase package name" "$showcase_root"

  local command_root="$temp_root/stale-command"
  mkdir -p "$command_root"
  write_positive_fixture "$command_root"
  cat > "$command_root/README.md" <<'README'
# Fixture

Use `cargo check -p showcase`.
README
  expect_failure "outdated showcase command" "outdated showcase package command" "$command_root"

  printf 'workspace hygiene self-test passed\n'
}

case "${1:-}" in
  --self-test)
    run_self_test
    ;;
  -h|--help)
    printf 'Usage: tools/check-workspace-hygiene.sh [ROOT]\n       tools/check-workspace-hygiene.sh --self-test\n'
    ;;
  *)
    ROOT="${1:-$DEFAULT_ROOT}"
    run_check "$(cd "$ROOT" && pwd)"
    ;;
esac
