#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REF="$ROOT/references/arlan-vault"
OUT="$ROOT/docs/generated/arlan-vault"
MANIFEST="$REF/manifest.json"
CATALOG="$OUT/port-catalog.tsv"
SOURCES="$OUT/source-adoption.tsv"
EVIDENCE="$OUT/evidence.tsv"

fail() { printf 'arlan-vault catalog error: %s\n' "$*" >&2; exit 65; }
require_file() { [[ -f "$1" ]] || fail "missing $1"; }
require_command() { command -v "$1" >/dev/null 2>&1 || fail "missing prerequisite $1"; }

require_command jq
require_command sha256sum
require_file "$MANIFEST"
require_file "$REF/CHECKSUMS.sha256"
require_file "$CATALOG"
require_file "$SOURCES"
require_file "$EVIDENCE"

[[ "$(jq -r '.schema_version' "$MANIFEST")" == 1 ]] || fail "unsupported manifest schema"
[[ "$(jq -r '.entry_count' "$MANIFEST")" == 39 ]] || fail "manifest entry count is not 39"
[[ "$(jq -r '.detail_count' "$MANIFEST")" == 16 ]] || fail "manifest detail count is not 16"
[[ "$(jq -r '.license' "$MANIFEST")" == 'MIT (as stated by upstream)' ]] || fail "license indication drifted"
[[ "$(jq -r '.referenced_assets_not_vendored | length' "$MANIFEST")" == 20 ]] || fail "asset inventory is not the reviewed 20 URLs"

( cd "$REF" && sha256sum --quiet -c CHECKSUMS.sha256 ) || fail "reference checksum mismatch"
[[ "$(find "$REF/entries" -mindepth 1 -maxdepth 1 -type d | wc -l)" -eq 39 ]] || fail "entry directory count drifted"
[[ "$(find "$REF/entries" -path '*/source/*' -type f | wc -l)" -eq 125 ]] || fail "source file count drifted"
[[ "$(jq '[.entries[].extracted_source_files | length] | add' "$MANIFEST")" -eq 125 ]] || fail "manifest source count drifted"

expected="$(mktemp)"
actual="$(mktemp)"
trap 'rm -f "$expected" "$actual"' EXIT
jq -r '.entries[].extracted_source_files[]' "$MANIFEST" | sort > "$expected"
find "$REF/entries" -path '*/source/*' -type f -printf '%P\n' | sed 's#^[^/]*/source/##' | sort > "$actual"
# Compare entry-qualified paths; the source path alone is not unique across entries.
jq -r '.entries[] | .slug as $slug | .extracted_source_files[] | "\($slug)\t\(.)"' "$MANIFEST" | sort > "$expected"
find "$REF/entries" -path '*/source/*' -type f -printf '%P\n' | sed -E 's#^([^/]+)/source/(.*)$#\1\t\2#' | sort > "$actual"
diff -u "$expected" "$actual" >/dev/null || fail "manifest/source path roster drifted"

header=$'id\tslug\tbatch\tsource_paths\tinputs\tstate\ttime_and_seed\tpointer_intents\tresources\tcapabilities\treduced_motion\tterminal_degradation\tevidence_target\towner'
[[ "$(head -n1 "$CATALOG")" == "$header" ]] || fail "catalog header drifted"
[[ "$(tail -n +2 "$CATALOG" | wc -l)" -eq 39 ]] || fail "catalog must contain 39 rows"
[[ "$(tail -n +2 "$CATALOG" | cut -f1 | sort | uniq -d | wc -l)" -eq 0 ]] || fail "catalog contains duplicate IDs"
for batch in raster-fields material-effects interactive-components; do
  count="$(tail -n +2 "$CATALOG" | awk -F '\t' -v batch="$batch" '$3 == batch { count++ } END { print count + 0 }')"
  case "$batch" in
    raster-fields) expected_count=18;;
    material-effects) expected_count=12;;
    interactive-components) expected_count=9;;
  esac
  [[ "$count" -eq "$expected_count" ]] || fail "$batch contains $count rows, expected $expected_count"
done

while IFS=$'\t' read -r id slug batch paths inputs state time_seed pointer resources capabilities motion degradation evidence owner; do
  [[ "$id" == vault.* && "$slug" != '' && "$batch" != '' ]] || fail "malformed catalog row $id"
  [[ "$paths" != *' '* ]] || fail "source paths contain unbounded text for $id"
  for source_path in ${paths//;/ }; do
    [[ -f "$REF/entries/$slug/source/$source_path" ]] || fail "missing source mapping $slug/$source_path"
  done
  for value in "$inputs" "$state" "$time_seed" "$pointer" "$resources" "$capabilities" "$motion" "$degradation" "$evidence" "$owner"; do
    [[ "$value" != '' ]] || fail "empty contract field for $id"
  done
done < <(tail -n +2 "$CATALOG")

source_header=$'slug\tsource_path\tsha256\tupstream_url\ttarget_disposition\tadaptation_class\tnotice_disposition\tasset_rights'
[[ "$(head -n1 "$SOURCES")" == "$source_header" ]] || fail "source adoption header drifted"
[[ "$(tail -n +2 "$SOURCES" | wc -l)" -eq 125 ]] || fail "source adoption table must contain 125 rows"
[[ "$(tail -n +2 "$SOURCES" | cut -f1,2 | sort | uniq -d | wc -l)" -eq 0 ]] || fail "source adoption table contains duplicate paths"
while IFS=$'\t' read -r slug source_path checksum upstream target adaptation notice rights; do
  file="$REF/entries/$slug/source/$source_path"
  [[ -f "$file" ]] || fail "source adoption references missing $slug/$source_path"
  [[ "$(sha256sum "$file" | awk '{print $1}')" == "$checksum" ]] || fail "source adoption checksum drift for $slug/$source_path"
  [[ "$adaptation" == concept || "$adaptation" == translated || "$adaptation" == substantial-copy || "$adaptation" == not-used ]] || fail "unknown adaptation class $adaptation"
  [[ "$notice" != '' && "$rights" == separate-asset-rights ]] || fail "source/asset rights are conflated for $slug/$source_path"
done < <(tail -n +2 "$SOURCES")

[[ "$(head -n1 "$EVIDENCE")" == $'fixture_id\tslug\tbatch\tsemantic\tsubwayrat\tratzilla\tmeteorite\treduced_motion\taccessibility\tresource_status\tnext_action' ]] || fail "evidence header drifted"
[[ "$(tail -n +2 "$EVIDENCE" | wc -l)" -eq 39 ]] || fail "evidence table must contain 39 rows"
if rg -n -i 'generic scene|property bag|arbitrary.*command|renderer handle|filesystem|media handle' "$CATALOG"; then
  fail "renderer authority or generic scene language entered the shared catalog"
fi

printf 'arlan-vault catalog validation: pass (39 ports, 125 sources, 20 separate assets; batch=18/12/9)\n'
