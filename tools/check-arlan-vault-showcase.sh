#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fail() { printf 'arlan-vault showcase error: %s\n' "$*" >&2; exit 65; }
"$ROOT/tools/check-arlan-vault-port-catalog.sh" >/dev/null
"$ROOT/tools/check-arlan-vault-batches.sh" >/dev/null
MATRIX="$ROOT/docs/generated/arlan-vault/showcase-matrix.tsv"
[[ -f "$MATRIX" ]] || fail 'showcase matrix missing'
[[ "$(tail -n +2 "$MATRIX" | wc -l)" -eq 117 ]] || fail 'showcase matrix must contain 39 fixtures x 3 target rows'
[[ "$(tail -n +2 "$MATRIX" | cut -f1 | sort | uniq -c | awk '$1 != 3 { bad++ } END { print bad + 0 }')" -eq 0 ]] || fail 'fixture target join is incomplete'
for target in native-terminal ratzilla-browser meteorite-browser; do
  [[ "$(tail -n +2 "$MATRIX" | awk -F '\t' -v target="$target" '$4 == target { count++ } END { print count + 0 }')" -eq 39 ]] || fail "target $target does not cover 39 fixtures"
done
rg -q 'same Ratatui buffer projection; not an independent graphics adapter' "$MATRIX" || fail 'Ratzilla authority note missing'
rg -q 'unsupported|semantic-only' "$MATRIX" || fail 'weaker evidence grades are not visible'
rg -q 'built_in_arlan_vault_fixtures|built_in_arlan_vault_parity_rows' "$ROOT/ratcore/src/catalog" || fail 'shared Vault showcase projections missing'
printf 'arlan-vault showcase validation: pass (39 fixtures, 117 target rows; no runtime promotion)\n'
