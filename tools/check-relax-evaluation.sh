#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
cd "$ROOT"

fail() { echo "relax evaluation: $*" >&2; exit 1; }

decision="docs/generated/relax-evaluation/decision.txt"
targets="docs/generated/relax-evaluation/targets.tsv"

[[ -f "$decision" ]] || fail "missing decision record"
[[ -f "$targets" ]] || fail "missing target matrix"

for line in \
  'schema=relax-edit-loop-evaluation-v1' \
  'decision=no-go' \
  'optional_experiment=defer' \
  'adoption=none' \
  'source_revision=dec2c5b01e9ff22d2a34e34bd08b5202b5997109' \
  'tool_availability=blocked' \
  'blocker=relax-binary-unavailable' \
  'execution=none' \
  'live_patch=function-bodies-only' \
  'release_ci_impact=none' \
  'claim=no-adoption'; do
  rg -Fxq "$line" "$decision" || fail "decision record is missing or changed: $line"
done

awk -F '\t' '
  NR == 1 { if ($1 != "target" || $2 != "workspace_package" || $3 != "shape" || $4 != "status" || $5 != "blocker") exit 10; next }
  NF != 5 || $1 == "" || $2 == "" || $3 == "" || $4 == "" || $5 == "" { exit 11 }
  $4 != "blocked-relax-unavailable" && $4 != "not-applicable" { exit 12 }
  { seen[$1]++; status[$4]++ }
  END {
    if (NR != 5) exit 13
    if (seen["rat-starter"] != 1 || seen["rat-showcase"] != 1 || seen["iced-showcase"] != 1 || seen["met-showcase"] != 1) exit 14
    if (status["blocked-relax-unavailable"] != 3 || status["not-applicable"] != 1) exit 15
  }
' "$targets" || fail "target matrix is malformed"

# The receipt is blocked, not silently passing. A locally available Relax means
# the unexecuted matrix is stale; rerun the targets before changing this record.
if command -v relax >/dev/null 2>&1 || cargo relax --version >/dev/null 2>&1; then
  fail "a relax binary is now available; rerun the target matrix and replace this blocked receipt"
fi

[[ -f subwayrat/crates/rat-starter/Cargo.toml ]] || fail "rat-starter manifest moved"
[[ -f subwayrat/crates/rat-showcase/Cargo.toml ]] || fail "rat-showcase manifest moved"
[[ -f iced/crates/iced-showcase/Cargo.toml ]] || fail "iced-showcase manifest moved"
rg -q 'crossterm' subwayrat/crates/rat-starter/Cargo.toml || fail "rat-starter no longer has the evaluated crossterm shape"
rg -q 'ratatui' subwayrat/crates/rat-showcase/Cargo.toml || fail "rat-showcase no longer has the evaluated ratatui shape"
rg -q 'iced\.workspace = true' iced/crates/iced-showcase/Cargo.toml || fail "iced-showcase no longer uses the workspace Iced pin"
rg -q 'rev = "1296490"' Cargo.toml || fail "the pinned Iced fork revision changed; re-evaluate before reusing this receipt"

if rg -n 'relax' --glob 'Cargo.toml' --glob 'Cargo.lock' --glob '*.nix' \
  Cargo.toml Cargo.lock flake.nix flake.lock ratcore subwayrat meteorite iced mobile; then
  fail "Relax entered the maintained build graph"
fi
if rg -n 'relax' .github tools --glob '*.yml' --glob '*.yaml' --glob '*.sh' --glob '*.nix' \
  | rg -v 'check-relax-evaluation|docs/generated/relax'; then
  fail "a release or CI workflow references Relax"
fi

echo "relax evaluation passed: decision=no-go, execution blocked (no binary), 3 requested targets unexecuted, no build/CI dependency"
