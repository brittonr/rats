#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

for command_name in cargo awk cmp rg sort; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "WASM library coverage requires $command_name" >&2
    exit 65
  }
done

PROFILES="docs/generated/host-portability-matrix/profiles.tsv"
REQUIREMENTS="docs/generated/host-portability-matrix/requirements.tsv"
CHECKED="docs/generated/wasm-library-coverage/profiles.tsv"
for required in "$PROFILES" "$REQUIREMENTS" "$CHECKED" docs/wasm-library-coverage.md; do
  [[ -f "$required" ]] || {
    echo "missing WASM library coverage artifact: $required" >&2
    exit 1
  }
done

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
cargo run --quiet -p ratcore --example host_portability_matrix -- profiles-tsv >"$scratch/all-profiles.tsv"
awk -F '\t' 'NR == 1 || $1 == "reusable-subwayrat" || $1 == "meteorite-components-wasm"' \
  "$scratch/all-profiles.tsv" >"$scratch/profiles.tsv"
if ! cmp -s "$CHECKED" "$scratch/profiles.tsv"; then
  echo "generated WASM library package or feature profile is stale" >&2
  diff -u "$CHECKED" "$scratch/profiles.tsv" >&2 || true
  exit 1
fi

subway_count="$(awk -F '\t' '$1 == "reusable-subwayrat" { count++ } END { print count + 0 }' "$CHECKED")"
meteorite_count="$(awk -F '\t' '$1 == "meteorite-components-wasm" { count++ } END { print count + 0 }' "$CHECKED")"
[[ "$subway_count" -eq 27 ]] || {
  echo "reusable Subwayrat WASM profile must contain all 27 generated packages; got $subway_count" >&2
  exit 1
}
[[ "$meteorite_count" -eq 13 ]] || {
  echo "Meteorite component WASM profile must contain all 13 generated reusable packages; got $meteorite_count" >&2
  exit 1
}
for profile in reusable-subwayrat meteorite-components-wasm; do
  awk -F '\t' -v profile="$profile" '
    NR > 1 && $1 == profile {
      if (seen[$3]++) exit 2
      if ($5 != "reusable-library" || $6 == "scope.native-unclaimed") exit 3
      if (last != "" && $3 <= last) exit 4
      last=$3
    }
    END { if (last == "") exit 5 }
  ' "$CHECKED" || {
    echo "malformed, duplicate, reordered, native-scoped, or empty profile: $profile" >&2
    exit 1
  }
  if ! awk -F '\t' -v profile="$profile" \
    'NR > 1 && $2 == profile && $3 == "wasm32-unknown-unknown" && $4 == "compile" { found=1 } END { exit !found }' \
    "$REQUIREMENTS"; then
    echo "missing exact WASM compile requirement for $profile" >&2
    exit 1
  fi
done

# Identity creation stays at the owning application edge. These reusable
# packages may store supplied UUID bytes but may not acquire randomness or a
# browser global, native terminal, process, filesystem, or retained generator.
if rg -n 'Uuid::new_v4|uuid::Uuid::new_v4|features[[:space:]]*=[[:space:]]*\[[^]]*"v4"|Fn(Mut|Once)?\([^)]*\)[[:space:]]*->[[:space:]]*(LayerId|DockNodeId)' \
  subwayrat/crates/rat-layers meteorite/crates/met-docking; then
  echo "ambient or retained identity generation entered reusable library state" >&2
  exit 1
fi
if rg -n 'web_sys::|ratzilla::|crossterm::|std::(fs|process|env)::|tokio::|spawn_local\(' \
  subwayrat/crates/rat-layers/src meteorite/crates/met-docking/src/flexible_layout/{node,tree,builder,operations}.rs; then
  echo "host or renderer mechanism entered reusable identity state" >&2
  exit 1
fi
for required_api in \
  'pub struct LayerCreation' 'pub struct LayerGeneration' \
  'pub struct SplitNodeCreation' 'pub struct LayoutGeneration'; do
  if ! rg -F --quiet "$required_api" subwayrat/crates/rat-layers/src meteorite/crates/met-docking/src; then
    echo "missing caller-owned identity API: $required_api" >&2
    exit 1
  fi
done

# The malformed policy and exact identity transitions are executable rather
# than inferred from successful cross-target compilation.
cargo test -p ratcore host_portability_core::matrix --lib
cargo test -p rat-layers
cargo test -p met-docking

mapfile -t subway_packages < <(awk -F '\t' '$1 == "reusable-subwayrat" { print $3 }' "$CHECKED")
mapfile -t meteorite_packages < <(awk -F '\t' '$1 == "meteorite-components-wasm" { print $3 }' "$CHECKED")
subway_args=()
meteorite_args=()
for package in "${subway_packages[@]}"; do subway_args+=( -p "$package" ); done
for package in "${meteorite_packages[@]}"; do meteorite_args+=( -p "$package" ); done
cargo check --locked --target wasm32-unknown-unknown "${subway_args[@]}"
cargo check --locked --target wasm32-unknown-unknown "${meteorite_args[@]}" \
  --features meteorite/web,met-overlay/web,met-widgets/web

printf 'WASM library coverage passed: target=wasm32-unknown-unknown subwayrat=%s meteorite=%s evidence=compile-only\n' \
  "$subway_count" "$meteorite_count"
