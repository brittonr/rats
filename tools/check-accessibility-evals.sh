#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
cd "$ROOT"

bash tools/check-elm-widget-default.sh
bash tools/check-gpucanvas-qualification.sh
bash tools/check-relax-evaluation.sh
bash tools/check-spreadsheet-formula-lane-evaluation.sh

echo "accessibility and architecture evaluations passed: #10 rail/receipt, #15 defer, #40 no-go, #49 local-A1 decision"
