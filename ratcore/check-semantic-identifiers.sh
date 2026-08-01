#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$root"

primitive_aliases="$(
  rg -n --glob '*.rs' \
    'pub type [A-Za-z0-9_]*Id[[:space:]]*=[[:space:]]*(String|u(8|16|32|64|size)|i(8|16|32|64|size))[[:space:]]*;' \
    src || true
)"
expected_aliases=$'src/arrange/core.rs:52:pub type PanelId = String;\nsrc/docking/shell.rs:18:pub type ShellPanelId = String;'

if [[ "$primitive_aliases" != "$expected_aliases" ]]; then
  printf 'unexpected public primitive ID aliases:\n%s\n' "$primitive_aliases" >&2
  printf 'expected only documented docking aliases:\n%s\n' "$expected_aliases" >&2
  exit 1
fi

forbidden_patterns=(
  'pub type (LiveId|PersistedId|NotificationId|ActivityId|NotificationActionId) ='
  'pub type (ChromeSurfaceId|ChromeItemId|ChromeActionId|PointerTargetId|PointerActionId) = String'
  'pub type NodeId = u32'
  'pub (action_id|document_id|fixture_id): String'
  'pub (workspace|tab|pane): super::types::LiveId'
)

for pattern in "${forbidden_patterns[@]}"; do
  if rg -n --glob '*.rs' "$pattern" \
    src/action src/adapter src/attention src/catalog src/chrome src/hierarchy \
    src/notification src/pointer src/workspace_shell; then
    printf 'selected semantic identity boundary regressed: %s\n' "$pattern" >&2
    exit 1
  fi
done

printf 'semantic identifier boundary audit passed\n'
