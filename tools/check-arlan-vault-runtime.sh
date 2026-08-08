#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
MODE="${1:-policy}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/arlan-vault-conformance}"
TMP="$TARGET/check"
HARNESS_MANIFEST="$ROOT/tools/browser-accessibility-harness/Cargo.toml"
HASH_BIN="$TARGET/harness/debug/browser-effects-harness"
TERMINAL_RECEIPT="$ROOT/docs/generated/arlan-vault/terminal-runtime-receipt.txt"
BROWSER_RECEIPT="$ROOT/docs/generated/arlan-vault/browser-runtime-receipt.json"
ARTIFACTS="$ROOT/docs/generated/arlan-vault/artifact-manifest.tsv"
mkdir -p "$TMP"

fail() { printf 'arlan-vault conformance error: %s\n' "$*" >&2; exit 65; }
[[ "$MODE" == policy || "$MODE" == runtime ]] || fail 'expected policy or runtime mode'
for command_name in cargo jq rg awk cmp sha256sum; do
  command -v "$command_name" >/dev/null 2>&1 || fail "missing prerequisite $command_name"
done
for path in "$TERMINAL_RECEIPT" "$BROWSER_RECEIPT" "$ARTIFACTS"; do
  [[ -f "$path" ]] || fail "missing checked artifact $path"
done

bash "$ROOT/tools/check-arlan-vault-port-catalog.sh" >/dev/null
bash "$ROOT/tools/check-arlan-vault-batches.sh" >/dev/null
bash "$ROOT/tools/check-arlan-vault-showcase.sh" >/dev/null
cargo fmt --check -p ratcore -p rat-showcase
cargo test -p ratcore vault
cargo test -p rat-showcase arlan_vault
cargo test -p met-showcase arlan_vault
CARGO_TARGET_DIR="$TARGET/harness" cargo build --quiet --manifest-path "$HARNESS_MANIFEST" --bin browser-effects-harness

rg -q '^schema=rats\.arlan-vault-terminal-runtime\.v1$' "$TERMINAL_RECEIPT" || fail 'terminal receipt schema missing'
rg -q '^target=subwayrat\.linux-pty$' "$TERMINAL_RECEIPT" || fail 'terminal receipt target mismatch'
rg -q '^fixture_count=39$' "$TERMINAL_RECEIPT" || fail 'terminal fixture count mismatch'
rg -q '^cleanup=pass$' "$TERMINAL_RECEIPT" || fail 'terminal cleanup missing'
rg -q '^visual_grade=approximate-or-static$' "$TERMINAL_RECEIPT" || fail 'terminal visual grade overclaimed'
rg -q '^body_hash=[0-9a-f]{64}$' "$TERMINAL_RECEIPT" || fail 'terminal body hash missing'
jq -e '
  .body.schema == "rats.browser-effects-harness-result.v1"
  and .body.scenario == "vault"
  and .body.browser_product == "Chrome/149.0.7827.53"
  and .body.protocol_version == "1.3"
  and .body.facts.fixture_count == 39
  and .body.facts.fixture_identity_join == "pass"
  and .body.facts.reduced_motion == "quiescent"
  and .body.facts.capability_denial == "visible"
  and .body.facts.unsupported_rows == 39
  and .body.facts.cleanup == "pass"
  and .body.facts.remount == "pass"
  and .body.facts.runtime_grade == "mounted-dom-css-representative"
  and .body.facts.canvas_2d == "painted"
  and .body.facts.webgl_setup == "compiled-linked-cleared"
  and .body.facts.context_loss_event == "quiescent-fallback-fresh-remount"
  and .body.facts.gpu_visual_grade == "runtime-no-visual-parity"
  and (.artifact_hash | test("^[0-9a-f]{64}$"))
' "$BROWSER_RECEIPT" >/dev/null || fail 'browser receipt is incomplete or overclaims visual parity'

[[ "$(tail -n +2 "$ARTIFACTS" | wc -l)" -eq 10 ]] || fail 'artifact manifest must contain ten rows'
[[ "$(tail -n +2 "$ARTIFACTS" | cut -f1 | sort | uniq -d | wc -l)" -eq 0 ]] || fail 'artifact manifest contains duplicate paths'
while IFS=$'\t' read -r path expected grade target; do
  [[ -f "$ROOT/$path" && -n "$grade" && -n "$target" ]] || fail "malformed artifact row $path"
  actual="$($HASH_BIN --hash "$ROOT/$path")"
  [[ "$actual" == "$expected" ]] || fail "stale BLAKE3 artifact $path"
done < <(tail -n +2 "$ARTIFACTS")

if rg -n '/home/|/tmp/|credential|raw (DOM|terminal)|terminal bytes|browser object|timestamp|driver text' \
  "$TERMINAL_RECEIPT" "$BROWSER_RECEIPT"; then
  fail 'private, volatile, or raw runtime material entered a Vault receipt'
fi
if rg -n 'std::env|SystemTime|thread_rng|rand::|reqwest|dioxus|ratatui|web_sys|wasm_bindgen|std::fs|std::process' \
  "$ROOT/ratcore/src/vault"; then
  fail 'host, renderer, resource, or process authority entered Ratcore Vault semantics'
fi
if rg -n -i 'fetch\(|XMLHttpRequest|localStorage|sessionStorage|File::open|std::fs|reqwest|ureq|rodio|cpal' \
  "$ROOT/ratcore/src/vault" "$ROOT/meteorite/crates/met-showcase/src/arlan_vault.rs"; then
  fail 'hidden acquisition, persistence, or media execution entered a reusable Vault path'
fi
rg -q 'missing-resource' "$ROOT/ratcore/src/catalog/showcase/data.rs" || fail 'missing-resource state absent'
rg -q 'capability-denied' "$ROOT/ratcore/src/catalog/showcase/data.rs" || fail 'capability-denied state absent'
rg -q 'malformed-oversized' "$ROOT/ratcore/src/catalog/showcase/data.rs" || fail 'malformed state absent'
rg -q 'unsupported-renderer' "$ROOT/ratcore/src/catalog/showcase/data.rs" || fail 'unsupported renderer state absent'

if [[ "$MODE" == runtime ]]; then
  for command_name in dx chromium script; do
    command -v "$command_name" >/dev/null 2>&1 || fail "runtime mode requires $command_name"
  done
  CARGO_TARGET_DIR="$TARGET/terminal" cargo build -p rat-showcase
  terminal_bin="$TARGET/terminal/debug/rat-showcase"
  for run in one two; do
    receipt="$TMP/terminal-$run.txt"
    rm -f "$receipt"
    script -qefc "$terminal_bin --vault-receipt $receipt" /dev/null >/dev/null
  done
  cmp "$TMP/terminal-one.txt" "$TMP/terminal-two.txt"
  cmp "$TERMINAL_RECEIPT" "$TMP/terminal-one.txt"
  regular="$TMP/terminal-regular-file.txt"
  rm -f "$regular"
  if "$terminal_bin" --vault-receipt "$regular" >/dev/null 2>&1; then
    fail 'regular-file terminal run unexpectedly passed'
  fi
  [[ ! -e "$regular" ]] || fail 'failed terminal run published stale evidence'

  (
    cd "$ROOT/meteorite/crates/met-showcase"
    CARGO_TARGET_DIR="$TARGET/browser" dx build --platform web
  )
  dist="$TARGET/browser/dx/met-showcase/debug/web/public"
  CARGO_TARGET_DIR="$TARGET/harness" cargo build --quiet --manifest-path "$HARNESS_MANIFEST" --bin browser-effects-harness
  for run in one two; do
    "$HASH_BIN" "$dist" chromium vault "$TMP/browser-$run.json"
  done
  cmp "$TMP/browser-one.json" "$TMP/browser-two.json"
  jq -S . "$TMP/browser-one.json" >"$TMP/browser-fresh.json"
  jq -S .body "$BROWSER_RECEIPT" >"$TMP/browser-checked.json"
  cmp "$TMP/browser-fresh.json" "$TMP/browser-checked.json"
  [[ "$($HASH_BIN --hash "$TMP/browser-one.json")" == "$(jq -r .artifact_hash "$BROWSER_RECEIPT")" ]] \
    || fail 'browser receipt artifact hash is stale'
  if "$HASH_BIN" "$TMP/missing-dist" chromium vault "$TMP/missing-result.json" >/dev/null 2>&1; then
    fail 'missing browser bundle unexpectedly passed'
  fi
  if "$HASH_BIN" "$dist" missing-vault-browser vault "$TMP/missing-browser.json" >/dev/null 2>&1; then
    fail 'missing browser unexpectedly passed'
  fi
  [[ ! -e "$TMP/missing-result.json" && ! -e "$TMP/missing-browser.json" ]] \
    || fail 'failed browser infrastructure published stale evidence'
fi

printf 'arlan-vault %s conformance: pass (39 ports; exact grades and stronger non-claims preserved)\n' "$MODE"
