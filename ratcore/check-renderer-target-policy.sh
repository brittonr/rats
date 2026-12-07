#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

for command_name in cargo jq rg; do
  if ! command -v "$command_name" >/dev/null 2>&1; then
    echo "renderer target policy boundary check requires $command_name" >&2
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
  echo "Ratcore renderer target policy gained a non-pure dependency" >&2
  exit 1
fi

policy_sources="ratcore/src/showcase_renderers/taxonomy"
if rg -n -i 'ratatui::|ratzilla::|dioxus::|iced::|web_sys|crossterm::|std::(fs|env|process|time)|tokio::|async[[:space:]]+fn|executor::|WindowHandle|GraphicsContext|NodeRef|(^|[^A-Za-z])Document([^A-Za-z]|$)|terminal::' \
  "$policy_sources"; then
  echo "Ratcore renderer target policy contains renderer, runtime, I/O, clock, environment, or executor coupling" >&2
  exit 1
fi

for requirement in \
  taxonomy catalog scopes validation specialized_matrices compatibility boundary verification; do
  if ! rg -F --quiet "r[renderer_target_policy.$requirement]" docs/renderer-target-policy.md; then
    echo "renderer target policy evidence is missing requirement: $requirement" >&2
    exit 1
  fi
done

for requirement in \
  'r[renderer_parity_matrix.renderer_scope_policy]' \
  'r[showcase_fixtures.renderer_scope_policy]' \
  'r[snapshot_docs.evidence_adapter_registry]'; do
  if ! rg -F --quiet "$requirement" docs/renderer-target-policy.md; then
    echo "renderer target policy consumer evidence is missing requirement: $requirement" >&2
    exit 1
  fi
done

echo "renderer target policy purity and evidence boundaries passed"
