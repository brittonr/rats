#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

metadata="$(mktemp)"
trap 'rm -f "$metadata"' EXIT
cargo metadata --format-version 1 >"$metadata"

if ! jq -e '
  .workspace_members as $members
  | [.packages[] | select(.id as $id | $members | index($id))] as $workspace
  | ($workspace | all(.name != "ratatui-elm" and .name != "iced"))
    and ($workspace | map(select(.name != "iced-showcase" and .name != "iced-widgets"))
      | all(.dependencies | all(.name != "ratatui-elm" and .name != "iced")))
    and ($workspace[] | select(.name == "iced-showcase") | .dependencies
      | any(.name == "iced"))
    and ($workspace[] | select(.name == "iced-widgets") | .dependencies
      | any(.name == "iced"))
    and ($workspace[] | select(.name == "ratcore") | .dependencies
      | all((.name != "crossterm")
        and (.name != "ratatui")
        and (.name != "dioxus")
        and (.name | startswith("met-") | not)
        and (.name | startswith("rat-showcase") | not)))
    and ($workspace[] | select(.name == "rat-showcase") | .dependencies
      | all((.name != "ratatui-elm")
        and (.name != "iced")
        and (.name != "tokio")
        and (.name != "futures")
        and (.name != "async-channel")))
    and ($workspace | map(select(.name | startswith("met-")))
      | all(.dependencies | all(.name != "rat-showcase")))
' "$metadata" >/dev/null; then
    echo "application-runtime metadata dependency boundary failed" >&2
    exit 1
fi

pure_shell="subwayrat/crates/rat-showcase/src/application.rs"
pure_work="subwayrat/crates/rat-showcase/src/application/operation.rs"
if rg -n 'crossterm|ratatui|dioxus|Instant::now|event::(poll|read)|std::(fs|process|thread)' \
    "$pure_shell" "$pure_work"; then
    echo "typed application update boundary must not collect events or own renderer/runtime effects" >&2
    exit 1
fi

if rg -n 'ratatui_elm|ratatui-elm|iced::|use iced' \
    subwayrat/crates/rat-showcase/src ratcore/src meteorite/crates; then
    echo "application-runtime pilot must not introduce Iced or ratatui-elm coupling" >&2
    exit 1
fi

echo "application-runtime dependency and ownership boundaries passed"
