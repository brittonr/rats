#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
cd "$ROOT"

if [[ "${MANTLE_DEVSHELL_ZERO_NIX:-0}" != "1" ]] \
  && [[ "${RATS_USE_NIX:-0}" != "1" ]] \
  && command -v nu >/dev/null 2>&1 \
  && [[ -f "$ROOT/tools/mantle_shell.nu" ]]; then
  exec nu "$ROOT/tools/mantle_shell.nu" \
    --repo-root "$ROOT" \
    --profile default \
    --exec bash "$ROOT/tools/check-relax-evaluation.sh" "$@"
elif [[ "${RATS_USE_NIX:-0}" == "1" ]] \
  && [[ "${RATS_RELAX_EVAL_IN_NIX:-0}" != "1" ]] \
  && command -v nix >/dev/null 2>&1; then
  exec env RATS_RELAX_EVAL_IN_NIX=1 \
    nix develop "$ROOT/ratcore" -c bash "$ROOT/tools/check-relax-evaluation.sh" "$@"
fi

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
  'tool_availability=out-of-tree-pinned-build' \
  'blocker=none' \
  'execution=measured' \
  'execution_receipt=docs/generated/relax-evaluation/execution.txt' \
  'live_edit_receipt=docs/generated/relax-evaluation/live-edit.txt' \
  'live_patch=measured-function-body,used-import,trait-default-method,fn-signature,static-const,derive-attribute-change' \
  'restart_required=struct-layout,added-macro_rules,enum-layout,proc-macro-definition' \
  'state_preservation=rat-starter-measured;rat-showcase-measured;iced-showcase-measured' \
  'release_ci_impact=none' \
  'claim=no-adoption'; do
  rg -Fxq "$line" "$decision" || fail "decision record is missing or changed: $line"
done

awk -F '\t' '
  NR == 1 { if ($1 != "target" || $2 != "workspace_package" || $3 != "shape" || $4 != "status" || $5 != "blocker") exit 10; next }
  NF != 5 || $1 == "" || $2 == "" || $3 == "" || $4 == "" || $5 == "" { exit 11 }
  $4 != "live-edit-state-preserved" && $4 != "not-applicable" { exit 12 }
  { seen[$1]++; status[$4]++; row[$1] = $4 }
  END {
    if (NR != 5) exit 13
    if (seen["rat-starter"] != 1 || seen["rat-showcase"] != 1 || seen["iced-showcase"] != 1 || seen["met-showcase"] != 1) exit 14
    if (status["live-edit-state-preserved"] != 3 || status["not-applicable"] != 1) exit 15
    if (row["rat-starter"] != "live-edit-state-preserved") exit 16
    if (row["rat-showcase"] != "live-edit-state-preserved") exit 17
    if (row["iced-showcase"] != "live-edit-state-preserved") exit 18
  }
' "$targets" || fail "target matrix is malformed"

# The live-edit receipt is the measured state-preservation record. It is
# separate from the execution receipt so a failed or partial live-edit run
# cannot be mistaken for the run matrix.
live="docs/generated/relax-evaluation/live-edit.txt"
[[ -f "$live" ]] || fail "missing live-edit receipt"
[[ -f tools/relax-live-edit-harness.py ]] || fail "missing live-edit harness"
for line in \
  'schema=relax-live-edit-receipt-v1' \
  'source.revision=dec2c5b01e9ff22d2a34e34bd08b5202b5997109' \
  'binary.sha256=6fd7412b0af6b63e7d3b8fce54901883cb2245e2e0050adeda6d21cdc1f0142e' \
  'target=rat-starter' \
  'target.pre_edit=Count: 3' \
  'target.post_edit=Tally: 4' \
  'target.state_preserved=yes' \
  'target.restart_observed=no' \
  'class.struct_field_added=restart-required;old-code-kept;state-reset-on-relaunch' \
  'class.macro_rules_added=restart-required;old-code-kept' \
  'class.enum_layout=restart-required;old-code-kept;state-kept' \
  'class.static_const=patched-live;state-kept;2 fn(s) installed;new const value takes effect' \
  'class.derive_attribute_change=patched-live;state-kept;0 fn(s) installed;Hash added to Model' \
  'class.proc_macro_definition=not-applied-live;0 item(s) changed;0 fn(s) installed;restart-required-to-change-expansion' \
  'gap.live_edit_classes_unmeasured=none'; do
  rg -Fq "$line" "$live" || fail "live-edit receipt is missing or changed: $line"
done

for target in rat-showcase iced-showcase; do
  rg -Fq "target=$target" "$live" || fail "live-edit receipt has no $target cell"
done
for fact in \
  'target.patch.report=relax live: main.rs: patched (1 item(s) changed, 2 fn(s) installed) in 198.0 ms' \
  'target.patch.report=relax live: views.rs: patched (1 item(s) changed, 1 fn(s) installed) in 33.8 ms' \
  'target.post_edit=Kept value: rats!' \
  'target.post_edit=kept-transitions=4'; do
  rg -Fq "$fact" "$live" || fail "live-edit receipt is missing measured fact: $fact"
done

# The receipt records an out-of-tree binary. A different relax on PATH means
# the measured matrix may be stale; rerun the targets before changing it.
if command -v relax >/dev/null 2>&1 || cargo relax --version >/dev/null 2>&1; then
  fail "a relax binary is now on PATH; rerun the target matrix and replace this measured receipt"
fi

receipt="docs/generated/relax-evaluation/execution.txt"
[[ -f "$receipt" ]] || fail "missing execution receipt"
for line in \
  'schema=relax-execution-receipt-v1' \
  'source.revision=dec2c5b01e9ff22d2a34e34bd08b5202b5997109' \
  'build.command=cargo build --release --jobs 8 --manifest-path Cargo.toml -p relax-runner --bin relax' \
  'binary.sha256=aa57593b6ac968c31d5813a83f0e6265c8677fe1a8d07ecaeb8dda79dfb2bbe2' \
  'decision=no-go unchanged; no repository build, test, release or CI path references Relax'; do
  rg -Fxq "$line" "$receipt" || fail "execution receipt is missing or changed: $line"
done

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
if rg -n 'relax' mantle.ncl mantle.devshell.ncl lib/repo_manifest.ncl; then
  fail "Relax entered the Mantle build graph"
fi
if rg -n 'relax' .github tools --glob '*.yml' --glob '*.yaml' --glob '*.sh' --glob '*.nix' --glob '*.nu' \
  | rg -v 'check-relax-evaluation|docs/generated/relax'; then
  fail "a release or CI workflow references Relax"
fi

echo "relax evaluation passed: decision=no-go, execution and state preservation measured out-of-tree (3 targets measured, 1 N/A), no build/CI dependency"
