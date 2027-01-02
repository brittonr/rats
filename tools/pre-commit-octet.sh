#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET_ROOT="$ROOT/target/pre-commit/octet"
ARTIFACT_DIR="$TARGET_ROOT/artifacts"
BASELINE_IDS="$ROOT/tools/octet-baseline-stable-ids.txt"
CURRENT_IDS="$TARGET_ROOT/current-stable-ids.txt"
NEW_IDS="$TARGET_ROOT/new-stable-ids.txt"
STALE_IDS="$TARGET_ROOT/stale-stable-ids.txt"
EX_BASELINE_DRIFT=1

mkdir -p "$TARGET_ROOT" "$ARTIFACT_DIR"
rm -f "$ARTIFACT_DIR/results.jsonl" "$CURRENT_IDS" "$NEW_IDS" "$STALE_IDS"
cd "$ROOT"

OCTET_DENY_RUSTFLAGS="$(sed -n 's/^DYLINT_RUSTFLAGS = { value = "\(.*\)".*/\1/p' .cargo/config.toml)"

run_octet() {
  if [[ "${RATS_USE_NIX:-0}" != "1" ]] && command -v nu >/dev/null 2>&1 && [[ -f "$ROOT/tools/mantle_shell.nu" ]]; then
    nu "$ROOT/tools/mantle_shell.nu" --repo-root "$ROOT" --profile ratcore --exec env \
      CARGO_TARGET_DIR="$TARGET_ROOT" \
      DYLINT_RUSTFLAGS="$OCTET_DENY_RUSTFLAGS" \
      RUSTC_WRAPPER= \
      RUSTC_WORKSPACE_WRAPPER= \
      cargo-octet check --output-format json --artifact-dir "$ARTIFACT_DIR"
  elif command -v nix >/dev/null 2>&1; then
    nix develop ./ratcore -c env \
      CARGO_TARGET_DIR="$TARGET_ROOT" \
      DYLINT_RUSTFLAGS="$OCTET_DENY_RUSTFLAGS" \
      RUSTC_WRAPPER= \
      RUSTC_WORKSPACE_WRAPPER= \
      cargo-octet check --output-format json --artifact-dir "$ARTIFACT_DIR"
  else
    env \
      CARGO_TARGET_DIR="$TARGET_ROOT" \
      DYLINT_RUSTFLAGS="$OCTET_DENY_RUSTFLAGS" \
      RUSTC_WRAPPER= \
      RUSTC_WORKSPACE_WRAPPER= \
      cargo-octet check --output-format json --artifact-dir "$ARTIFACT_DIR"
  fi
}

set +e
run_octet
octet_status="$?"
set -e

if [[ ! -f "$ARTIFACT_DIR/results.jsonl" ]]; then
  echo "Octet did not produce $ARTIFACT_DIR/results.jsonl" >&2
  exit "$octet_status"
fi

if [[ ! -f "$BASELINE_IDS" ]]; then
  echo "Octet baseline is missing: $BASELINE_IDS" >&2
  exit "$octet_status"
fi

# `grep -o` exits 1 when nothing matches, which is the clean state (no findings): that must not
# abort the pipeline under `pipefail`. Only a real grep error (status 2 or more) should.
{ grep -o '"stable_id":"[^"]*"' "$ARTIFACT_DIR/results.jsonl" || [[ $? -eq 1 ]]; } \
  | sed 's/"stable_id":"//;s/"$//' \
  | sort -u > "$CURRENT_IDS"

comm -13 "$BASELINE_IDS" "$CURRENT_IDS" > "$NEW_IDS"
comm -23 "$BASELINE_IDS" "$CURRENT_IDS" > "$STALE_IDS"

if [[ -s "$NEW_IDS" ]]; then
  echo "Octet found stable IDs not present in tools/octet-baseline-stable-ids.txt:" >&2
  cat "$NEW_IDS" >&2
  exit "$EX_BASELINE_DRIFT"
fi

if [[ -s "$STALE_IDS" ]]; then
  echo "Octet baseline contains stable IDs that are not reported in this run:" >&2
  cat "$STALE_IDS" >&2
  echo "Stale IDs are advisory because Octet coverage can vary with Cargo target-cache warmth; new IDs still fail the gate." >&2
fi

current_count="$(wc -l < "$CURRENT_IDS" | tr -d ' ')"
echo "Octet baseline accepted $current_count current stable IDs."
