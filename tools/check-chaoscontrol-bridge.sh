#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
SOURCE="${CHAOSCONTROL_SOURCE:-}"
EXPECTED_REVISION="c6d8ec98c222f1a60b86a94f3a734e0d78676ff1"
MODE="${1:---check}"

if [[ "$MODE" != "--check" && "$MODE" != "--write" ]]; then
  echo "unsupported mode=$MODE; expected --check or --write" >&2
  exit 2
fi
if [[ -z "$SOURCE" ]]; then
  echo "CHAOSCONTROL_SOURCE must explicitly name the reviewed ChaosControl checkout" >&2
  exit 2
fi
SOURCE="$(cd "$SOURCE" >/dev/null && pwd -P)"
if [[ "$(git -C "$SOURCE" rev-parse HEAD)" != "$EXPECTED_REVISION" ]]; then
  echo "ChaosControl source revision mismatch: expected $EXPECTED_REVISION" >&2
  exit 1
fi
if [[ -n "$(git -C "$SOURCE" status --short)" ]]; then
  echo "ChaosControl source checkout must be clean for compatibility evidence" >&2
  exit 1
fi
SDK="$SOURCE/crates/chaoscontrol-sdk"
if ! grep -Fq 'name = "chaoscontrol-sdk"' "$SDK/Cargo.toml" \
  || ! grep -Fq 'license = "Apache-2.0"' "$SOURCE/Cargo.toml"; then
  echo "reviewed chaoscontrol-sdk package/license metadata is absent" >&2
  exit 1
fi

HARNESS_ROOT="$ROOT/target/chaoscontrol-bridge-harness"
MANIFEST="$HARNESS_ROOT/Cargo.toml"
TARGET="$ROOT/target/chaoscontrol-bridge"
LOCAL_JSONL="$HARNESS_ROOT/local-output.jsonl"
ACTUAL_RECEIPT="$HARNESS_ROOT/local-receipt.txt"
CHECKED_RECEIPT="$ROOT/docs/generated/simulation/chaoscontrol-local-receipt.txt"
mkdir -p "$HARNESS_ROOT"
cat > "$MANIFEST" <<EOF
[workspace]

[package]
name = "rats-chaoscontrol-bridge-harness"
version = "0.1.0"
edition = "2024"
publish = false
license = "MIT"

[features]
default = ["sdk-full"]
sdk-full = ["chaoscontrol-sdk/full"]

[dependencies]
chaoscontrol-sdk = { path = "$SDK", default-features = false }
ratcore = { path = "$ROOT/ratcore" }
rats-sim = { path = "$ROOT/crates/rats-sim" }

[lib]
path = "$ROOT/tools/chaoscontrol-bridge-harness/src/lib.rs"

[[bin]]
name = "rats-chaoscontrol-local-dry-run"
path = "$ROOT/tools/chaoscontrol-bridge-harness/src/main.rs"
required-features = ["sdk-full"]
EOF

cargo_env=(env CARGO_TARGET_DIR="$TARGET" RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER=)
"${cargo_env[@]}" cargo generate-lockfile --manifest-path "$MANIFEST"
"${cargo_env[@]}" cargo test --locked --manifest-path "$MANIFEST"
"${cargo_env[@]}" cargo test --locked --manifest-path "$MANIFEST" --no-default-features --lib
"${cargo_env[@]}" cargo clippy --locked --manifest-path "$MANIFEST" --all-targets -- -D warnings
"${cargo_env[@]}" cargo clippy --locked --manifest-path "$MANIFEST" --no-default-features --lib -- -D warnings
"${cargo_env[@]}" cargo metadata --locked --manifest-path "$MANIFEST" --format-version 1 \
  > "$HARNESS_ROOT/metadata.json"
if jq -e '.packages[].name | select(. == "chaoscontrol-evidence" or . == "chaoscontrol-vmm" or . == "chaoscontrol-explorer")' \
  "$HARNESS_ROOT/metadata.json" >/dev/null; then
  echo "forbidden ChaosControl AGPL/VM package entered the private bridge graph" >&2
  exit 1
fi

rm -f "$LOCAL_JSONL" "$ACTUAL_RECEIPT"
CHAOSCONTROL_SDK_LOCAL_OUTPUT="$LOCAL_JSONL" \
  "${cargo_env[@]}" cargo run --quiet --locked --manifest-path "$MANIFEST" \
    --bin rats-chaoscontrol-local-dry-run > "$ACTUAL_RECEIPT"
if [[ "$MODE" == "--write" ]]; then
  mkdir -p "$(dirname "$CHECKED_RECEIPT")"
  cp "$ACTUAL_RECEIPT" "$CHECKED_RECEIPT"
elif ! cmp -s "$ACTUAL_RECEIPT" "$CHECKED_RECEIPT"; then
  echo "stale ChaosControl local instrumentation receipt: $CHECKED_RECEIPT" >&2
  diff -u "$CHECKED_RECEIPT" "$ACTUAL_RECEIPT" || true
  exit 1
fi

if rg -n 'chaoscontrol|WorkloadHarness|ChaosControlRng' "$ROOT/ratcore" "$ROOT/crates/rats-sim" \
  --glob 'Cargo.toml' --glob '*.rs' | grep -v '/simulation/' >/dev/null; then
  echo "ChaosControl type or dependency leaked outside provider-neutral simulation source" >&2
  exit 1
fi

echo "ChaosControl bridge compatibility passed: revision=$EXPECTED_REVISION modes=full,no-op,local-output"
