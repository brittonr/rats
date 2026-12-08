#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

for command_name in cargo jq rg cmp rustfmt; do
  if ! command -v "$command_name" >/dev/null 2>&1; then
    echo "backend-neutral input check requires $command_name" >&2
    exit 65
  fi
done

for required in \
  docs/backend-neutral-input.md \
  docs/generated/backend-neutral-input/inventory.tsv \
  docs/generated/backend-neutral-input/inventory.md \
  tools/render-backend-neutral-input-inventory.sh; do
  if [[ ! -f "$required" ]]; then
    echo "backend-neutral input boundary missing checked file: $required" >&2
    exit 1
  fi
done

scratch="$(mktemp -d)"
metadata="$(mktemp)"
trap 'rm -rf "$scratch" "$metadata"' EXIT
bash tools/render-backend-neutral-input-inventory.sh "$scratch"
for generated in inventory.tsv inventory.md; do
  if ! cmp -s "docs/generated/backend-neutral-input/$generated" "$scratch/$generated"; then
    echo "stale backend-neutral input inventory: $generated" >&2
    diff -u "docs/generated/backend-neutral-input/$generated" "$scratch/$generated" >&2 || true
    exit 1
  fi
done

cargo metadata --locked --format-version 1 >"$metadata"
for package in rat-keymap rat-tree rat-leaderkey; do
  if ! jq -e --arg package "$package" '
    .packages[]
    | select(.name == $package)
    | all(.dependencies[]; .name != "crossterm")
  ' "$metadata" >/dev/null; then
    echo "$package has a direct Crossterm dependency" >&2
    exit 1
  fi
  if cargo tree --locked -p "$package" -e features --target wasm32-unknown-unknown \
    | rg -i 'crossterm'; then
    echo "$package transitively enables Crossterm in its portable WASM graph" >&2
    exit 1
  fi
done
if ! jq -e '
  .packages[]
  | select(.name == "rat-keymap")
  | ([.dependencies[].name] | sort) == ["ratcore"]
' "$metadata" >/dev/null; then
  echo "rat-keymap must depend only on Ratcore" >&2
  exit 1
fi

retired_authority_paths=(
  ratcore/src
  subwayrat/crates
  meteorite/crates
  iced/crates
  crates/rats-verify
)
retired_descriptor_authority_present() {
  rg -n 'ActionShortcut|binding_catalog_from_registry_defaults|with_shortcut[[:space:]]*\(' \
    "$@"
}
if retired_descriptor_authority_present "${retired_authority_paths[@]}"; then
  echo "retired descriptor shortcut authority was reintroduced" >&2
  exit 1
fi
descriptor_shortcut_field_present() {
  rg -n 'pub[[:space:]]+shortcut:[[:space:]]*Option' "$@"
}
if descriptor_shortcut_field_present ratcore/src/action; then
  echo "retired ActionDescriptor shortcut field was reintroduced" >&2
  exit 1
fi

# Checked negative probe: the same rail must reject a planted reintroduction.
probe="$scratch/descriptor-shortcut-probe"
mkdir -p "$probe"
printf 'pub struct Probe {\n    pub shortcut: Option<String>,\n}\n' >"$probe/probe.rs"
printf 'pub struct ActionShortcut;\n' >>"$probe/probe.rs"
if ! descriptor_shortcut_field_present "$probe" >/dev/null; then
  echo "negative probe: reintroduced descriptor shortcut field was not detected" >&2
  exit 1
fi
if ! retired_descriptor_authority_present "$probe" >/dev/null; then
  echo "negative probe: reintroduced ActionShortcut authority was not detected" >&2
  exit 1
fi
echo "negative probe: descriptor shortcut field and ActionShortcut authority are rejected"

reusable_paths=(
  subwayrat/crates/rat-keymap/src
  subwayrat/crates/rat-tree/src
  subwayrat/crates/rat-leaderkey/src
)
if rg -n '(^|[^[:alnum:]_])(ratatui::)?crossterm::|ratatui::crossterm|KeyEvent|KeyCode|KeyModifiers' \
  "${reusable_paths[@]}"; then
  echo "reusable input source contains a concrete terminal event identity" >&2
  exit 1
fi
if rg -n '#\[cfg\([^]]*target_(os|family)|cfg!\([^)]*target_(os|family)|std::env::|option_env!|TERM|keyboard[_-]layout|Box<dyn Fn|Arc<dyn Fn|Rc<dyn Fn' \
  "${reusable_paths[@]}"; then
  echo "reusable input source contains OS/environment policy or callback authority" >&2
  exit 1
fi
if rg -n '(^|[[:space:]])(pub[[:space:]]+)?(enum|struct)[[:space:]]+(Portable|Neutral|BackendNeutral)?(KeyCode|KeyEvent|KeyModifiers)' \
  "${reusable_paths[@]}"; then
  echo "reusable input source defines a duplicate backend-neutral key vocabulary" >&2
  exit 1
fi

for expected in \
  'normalize_renderer_key_input' \
  'ReleaseExcluded' \
  'RepeatExcluded' \
  'UnsupportedModifier'; do
  if ! rg -q "$expected" subwayrat/crates/rat-showcase/src/terminal/input.rs; then
    echo "Crossterm adapter is missing typed boundary: $expected" >&2
    exit 1
  fi
done
for expected in \
  'normalize_ratzilla_key_input' \
  'CompositionExcluded' \
  'RepeatExcluded'; do
  if ! rg -q "$expected" ratcore/src/subwayrat_web/events; then
    echo "Ratzilla adapter is missing typed boundary: $expected" >&2
    exit 1
  fi
done
for expected in \
  'normalize_renderer_key_input' \
  'composing' \
  'repeat' \
  'location'; do
  if ! rg -q "$expected" meteorite/crates/met-widgets/src/key_sequence.rs; then
    echo "Meteorite adapter is missing typed fact: $expected" >&2
    exit 1
  fi
done
for expected in \
  'normalize_renderer_key_input' \
  'IcedKeyInput' \
  'location'; do
  if ! rg -q "$expected" iced/crates/iced-widgets/src/input.rs; then
    echo "Iced adapter is missing typed fact: $expected" >&2
    exit 1
  fi
done

for marker in \
  'universal keyboard layouts' \
  'Map::resolve(mode, &LogicalKeystroke)' \
  'Control+s' \
  'Meta+s' \
  'Iced adapter'; do
  if ! rg -Fq "$marker" docs/backend-neutral-input.md; then
    echo "backend-neutral input documentation is missing marker: $marker" >&2
    exit 1
  fi
done

rustfmt --edition 2024 --check \
  ratcore/src/action/key_sequence/adapters.rs \
  ratcore/src/subwayrat_web/events.rs \
  subwayrat/crates/rat-keymap/src/lib.rs \
  subwayrat/crates/rat-keymap/src/combo.rs \
  subwayrat/crates/rat-keymap/src/keymap.rs \
  subwayrat/crates/rat-keymap/src/keymap/tests.rs \
  subwayrat/crates/rat-tree/src/lib.rs \
  subwayrat/crates/rat-tree/src/keymap.rs \
  subwayrat/crates/rat-leaderkey/src/lib.rs \
  subwayrat/crates/rat-leaderkey/src/state.rs \
  subwayrat/crates/rat-leaderkey/src/types.rs \
  subwayrat/crates/rat-showcase/src/application.rs \
  subwayrat/crates/rat-showcase/src/terminal/input.rs \
  meteorite/crates/met-widgets/src/key_sequence.rs

cargo test -p rat-keymap
cargo test -p rat-tree
cargo test -p rat-leaderkey
cargo test -p ratcore binding_core --lib
cargo test -p ratcore sr_core::events --lib
cargo test -p met-widgets key_sequence::tests
cargo test -p iced-widgets input::tests
cargo test -p rat-showcase

cargo clippy --locked -p rat-keymap -p rat-tree -p rat-leaderkey --no-deps -- -D warnings
bash ratcore/check-renderer-target-policy.sh
cargo run --quiet --package rats-xtask -- check host-portability

echo "backend-neutral logical keymap, widget, adapter, dependency, and inventory boundaries passed"
