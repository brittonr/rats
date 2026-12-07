#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="$ROOT/target/simulation-boundaries"
mkdir -p "$TARGET"

cargo_env=(env CARGO_TARGET_DIR="$TARGET" RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER=)
"${cargo_env[@]}" cargo metadata --locked --no-deps --format-version 1 > "$TARGET/root-metadata.json"
if jq -e '.packages[].name | select(test("chaoscontrol"))' "$TARGET/root-metadata.json" >/dev/null; then
  echo "ChaosControl package entered default root metadata" >&2
  exit 1
fi
if rg -n 'chaoscontrol-(sdk|evidence|vmm|explorer)|\.\./chaoscontrol' \
  "$ROOT/Cargo.toml" "$ROOT/ratcore/Cargo.toml" "$ROOT/crates/rats-sim/Cargo.toml" \
  "$ROOT/subwayrat/crates" "$ROOT/meteorite/crates" --glob 'Cargo.toml'; then
  echo "ChaosControl dependency leaked into a default reusable package" >&2
  exit 1
fi
if rg -n 'chaoscontrol_sdk|WorkloadHarness|ChaosControlRng|LocalDryRunReport' \
  "$ROOT/ratcore/src" "$ROOT/crates/rats-sim/src" "$ROOT/subwayrat/crates" \
  "$ROOT/meteorite/crates" --glob '*.rs'; then
  echo "ChaosControl SDK type leaked into reusable source" >&2
  exit 1
fi
if rg -n 'Instant::now|SystemTime|std::env|std::fs|std::process|rand::|getrandom|thread_rng|sleep\(|spawn\(|crossterm::|ratatui::|dioxus::|web_sys::' \
  "$ROOT/crates/rats-sim/src/simulation" "$ROOT/crates/rats-sim/src/harness" \
  --glob '*.rs' --glob '!**/tests.rs'; then
  echo "ambient, renderer, or external-I/O dependency entered the pure simulation contract" >&2
  exit 1
fi
if rg -n 'chaoscontrol-evidence|AGPL|vmm|explorer' "$ROOT/tools/chaoscontrol-bridge-harness/src" --glob '*.rs'; then
  echo "private bridge imported a forbidden AGPL/VM implementation" >&2
  exit 1
fi
if [[ -e "$ROOT/tools/chaoscontrol-bridge-harness/Cargo.toml" ]]; then
  echo "private bridge must not become an implicitly resolved nested Cargo package" >&2
  exit 1
fi

echo "deterministic simulation dependency boundary passed"
