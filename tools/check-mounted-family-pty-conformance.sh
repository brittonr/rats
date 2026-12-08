#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
MODE="${1:-policy}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/mounted-family-pty}"
TMP="$TARGET/check"
PTY_MANIFEST="$ROOT/tools/mounted-family-pty-harness/Cargo.toml"
PTY_BIN="$TARGET/pty/debug/mounted-family-pty-harness"
CHECKED="$ROOT/docs/generated/headless"
mkdir -p "$TMP"

fail() { printf 'mounted family PTY conformance error: %s\n' "$*" >&2; exit 65; }
[[ "$MODE" == policy || "$MODE" == runtime ]] || fail 'expected policy or runtime mode'
for command_name in cargo rg awk cmp script; do
  command -v "$command_name" >/dev/null 2>&1 || fail "missing prerequisite $command_name"
done
checked_receipt() {
  case "$1" in
    notifications) printf '%s' 'mounted-notifications-activity-subwayrat-pty-receipt.txt' ;;
    docking) printf '%s' 'mounted-docking-split-pane-subwayrat-pty-receipt.txt' ;;
    date-time) printf '%s' 'mounted-date-time-validated-subwayrat-pty-receipt.txt' ;;
    *) printf '%s' "mounted-$1-subwayrat-pty-receipt.txt" ;;
  esac
}
for family in dialog menu listbox command-palette tree notifications docking date-time; do
  [[ -f "$CHECKED/$(checked_receipt "$family")" ]] \
    || fail "missing checked PTY receipt for $family"
done

cargo fmt --check -p ratcore -p rat-widgets
cargo test -p ratcore mounted_family
cargo test -p rat-widgets command_palette
CARGO_TARGET_DIR="$TARGET/pty" cargo run --quiet --manifest-path "$PTY_MANIFEST" -- --self-test
cargo run --quiet -p ratcore --example headless_mounted_family_receipts -- "$ROOT" >"$TMP/cells.tsv"
cmp "$ROOT/docs/generated/headless/mounted-family-cells.tsv" "$TMP/cells.tsv" \
  || fail 'mounted-family cells differ from the closed PTY receipt set'

if [[ "$MODE" == runtime ]]; then
  CARGO_TARGET_DIR="$TARGET/pty" cargo build --manifest-path "$PTY_MANIFEST"

  run_dialog() {
    {
      sleep 0.2
      printf '\033[C'
      sleep 0.1
      printf '\r'
      sleep 0.1
      printf '\r'
      sleep 0.1
      printf 'q'
    } | script -qefc "$PTY_BIN --fixture dialog $1" /dev/null >/dev/null
  }
  run_menu() {
    {
      sleep 0.2
      printf 'd'
      sleep 0.1
      printf '\033[B'
      sleep 0.1
      printf '\033[C'
      sleep 0.1
      printf '\033[B'
      sleep 0.1
      printf '\r'
      sleep 0.1
      printf 'q'
    } | script -qefc "$PTY_BIN --fixture menu $1" /dev/null >/dev/null
  }
  run_listbox() {
    {
      sleep 0.2
      printf '\033[B'
      sleep 0.1
      printf '\033[B'
      sleep 0.1
      printf '\r'
      sleep 0.1
      printf 'h'
      sleep 0.1
      printf '\033[B'
      sleep 0.1
      printf '\r'
      sleep 0.1
      printf 'v'
      sleep 0.1
      printf 'q'
    } | script -qefc "$PTY_BIN --fixture listbox $1" /dev/null >/dev/null
  }
  run_palette() {
    {
      sleep 0.2
      printf 'b'
      sleep 0.08
      printf 'u'
      sleep 0.08
      printf 'i'
      sleep 0.08
      printf 'l'
      sleep 0.08
      printf 'd'
      sleep 0.1
      printf '\r'
      sleep 0.1
      printf '\177\177\177\177\177'
      sleep 0.1
      printf 'o'
      sleep 0.08
      printf 'p'
      sleep 0.08
      printf 'e'
      sleep 0.08
      printf 'n'
      sleep 0.1
      printf '\033[B'
      sleep 0.1
      printf '\r'
      sleep 0.1
      printf 'q'
    } | script -qefc "$PTY_BIN --fixture command-palette $1" /dev/null >/dev/null
  }
  run_tree() {
    {
      sleep 0.2
      printf '\033[C'
      sleep 0.1
      printf '\033[B'
      sleep 0.1
      printf '\033[C'
      sleep 0.1
      printf '\033[B'
      sleep 0.1
      printf '\r'
      sleep 0.1
      printf '\033[C'
      sleep 0.1
      printf 'q'
    } | script -qefc "$PTY_BIN --fixture tree $1" /dev/null >/dev/null
  }
  run_notifications() {
    {
      sleep 0.2
      printf 'd'
      sleep 0.1
      printf 'd'
      sleep 0.1
      printf 'q'
    } | script -qefc "$PTY_BIN --fixture notifications $1" /dev/null >/dev/null
  }
  run_split() {
    {
      sleep 0.2
      printf '\033[C'
      sleep 0.1
      printf '\033[D'
      sleep 0.1
      printf 'm'
      sleep 0.1
      printf 'q'
    } | script -qefc "$PTY_BIN --fixture split-pane $1" /dev/null >/dev/null
  }
  run_date_time() {
    {
      sleep 0.2
      printf '\033[C'
      sleep 0.1
      printf '\r'
      sleep 0.1
      printf 't'
      sleep 0.1
      printf 'p'
      sleep 0.1
      printf 'q'
    } | script -qefc "$PTY_BIN --fixture date-time $1" /dev/null >/dev/null
  }

  for run in one two; do
    run_dialog "$TMP/dialog-$run.txt"
    run_menu "$TMP/menu-$run.txt"
    run_listbox "$TMP/listbox-$run.txt"
    run_palette "$TMP/command-palette-$run.txt"
    run_tree "$TMP/tree-$run.txt"
    run_notifications "$TMP/notifications-$run.txt"
    run_split "$TMP/docking-$run.txt"
    run_date_time "$TMP/date-time-$run.txt"
  done
  for family in dialog menu listbox command-palette tree notifications docking date-time; do
    cmp "$TMP/$family-one.txt" "$TMP/$family-two.txt" \
      || fail "$family PTY receipt is not deterministic"
    cmp "$CHECKED/$(checked_receipt "$family")" "$TMP/$family-one.txt" \
      || fail "$family checked PTY receipt differs from the adapter run"
  done

  regular="$TMP/regular-file-receipt.txt"
  rm -rf "$regular"
  printf 'stale\n' >"$regular"
  if "$PTY_BIN" --fixture dialog "$regular" >/dev/null 2>&1; then
    fail 'regular-file execution unexpectedly passed as PTY evidence'
  fi
  [[ ! -e "$regular" ]] || fail 'failed non-PTY execution left a stale receipt'
fi

printf 'mounted family %s conformance: pass (eight closed Subwayrat PTY receipts)\n' "$MODE"
