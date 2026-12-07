#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
cd "$ROOT"

fail() { echo "gpucanvas qualification: $*" >&2; exit 1; }

matrix="docs/generated/gpucanvas-qualification/qualification.tsv"
decision="docs/generated/gpucanvas-qualification/decision.txt"

awk -F '\t' '
  NR == 1 {
    if ($1 != "cell" || $2 != "requirement" || $3 != "status" || $4 != "evidence" || $5 != "reason") exit 10
    next
  }
  NF != 5 || $1 == "" || $2 == "" || $4 == "" || $5 == "" { exit 11 }
  $3 != "pass" && $3 != "selected" && $3 != "defer" && $3 != "blocked-external" && $3 != "blocked-local-browser" { exit 12 }
  { seen[$1]++; status[$3]++; if ($1 == "decision" && $3 != "defer") exit 13 }
  END {
    if (NR != 10) exit 14
    if (status["defer"] != 1 || status["pass"] != 2 || status["selected"] != 1) exit 15
    if (status["blocked-external"] != 4 || status["blocked-local-browser"] != 1) exit 16
    if (seen["cohort"] != 1 || seen["source"] != 1 || seen["mounted-consumer"] != 1) exit 17
  }
' "$matrix" || fail "qualification matrix is malformed or claims a decision other than defer"

for line in \
  'schema=gpucanvas-qualification-v1' \
  'decision=defer' \
  'default_renderer=dom' \
  'adapter_dependency=none' \
  'prerequisite_1=OnixResearch/graphics-lab#1-open' \
  'prerequisite_2=OnixResearch/graphics-lab#2-open' \
  'prerequisite_3=OnixResearch/graphics-lab#3-open' \
  'pinned_chromium=149.0.7827.53' \
  'host_chromium=157.0.8103.38' \
  'blocked_cell=mounted-consumer' \
  'adoption_gate=all-adopt-required-cells-pass' \
  'claim=evaluation-only'; do
  rg -Fxq "$line" "$decision" || fail "decision record is missing or changed: $line"
done

if rg -n 'gpucanvas|html-in-canvas|html_in_canvas' \
  --glob 'Cargo.toml' --glob 'Cargo.lock' --glob 'package.json' \
  Cargo.toml Cargo.lock ratcore subwayrat meteorite iced mobile; then
  fail "a gpucanvas/HTML-in-Canvas dependency entered the maintained workspace"
fi

if rg -n 'gpucanvas|html_in_canvas|html-in-canvas' \
  --glob '*.rs' ratcore subwayrat meteorite iced mobile; then
  fail "maintained source imports an unqualified compositor"
fi

if rg -n 'gpucanvas' meteorite/crates/met-showcase/src; then
  fail "the default gallery imports an unqualified compositor"
fi

echo "gpucanvas qualification passed: decision=defer, 1 local-browser cell blocked by pinned Chromium 149.0.7827.53 vs host 157.0.8103.38, no workspace dependency"
