#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
GENERATED="$ROOT/docs/generated/editor-document-view"
FIXTURE="$ROOT/tools/editor-document-view-evaluation.rs"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/editor-document-view-evaluation}"
mkdir -p "$TARGET"

check_tsv() { local file="$1" columns="$2" minimum="$3"; awk -F '\t' -v cols="$columns" -v min="$minimum" 'NR==1{if(NF!=cols)exit 10;next} NF!=cols{exit 11} {for(i=1;i<=NF;i++)if($i=="")exit 12} END{if(NR<min)exit 13}' "$file"; }
check_tsv "$GENERATED/source-audit.tsv" 6 7
check_tsv "$GENERATED/terminology-inventory.tsv" 6 19
check_tsv "$GENERATED/tile-boundary.tsv" 6 10
check_tsv "$GENERATED/consumer-gate.tsv" 7 8
check_tsv "$GENERATED/position-matrix.tsv" 6 8
check_tsv "$GENERATED/unicode-corpus.tsv" 7 13
check_tsv "$GENERATED/decoration-matrix.tsv" 6 7
check_tsv "$GENERATED/transaction-matrix.tsv" 7 9
check_tsv "$GENERATED/renderer-matrix.tsv" 11 8

awk -F '\t' 'NR>1&&$1=="candidate Ratcore API"{if($6!="fails two-consumer and named-app gates"||$7!="do not create")exit 20;found=1} END{if(!found)exit 21}' "$GENERATED/consumer-gate.tsv"
awk -F '\t' 'NR>1&&$1=="Iced experimental"{if($2!="private plain fixture only"||$11=="")exit 22;found=1} END{if(!found)exit 23}' "$GENERATED/renderer-matrix.tsv"
awk -F '\t' 'NR>1&&$1=="Tile-ViewId"{found=1} END{if(!found)exit 24}' "$GENERATED/terminology-inventory.tsv"

grep -q '29f3f150af5c5b065c3a9f39969429e5bb3285da' "$GENERATED/source-audit.tsv"
grep -q '62df72ca1ebbb33d96ca3c2714efed15054afe99' "$GENERATED/source-audit.tsv"

rustc --edition 2024 --test -D warnings "$FIXTURE" -o "$TARGET/editor-document-view-evaluation"
"$TARGET/editor-document-view-evaluation"

for forbidden in 'EditorDocumentId' 'DocumentViewId' 'TextPosition' 'TextRange' 'EditTransaction' 'DecorationRegistry' 'DocumentStore'; do
  if rg -n "pub (struct|enum|trait) $forbidden" "$ROOT/ratcore/src" "$ROOT/subwayrat/crates" "$ROOT/meteorite/crates" --glob '*.rs'; then
    echo "unapproved production editor contract found: $forbidden" >&2
    exit 1
  fi
done
for dependency in ropey crop xi-rope lsp-types yrs automerge; do
  if cargo metadata --locked --no-deps --format-version 1 | grep -q "\"name\":\"$dependency\""; then
    echo "unapproved editor evaluation dependency found: $dependency" >&2
    exit 1
  fi
done
# Grapheme segmentation is not a shared position contract: Ratcore must stay free of it, but the
# terminal-local widgets (rat-editor, rat-widgets, ...) use unicode-segmentation for their own
# cursor steps and display cells.
if cargo metadata --locked --no-deps --format-version 1 \
  | jq -e '.packages[] | select(.name == "ratcore") | .dependencies[] | select(.name == "unicode-segmentation")' >/dev/null; then
  echo "unapproved editor evaluation dependency found in ratcore: unicode-segmentation" >&2
  exit 1
fi
if rg -n 'tile[_-](core|protocol)|emacs' "$ROOT/ratcore" "$ROOT/subwayrat/crates" "$ROOT/meteorite/crates" --glob '*.rs' --glob '*.toml'; then
  echo 'Emacs or Tile dependency leaked into reusable source' >&2
  exit 1
fi

for file in consumer-gate decoration-matrix position-matrix renderer-matrix source-audit terminology-inventory tile-boundary transaction-matrix unicode-corpus; do
  printf '%s_sha256=%s\n' "${file//-/_}" "$(sha256sum "$GENERATED/$file.tsv"|awk '{print $1}')"
done > "$TARGET/hashes.txt"
fixture_hash="$(sha256sum "$FIXTURE"|awk '{print $1}')"
cat > "$TARGET/decision.txt" <<EOF
schema=editor-document-view-evaluation-v1
decision=defer-shared-contract-localize-terminal-work
public_api=none
production_dependency=none
emacs_revision=29f3f150af5c5b065c3a9f39969429e5bb3285da
tile_revision=62df72ca1ebbb33d96ca3c2714efed15054afe99
consumer_gate=failed-one-terminal-family-no-maintained-meteorite-consumer
position_policy=unresolved-explicit-boundary-conversions-preferred
revisit_trigger=two-maintained-semantic-consumers-plus-named-application-plus-100-duplicate-lines-plus-position-policy
$(cat "$TARGET/hashes.txt")
private_fixture_sha256=$fixture_hash
claim=evaluation-only-no-editor-or-parity-implementation
EOF
cmp "$GENERATED/decision.txt" "$TARGET/decision.txt"
echo 'editor document/view inventory, private fixtures, authority, and defer decision passed'
