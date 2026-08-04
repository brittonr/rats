#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RECEIPT="$ROOT/docs/generated/ratzilla-browser-input/receipt.json"
CAPABILITIES="$ROOT/docs/generated/ratzilla-browser-input/capabilities.tsv"
BROWSER="${SUBWAYRAT_WEB_BROWSER:-chromium}"
EXPECTED_BROWSER="Chromium 149.0.7827.53"
EXPECTED_ROWS=12
COMMAND_TEXT="./tools/check-workspace.sh subwayrat-web"

require_command() {
  if ! command -v "$1" >/dev/null 2>&1; then
    printf 'missing prerequisite for Ratzilla browser input evidence: %s\n' "$1" >&2
    exit 65
  fi
}

source_hash() {
  {
    find "$ROOT/subwayrat/crates/rat-ratzilla" -type f -print
    printf '%s\n' \
      "$ROOT/Cargo.lock" \
      "$ROOT/Cargo.toml" \
      "$ROOT/ratcore/src/catalog/web.rs" \
      "$ROOT/ratcore/src/catalog/web/data.rs" \
      "$ROOT/tools/check-workspace.sh" \
      "$ROOT/tools/subwayrat-web-browser-smoke.rs" \
      "$ROOT/tools/check-ratzilla-browser-input-evidence.sh" \
      "$ROOT/docs/ratzilla-browser-input-lifecycle.md" \
      "$CAPABILITIES"
  } | LC_ALL=C sort -u | while IFS= read -r path; do
    relative="${path#"$ROOT/"}"
    printf '%s\0' "$relative"
    sha256sum "$path" | awk '{print $1}' | tr -d '\n'
    printf '\0'
  done | sha256sum | awk '{print $1}'
}

require_command sha256sum
require_command jq
require_command "$BROWSER"

[[ -f "$RECEIPT" ]] || { printf 'missing Ratzilla browser input receipt: %s\n' "$RECEIPT" >&2; exit 65; }
[[ -f "$CAPABILITIES" ]] || { printf 'missing Ratzilla capability matrix: %s\n' "$CAPABILITIES" >&2; exit 65; }

header="$(head -n 1 "$CAPABILITIES")"
expected_header=$'capability_id\towner\tstatus\tevidence_grade\treason\tnext_action'
[[ "$header" == "$expected_header" ]] || { printf 'malformed Ratzilla capability header\n' >&2; exit 65; }
rows="$(( $(wc -l < "$CAPABILITIES") - 1 ))"
[[ "$rows" -eq "$EXPECTED_ROWS" ]] || { printf 'unexpected Ratzilla capability row count: %s\n' "$rows" >&2; exit 65; }
if [[ "$(tail -n +2 "$CAPABILITIES" | cut -f1)" != "$(tail -n +2 "$CAPABILITIES" | cut -f1 | LC_ALL=C sort)" ]]; then
  printf 'Ratzilla capability rows are not sorted\n' >&2
  exit 65
fi
if awk -F '\t' '$3 == "complete" && $4 != "mounted-direct" { found=1 } END { exit !found }' "$CAPABILITIES"; then
  printf 'complete Ratzilla capability lacks mounted-direct evidence\n' >&2
  exit 65
fi

observed_browser="$($BROWSER --version | head -n 1 | xargs)"
[[ "$observed_browser" == "$EXPECTED_BROWSER" ]] || {
  printf 'unexpected exact browser identity: expected=%s observed=%s\n' "$EXPECTED_BROWSER" "$observed_browser" >&2
  exit 65
}

expected_source="$(source_hash)"
expected_command="$(printf '%s' "$COMMAND_TEXT" | sha256sum | awk '{print $1}')"
expected_capabilities="$(sha256sum "$CAPABILITIES" | awk '{print $1}')"

jq -e \
  --arg source "$expected_source" \
  --arg command "$expected_command" \
  --arg capabilities "$expected_capabilities" \
  --arg browser "$EXPECTED_BROWSER" \
  '.schema == "rats.ratzilla-browser-input-receipt.v1"
   and .profile == "subwayrat-web"
   and .target == "wasm32-unknown-unknown"
   and .backend == "ratzilla-dom-0.3.1"
   and .browser == $browser
   and .source_sha256 == $source
   and .command_sha256 == $command
   and .capabilities_sha256 == $capabilities
   and .verdict == "PASS"
   and (.direct_scenarios | length == 17)
   and (.non_claims | length >= 8)' "$RECEIPT" >/dev/null || {
  printf 'stale or malformed Ratzilla browser input receipt: %s\n' "$RECEIPT" >&2
  printf 'expected source_sha256=%s command_sha256=%s capabilities_sha256=%s\n' \
    "$expected_source" "$expected_command" "$expected_capabilities" >&2
  exit 65
}

printf 'Ratzilla browser input evidence passed: browser=%s capabilities=%s source_sha256=%s\n' \
  "$observed_browser" "$rows" "$expected_source"
