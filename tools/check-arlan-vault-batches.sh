#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fail() { printf 'arlan-vault batch error: %s\n' "$*" >&2; exit 65; }
"$ROOT/tools/check-arlan-vault-port-catalog.sh" >/dev/null
for doc in docs/arlan-vault-raster-fields.md docs/arlan-vault-material-effects.md docs/arlan-vault-interactive-components.md; do
  [[ -f "$ROOT/$doc" ]] || fail "missing $doc"
done
for slug in pixel-brushes datamosh dot-cut folder-embroidery badge-trail text-reveal lego-reveal word-stickers design-tiles image-sphere image-galaxy artefakt-ascii jackandai-pixelize pixel-scan minecraft-fire humandelta-tilefield kinetic-typography ransom-note; do
  rg -q "$slug" "$ROOT/docs/arlan-vault-raster-fields.md" || fail "raster documentation omits $slug"
done
for slug in glitch-word ai-lights siri-wave fade-motion chrome blur-glow blur-reveal gold-scar chroma-glow emboss sandbox midjourney; do
  rg -q "$slug" "$ROOT/docs/arlan-vault-material-effects.md" "$ROOT/docs/generated/arlan-vault/port-catalog.tsv" || fail "material catalog omits $slug"
done
for slug in liquid-ui squircle cursors typer color-depth ghosty-reveal dia-gradient vector-editor amo; do
  rg -q "$slug" "$ROOT/docs/arlan-vault-interactive-components.md" "$ROOT/docs/generated/arlan-vault/port-catalog.tsv" || fail "interactive catalog omits $slug"
done
rg -q 'pub enum RasterEffect' "$ROOT/ratcore/src/vault/raster.rs" || fail 'raster semantic model missing'
rg -q 'pub enum RasterPortRequest' "$ROOT/ratcore/src/vault/ports.rs" || fail 'raster effect-specific requests missing'
rg -q 'project_raster_ports' "$ROOT/ratcore/src/vault/raster.rs" || fail 'raster projection export missing'
rg -q 'pub enum MaterialEffect' "$ROOT/ratcore/src/vault/material.rs" || fail 'material semantic model missing'
rg -q 'pub enum MaterialPortRequest' "$ROOT/ratcore/src/vault/material_ports.rs" || fail 'material effect-specific requests missing'
rg -q 'project_material_ports' "$ROOT/ratcore/src/vault/material.rs" || fail 'material projection export missing'
rg -q 'pub enum InteractiveEffect' "$ROOT/ratcore/src/vault/interactive.rs" || fail 'interactive semantic model missing'
rg -q 'pub enum InteractivePortRequest' "$ROOT/ratcore/src/vault/interactive_ports.rs" || fail 'interactive effect-specific requests missing'
rg -q 'project_interactive_ports' "$ROOT/ratcore/src/vault/interactive.rs" || fail 'interactive projection export missing'
[[ -f "$ROOT/subwayrat/crates/rat-showcase/src/arlan_vault.rs" ]] || fail 'Subwayrat Vault adapter missing'
[[ -f "$ROOT/meteorite/crates/met-showcase/src/arlan_vault.rs" ]] || fail 'Meteorite Vault adapter missing'
if rg -n 'std::env|SystemTime|thread_rng|rand::|reqwest|dioxus|ratatui|web_sys|wasm_bindgen' "$ROOT/ratcore/src/vault"; then
  fail 'host or renderer authority entered Ratcore Vault semantics'
fi
printf 'arlan-vault batch contract validation: pass (18 raster, 12 material, 9 interactive; semantic grades remain explicit)\n'
