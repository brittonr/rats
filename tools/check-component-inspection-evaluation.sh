#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/component-inspection-evaluation}"
GENERATED="$ROOT/docs/generated/component-inspection"
FIXTURE="$ROOT/tools/component-inspection-evaluation.rs"
mkdir -p "$TARGET"

awk -F '\t' 'NR==1{if(NF!=9)exit 10;next} NF!=9||$1==""||$2==""||$3==""||$4==""||$5==""||$6==""||$7==""||$8==""||$9==""||seen[$1]++{exit 11} END{if(NR<13)exit 12}' "$GENERATED/fact-inventory.tsv"
awk -F '\t' 'NR==1{if(NF!=8)exit 20;next} NF!=8||$1==""||$8==""||seen[$1]++{exit 21} $1=="universal-trait-property-bag"&&$8!="reject"{exit 22} END{if(NR<7)exit 23}' "$GENERATED/alternatives.tsv"
awk -F '\t' 'NR==1{if(NF!=9)exit 30;next} NF!=9||$1==""||$2==""||$8==""||$9==""{exit 31} {rows[$1]++;renderers[$2]++} END{if(rows["tabs"]<2||rows["workspace-actions"]<2||renderers["Subwayrat"]<2||renderers["Meteorite"]<2||renderers["Iced experimental"]<1)exit 32}' "$GENERATED/family-matrix.tsv"

rustc --edition 2024 --test -D warnings "$FIXTURE" -o "$TARGET/component-inspection-evaluation"
"$TARGET/component-inspection-evaluation"

for forbidden in 'trait Inspectable' 'InspectionEnvelope' 'InspectionRegistry' 'inspection_observer' 'component_inspection'; do
  if rg -n "$forbidden" "$ROOT/ratcore/src" "$ROOT/subwayrat/crates" "$ROOT/meteorite/crates" --glob '*.rs' >/dev/null; then
    echo "forbidden production inspection API/observer found: $forbidden" >&2
    exit 1
  fi
done
for forbidden in 'serde_json::Value' 'dyn Any' 'std::process' 'std::fs' 'std::net' 'tile_core' 'tile_protocol'; do
  if rg -n "$forbidden" "$ROOT/ratcore/src" --glob '*.rs' >/dev/null; then
    echo "forbidden Ratcore inspection dependency shape found: $forbidden" >&2
    exit 1
  fi
done

cat > "$TARGET/forbidden-candidate.txt" <<'EOF'
family=universal
properties=HashMap<String, serde_json::Value>
callback=execute_downstream
raw_terminal_output=secret
path=/home/user/private
observer=always-on
EOF
if ! rg -q 'HashMap<String|serde_json::Value|callback=|raw_terminal_output|/home/|always-on' "$TARGET/forbidden-candidate.txt"; then
  echo "forbidden candidate seed escaped privacy/reflection scan" >&2
  exit 1
fi

inventory_hash="$(sha256sum "$GENERATED/fact-inventory.tsv"|awk '{print $1}')"
alternatives_hash="$(sha256sum "$GENERATED/alternatives.tsv"|awk '{print $1}')"
family_hash="$(sha256sum "$GENERATED/family-matrix.tsv"|awk '{print $1}')"
fixture_hash="$(sha256sum "$FIXTURE"|awk '{print $1}')"
cat > "$TARGET/decision.txt" <<EOF
schema=component-inspection-evaluation-v1
decision=defer
current_owner=family-and-renderer-local-composition
public_inspector_api=none
idle_observer=none
maintained_gate=not-satisfied
revisit_trigger=two-families-two-maintained-adapters-named-consumer-and-30-duplicate-lines-each
inventory_sha256=$inventory_hash
alternatives_sha256=$alternatives_hash
family_matrix_sha256=$family_hash
private_fixture_sha256=$fixture_hash
claim=evaluation-only
EOF
cmp "$GENERATED/decision.txt" "$TARGET/decision.txt"

metadata="$(cargo metadata --locked --no-deps --format-version 1)"
if grep -q '"name":"component-inspection-evaluation"' <<<"$metadata"; then
  echo "private inspection evaluation entered workspace metadata" >&2
  exit 1
fi

echo "on-demand component inspection evaluation evidence passed: decision=defer"
