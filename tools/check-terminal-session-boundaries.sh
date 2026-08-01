#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

for command_name in cargo jq rg; do
  if ! command -v "$command_name" >/dev/null 2>&1; then
    echo "terminal-session boundary check requires $command_name" >&2
    exit 1
  fi
done

metadata="$(mktemp)"
trap 'rm -f "$metadata"' EXIT
cargo metadata --locked --format-version 1 >"$metadata"

if ! jq -e '
  .workspace_members as $members
  | [.packages[]] as $graph
  | [.packages[] | select(.id as $id | $members | index($id))] as $workspace
  | [
      "iced",
      "iced_core",
      "iced_graphics",
      "iced_term",
      "alacritty_terminal",
      "portable-pty",
      "wezterm-pty",
      "conpty",
      "open",
      "arboard",
      "copypasta",
      "clipboard"
    ] as $forbidden_graph
  | [
      "tokio",
      "async-std",
      "async-executor",
      "async-channel",
      "smol",
      "futures"
    ] as $forbidden_direct
  | ($graph | all(. as $package | $forbidden_graph | index($package.name) | not))
    and ($workspace | all(
      . as $package
      | $package.dependencies
      | all(. as $dependency | $forbidden_graph | index($dependency.name) | not)
    ))
    and ($workspace | all(
      . as $package
      | $package.dependencies
      | all(. as $dependency | $forbidden_direct | index($dependency.name) | not)
    ))
    and ($workspace[] | select(.name == "ratcore") | .dependencies | map(.name) == ["blake3"])
' "$metadata" >/dev/null; then
  echo "terminal-session dependency boundary failed" >&2
  exit 1
fi

if rg -n 'iced_term|alacritty_terminal|portable[-_]pty|wezterm[-_]pty|TerminalSession(Id|Intent|Event|Effect|Snapshot|Service)' \
  ratcore/src subwayrat/crates meteorite/crates; then
  echo "deferred terminal integration must not create an implementation or placeholder API" >&2
  exit 1
fi

if find . -path './target' -prune -o \
    \( -name 'tauri.conf.json' -o -name 'Tauri.toml' -o -iname '*tauri*.json' \) -print -quit \
    | grep -q .; then
  echo "terminal-session consumer decision is stale: a Tauri configuration now exists" >&2
  exit 1
fi

if find . -path './target' -prune -o -name Cargo.toml -print0 \
    | xargs -0 rg -n '(^|[[:space:]])tauri[[:space:]]*='; then
  echo "terminal-session consumer decision is stale: a Tauri dependency now exists" >&2
  exit 1
fi

decision_doc="docs/terminal-session-integration.md"
for row in \
  '| Subwayrat native | **unsupported**' \
  '| Subwayrat Ratzilla/browser | **unsupported**' \
  '| Meteorite native/Tauri | **unsupported**' \
  '| Meteorite standalone browser | **unsupported**'; do
  if ! rg -F --quiet "$row" "$decision_doc"; then
    echo "terminal-session platform matrix is missing deferred row: $row" >&2
    exit 1
  fi
done

for requirement in \
  source_adoption consumer_gate platform_matrix boundary service delivery security bindings \
  renderer_pilot decision dependency_boundary promotion verification; do
  if ! rg -F --quiet "r[terminal_session_integration.$requirement]" "$decision_doc"; then
    echo "terminal-session decision is missing requirement evidence: $requirement" >&2
    exit 1
  fi
done

echo "terminal-session deferred decision and dependency boundaries passed"
