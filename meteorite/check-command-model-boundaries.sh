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
  | ($workspace | all(.name != "dioxus-tea"))
    and ($workspace | all(.dependencies | all(.name != "dioxus-tea")))
    and ($workspace[] | select(.name == "ratcore") | .dependencies
      | all((.name != "dioxus")
        and (.name != "dioxus-core")
        and (.name != "dioxus-signals")
        and (.name | startswith("met-") | not)))
    and ($workspace[] | select(.name == "met-hooks") | .dependencies
      | all((.name != "dioxus-tea") and (.name != "futures-util")))
' "$metadata" >/dev/null; then
    echo "command-model metadata dependency boundary failed" >&2
    exit 1
fi

binding="meteorite/crates/met-hooks/src/use/command_model.rs"
if rg -n 'use_coroutine|Unbounded(Sender|Receiver)|futures_util|spawn\(' "$binding"; then
    echo "command-model binding must not own coroutine, channel, futures, or task infrastructure" >&2
    exit 1
fi

if rg -n 'dioxus|met_hooks|met-hooks|meteorite' ratcore/src/command_palette.rs; then
    echo "Ratcore command-palette core must remain renderer-independent" >&2
    exit 1
fi

echo "command-model dependency and ownership boundaries passed"
