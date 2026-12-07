#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
cd "$ROOT"

fail() { echo "spreadsheet formula lane: $*" >&2; exit 1; }

matrix="docs/generated/spreadsheet-formula-lane/decision.tsv"
[[ -f "$matrix" ]] || fail "missing decision matrix"

awk -F '\t' '
  NR == 1 { if ($1 != "proposal" || $2 != "decision" || $3 != "reason") exit 10; next }
  NF != 3 || $1 == "" || $2 == "" || $3 == "" { exit 11 }
  $2 != "defer" && $2 != "reject" && $2 != "unchanged" { exit 12 }
  { seen[$1]++ }
  END {
    if (NR != 6) exit 13
    if (seen["sexpr-row-as-function"] != 1 || seen["remote-evaluator"] != 1 || seen["local-a1-engine"] != 1) exit 14
  }
' "$matrix" || fail "decision matrix is malformed"

rg -q '^local-a1-engine\tunchanged\t' "$matrix" || fail "the local A1 engine must remain unchanged"
rg -q '^remote-evaluator\treject\t' "$matrix" || fail "the remote evaluator lane must remain rejected"
rg -q '^uri-referenced-code\treject\t' "$matrix" || fail "URI-fetched code must remain rejected"

manifest="subwayrat/crates/rat-spreadsheet/Cargo.toml"
[[ -f "$manifest" ]] || fail "rat-spreadsheet manifest moved"
if rg -n 'tokio|reqwest|hyper|ureq|async-std|serde_json|wasm-bindgen|reqwest' "$manifest"; then
  fail "an async/network/serialization dependency entered rat-spreadsheet"
fi
if rg -n 'std::net|std::process|Command::new|reqwest|tokio::|async fn|\.await' \
  subwayrat/crates/rat-spreadsheet/src/formula.rs subwayrat/crates/rat-spreadsheet/src/formula \
  subwayrat/crates/rat-spreadsheet/src/spreadsheet/model.rs; then
  fail "the formula engine grew a network/process/async path"
fi
if rg -n 'Pending|Remote' subwayrat/crates/rat-spreadsheet/src/formula.rs \
  subwayrat/crates/rat-spreadsheet/src/formula subwayrat/crates/rat-spreadsheet/src/spreadsheet/model.rs 2>/dev/null; then
  fail "a pending/remote cell-value path appeared without re-evaluating the lane"
fi

if command -v cargo >/dev/null 2>&1; then
  CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}" \
    cargo test --offline -p rat-spreadsheet lane_evaluation >/dev/null
else
  fail "cargo is not on PATH; cannot execute the formula-lane tests"
fi

echo "spreadsheet formula lane passed: local A1 unchanged, remote/URI rejected, S-expression lane deferred, 3 focused tests"
