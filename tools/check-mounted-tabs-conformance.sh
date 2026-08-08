#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
MODE="${1:-policy}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/mounted-tabs-conformance}"
TMP="$TARGET/check"
PTY_MANIFEST="$ROOT/tools/mounted-tabs-pty-harness/Cargo.toml"
PTY_BIN="$TARGET/pty/debug/mounted-tabs-pty-harness"
PTY_CHECKED="$ROOT/docs/generated/headless/mounted-tabs-subwayrat-pty-receipt.txt"
BROWSER_CHECKED="$ROOT/docs/generated/accessibility/browser-runtime-receipt.json"
SCENARIOS="$ROOT/docs/generated/headless/mounted-tabs-scenarios.tsv"
mkdir -p "$TMP"

fail() { printf 'mounted tabs conformance error: %s\n' "$*" >&2; exit 65; }
[[ "$MODE" == policy || "$MODE" == runtime ]] || fail 'expected policy or runtime mode'
for command_name in cargo jq rg awk cmp script; do
  command -v "$command_name" >/dev/null 2>&1 || fail "missing prerequisite $command_name"
done
for path in "$PTY_CHECKED" "$BROWSER_CHECKED" "$SCENARIOS" "$ROOT/docs/mounted-tabs-conformance.md"; do
  [[ -f "$path" ]] || fail "missing checked artifact $path"
done

cargo fmt --check -p ratcore -p rat-widgets
cargo test -p ratcore mounted
cargo test -p met-widgets mounted_tabs
cargo test -p rat-widgets tab_bar
CARGO_TARGET_DIR="$TARGET/pty" cargo run --quiet --manifest-path "$PTY_MANIFEST" -- --self-test

[[ "$(tail -n +2 "$SCENARIOS" | wc -l)" -eq 8 ]] || fail 'scenario manifest must contain eight rows'
[[ "$(tail -n +2 "$SCENARIOS" | cut -f2 | sort | uniq -d | wc -l)" -eq 0 ]] || fail 'duplicate scenario identity'
awk -F '\t' '
  NR == 1 { if ($0 != "schema_version\tscenario_id\torientation\tactivation\tobjectives\trequired_targets") exit 10; next }
  NF != 6 || $1 != 1 || $2 !~ /^tabs\.[a-z0-9.-]+\.v1$/ || $5 !~ /^mount,/ || $5 !~ /,cleanup$/ { exit 11 }
' "$SCENARIOS" || fail 'malformed scenario row'

jq -e '
  .body.mounted_tabs.schema == "rats.mounted-tabs.browser.v1"
  and .body.mounted_tabs.scenario == "tabs.horizontal-manual.v1"
  and .body.mounted_tabs.target == "meteorite.chromium-linux"
  and .body.mounted_tabs.adapter == "meteorite-tabs-adapter.v1"
  and .body.mounted_tabs.delivery == "browser-automation"
  and .body.mounted_tabs.focus_observation == "dom-active-element"
  and .body.mounted_tabs.disabled_hidden_skip == "pass"
  and .body.mounted_tabs.manual_selection_preserved == "pass"
  and .body.mounted_tabs.rejected_input_preserved == "pass"
  and .body.mounted_tabs.remount == "pass"
  and .body.mounted_tabs.cleanup == "pass"
  and (.body.mounted_tabs.semantic_hash | test("^[0-9a-f]{64}$"))
  and (.artifact_hash | test("^[0-9a-f]{64}$"))
' "$BROWSER_CHECKED" >/dev/null || fail 'browser mounted receipt is incomplete'
rg -q '^schema=rats\.mounted-tabs\.v1$' "$PTY_CHECKED" || fail 'PTY receipt schema missing'
rg -q '^target=subwayrat\.linux-pty$' "$PTY_CHECKED" || fail 'PTY target mismatch'
rg -q '^delivery=crossterm-pty$' "$PTY_CHECKED" || fail 'PTY delivery mismatch'
rg -q '^focus_observation=ratatui-focused-frame$' "$PTY_CHECKED" || fail 'PTY focus observation mismatch'
rg -q '^cleanup=pass$' "$PTY_CHECKED" || fail 'PTY cleanup missing'
rg -q '^body_hash=[0-9a-f]{64}$' "$PTY_CHECKED" || fail 'PTY canonical body hash missing'

if rg -n '/home/|/tmp/|<html|backendDOMNodeId|terminal_(input|output)|screenshot|credential|timestamp|process_output|raw_(dom|terminal)' \
  "$PTY_CHECKED" "$BROWSER_CHECKED"; then
  fail 'private, volatile, or raw runtime material entered a mounted receipt'
fi
if rg -n 'dioxus::|ratatui::|crossterm::|web_sys::|std::process|std::fs|std::env|SystemTime|Instant::now|sleep\(' \
  "$ROOT/ratcore/src/headless/mounted.rs"; then
  fail 'renderer, process, filesystem, environment, or ambient time entered Ratcore mounted facts'
fi
if rg -n -i '(^|[" =])(freya|freya-testing|torin|ragnarok)([" /]|$)' \
  "$ROOT/Cargo.toml" "$ROOT/ratcore/Cargo.toml" \
  "$ROOT/meteorite/crates/met-widgets/Cargo.toml" "$ROOT/subwayrat/crates/rat-widgets/Cargo.toml"; then
  fail 'reviewed Freya stack entered a maintained dependency graph'
fi
cargo metadata --no-deps --format-version 1 >"$TMP/metadata.json"
if jq -e '.packages[].name | test("^(freya|freya-testing|torin|ragnarok)$")' "$TMP/metadata.json" >/dev/null; then
  fail 'reviewed Freya stack entered Cargo metadata'
fi

if [[ "$MODE" == runtime ]]; then
  for command_name in dx chromium rustc rustfmt; do
    command -v "$command_name" >/dev/null 2>&1 || fail "runtime mode requires $command_name"
  done
  bash "$ROOT/tools/check-browser-accessibility-runtime.sh"
  CARGO_TARGET_DIR="$TARGET/pty" cargo build --manifest-path "$PTY_MANIFEST"
  for run in one two; do
    receipt="$TMP/pty-$run.txt"
    rm -f "$receipt"
    {
      sleep 0.2
      printf '\033[C'
      sleep 0.15
      printf '\r'
      sleep 0.15
      printf 'q'
    } | script -qefc "$PTY_BIN --fixture $receipt" /dev/null >/dev/null
  done
  cmp "$TMP/pty-one.txt" "$TMP/pty-two.txt"
  cmp "$PTY_CHECKED" "$TMP/pty-one.txt"
  regular="$TMP/regular-file-receipt.txt"
  rm -f "$regular"
  if "$PTY_BIN" --fixture "$regular" >/dev/null 2>&1; then
    fail 'regular-file execution unexpectedly passed as PTY evidence'
  fi
  [[ ! -e "$regular" ]] || fail 'failed non-PTY execution published a stale receipt'
fi

printf 'mounted tabs %s conformance: pass (closed scenarios; exact roles remain non-promoting)\n' "$MODE"
