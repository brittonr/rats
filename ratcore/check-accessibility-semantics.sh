#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

for command_name in cargo jq rg; do
  if ! command -v "$command_name" >/dev/null 2>&1; then
    echo "accessibility semantic boundary check requires $command_name" >&2
    exit 1
  fi
done

metadata="$(mktemp)"
trap 'rm -f "$metadata"' EXIT
cargo metadata --locked --format-version 1 >"$metadata"

if ! jq -e '
  .workspace_members as $members
  | [.packages[] | select(.id as $id | $members | index($id))] as $workspace
  | ($workspace[] | select(.name == "ratcore") | .dependencies | map(.name) == ["blake3"])
  | .
' "$metadata" >/dev/null; then
  echo "Ratcore accessibility semantics gained a non-pure dependency" >&2
  exit 1
fi

semantic_sources="ratcore/src/attention/accessibility"
if rg -n -i 'dioxus|aria[_-]|accesskit|iced::|xilem|masonry|ratatui|crossterm|web_sys|std::(fs|env|process|time)|tokio|async|screen.reader' \
  "$semantic_sources"; then
  echo "Ratcore accessibility semantics contain renderer, runtime, I/O, or platform coupling" >&2
  exit 1
fi

if rg -n '(^|[^A-Za-z])(Rect|Bounds|Point|Size|WindowHandle|NodeBuilder)([^A-Za-z]|$)' \
  "$semantic_sources"; then
  echo "renderer geometry or native node construction must stay adapter-owned" >&2
  exit 1
fi

for requirement in \
  source_adoption vocabulary tree validation incremental_updates action_routing adapters \
  fixture_evidence boundary verification; do
  if ! rg -F --quiet "r[accessibility_semantics.$requirement]" docs/accessibility-semantics.md; then
    echo "accessibility semantics evidence is missing requirement: $requirement" >&2
    exit 1
  fi
done

echo "accessibility semantic purity and evidence boundaries passed"
