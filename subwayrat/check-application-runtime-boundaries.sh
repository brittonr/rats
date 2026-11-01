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

# Renderers may not take a mutable receiver once they can draw a view. The only
# remaining shell is the ScrollableList compatibility method the Elm ledger
# retracts in item 21; everything else renders from an immutable reference.
shell_allowlist='subwayrat/crates/rat-widgets/src/scrollable_list.rs'
mutable_views="$(rg -U -n --no-heading \
    'fn (?:render|draw|view)\(\s*&mut self[^)]*(?:Frame|Buffer|Rect)' \
    subwayrat/crates/*/src || true)"
if printf '%s\n' "$mutable_views" | grep -v "^${shell_allowlist}:" | grep -q .; then
    printf '%s\n' "$mutable_views" | grep -v "^${shell_allowlist}:" >&2
    echo "view renderers must not take &mut self; only the rat-widgets shell may (ledger item 21)" >&2
    exit 1
fi

# A view pass may read state but never write it. This scans every
# fn render|draw|view body under subwayrat/crates/*/src for field assignments
# and interior-mutability calls on `self` or the supplied state.
render_writes="$(find subwayrat/crates -path '*/src/*.rs' -print0 \
    | xargs -0 awk '
        /^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?fn[[:space:]]+(render|draw|view)[[:space:]]*\(/ {
            infn = 1; depth = 0; started = 0; isview = 0
            sig = $0; fnfile = FILENAME; fnline = FNR
        }
        infn && !started && /Frame|Buffer|Rect/ { isview = 1 }
        infn {
            line = $0
            opened = gsub(/\{/, "{", line)
            closed = gsub(/\}/, "}", line)
            depth += opened - closed
            if (opened > 0) started = 1
            if (started && isview && line !~ /^[[:space:]]*\/\//) {
                if (line ~ /(state|self)\.[A-Za-z_][A-Za-z0-9_.]*[[:space:]]*(=|\+=|-=|\*=)[^=]/ \
                    || line ~ /(state|self)\.[A-Za-z_][A-Za-z0-9_.]*[[:space:]]*(=|\+=|-=|\*=)[[:space:]]*$/ \
                    || line ~ /\.(set|write|borrow_mut|resize)\(/) {
                    printf "%s:%d: %s\n", fnfile, FNR, line
                }
            }
            if (started && depth <= 0) infn = 0
        }
    ')"
if [ -n "$render_writes" ]; then
    printf '%s\n' "$render_writes" >&2
    echo "view renderers must not write state; report renderer facts from the host instead" >&2
    exit 1
fi

echo "application-runtime dependency and ownership boundaries passed"
