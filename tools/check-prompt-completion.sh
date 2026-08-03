#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
PROMPT="$ROOT/ratcore/src/interaction"
EVIDENCE="$ROOT/docs/generated/prompt-completion"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/prompt-completion}"

for file in source-audit.tsv inventory.tsv adapter-matrix.tsv unpromoted.tsv replay.txt receipt.txt; do
  test -s "$EVIDENCE/$file" || { echo "missing prompt evidence: $file" >&2; exit 1; }
done

awk -F '\t' 'NR == 1 { if ($0 != "source\trevision\tlicense\treviewed_area\tadopted\trejected\tcopied_regions\tattribution") exit 1; next }
  NF != 8 { exit 1 }
  $1 == "GNU Emacs 30.2" && $2 == "29f3f150af5c5b065c3a9f39969429e5bb3285da" && $3 == "GPL-3.0-or-later" && $7 == "none" { accepted = 1 }
  END { if (!accepted || NR != 2) exit 1 }
' "$EVIDENCE/source-audit.tsv"

awk -F '\t' 'NR == 1 { if ($0 != "surface\towner_before\tquery\tcandidates\tmovement\thistory\tacceptance\tfocus_or_callback\tconvergence\tprivacy\tnext_action") exit 1; next }
  NF != 11 || $1 == "" || $11 == "" { exit 1 }
  END { if (NR < 12) exit 1 }
' "$EVIDENCE/inventory.tsv"
awk -F '\t' 'NR == 1 { if ($0 != "fact\tRatcore\tMeteorite action prompt\tSubwayrat fuzzy\towner_or_limit") exit 1; next }
  NF != 5 { exit 1 } END { if (NR < 13) exit 1 }
' "$EVIDENCE/adapter-matrix.tsv"
awk -F '\t' 'NR == 1 { if ($0 != "family\tstatus\treason\trevisit_requirement") exit 1; next }
  NF != 4 || $2 != "unpromoted" { exit 1 }
  { seen[$1] = 1 }
  END { split("forms select date tags spreadsheet editor quick-capture", required, " "); for (i in required) if (!seen[required[i]]) exit 1 }
' "$EVIDENCE/unpromoted.tsv"

for scenario in normal filter disabled movement changing-catalog history stale validation submit cancel sensitive; do
  count="$(grep -c "^scenario=$scenario " "$EVIDENCE/replay.txt")"
  [[ "$count" == 1 ]] || { echo "missing or duplicate prompt replay scenario: $scenario" >&2; exit 1; }
done
if rg -n 'password|token=|secret=|protected' "$EVIDENCE/replay.txt"; then
  echo "sensitive raw prompt value entered replay evidence" >&2
  exit 1
fi

if rg -n 'dioxus|ratatui|crossterm|web_sys|tokio|async_std|std::(fs|net|process|time)|dyn Fn|mpsc|channel\(|thread::|SystemTime|Instant|localStorage' \
  "$PROMPT" --glob '*.rs'; then
  echo "provider, renderer, executor, I/O, callback, or clock dependency entered Ratcore prompt" >&2
  exit 1
fi
if rg -n 'static (mut|[A-Z_]+:.*PromptSession)|OnceLock|LazyLock' "$PROMPT" --glob '*.rs'; then
  echo "global prompt ownership entered Ratcore" >&2
  exit 1
fi
rg -q 'reduce_command_palette_through_prompt' "$ROOT/meteorite/crates/met-command-palette/src/palette.rs" || {
  echo "Meteorite production command palette does not use the prompt adapter" >&2; exit 1;
}
for marker in 'ratcore::prompt_completion::reduce_prompt' 'PromptCompletionSnapshot' 'project_prompt'; do
  if ! rg -q "$marker" "$ROOT/subwayrat/crates/rat-fuzzy/src" "$PROMPT"; then
    echo "missing Subwayrat/shared prompt adapter marker: $marker" >&2; exit 1
  fi
done

mkdir -p "$TARGET"
(
  cd "$ROOT"
  cargo run -q -p ratcore --example prompt_completion_evidence > "$TARGET/replay.txt"
)
cmp "$EVIDENCE/replay.txt" "$TARGET/replay.txt"

source_sha="$(sha256sum "$EVIDENCE/source-audit.tsv" | awk '{print $1}')"
inventory_sha="$(sha256sum "$EVIDENCE/inventory.tsv" | awk '{print $1}')"
adapter_sha="$(sha256sum "$EVIDENCE/adapter-matrix.tsv" | awk '{print $1}')"
unpromoted_sha="$(sha256sum "$EVIDENCE/unpromoted.tsv" | awk '{print $1}')"
replay_sha="$(sha256sum "$EVIDENCE/replay.txt" | awk '{print $1}')"
implementation_sha="$(find "$PROMPT" -name '*.rs' -type f -print0 | sort -z | xargs -0 cat | sha256sum | awk '{print $1}')"
expected="$(printf 'profile=prompt-completion\nsource_sha256=%s\ninventory_sha256=%s\nadapter_sha256=%s\nunpromoted_sha256=%s\nreplay_sha256=%s\nimplementation_sha256=%s\n' "$source_sha" "$inventory_sha" "$adapter_sha" "$unpromoted_sha" "$replay_sha" "$implementation_sha")"
actual="$(cat "$EVIDENCE/receipt.txt")"
if [[ "$actual" != "$expected" ]]; then
  echo "prompt completion receipt is stale" >&2
  diff -u <(printf '%s\n' "$actual") <(printf '%s\n' "$expected") >&2 || true
  exit 1
fi

echo "prompt sessions, supplied snapshots, adapters, replay, privacy, and boundaries passed"
