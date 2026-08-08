#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CRATE="$ROOT/subwayrat/crates/rat-glyph"
fail() { printf 'terminal-glyph boundary error: %s\n' "$*" >&2; exit 65; }
[[ -f "$CRATE/Cargo.toml" ]] || fail 'rat-glyph manifest is missing'
[[ -f "$CRATE/src/lib.rs" ]] || fail 'rat-glyph source is missing'
for table in spec-audit.tsv allocation-inventory.tsv compatibility-fixtures.tsv; do
  [[ -f "$ROOT/docs/generated/terminal-glyph/$table" ]] || fail "missing generated $table"
done
rg -n 'std::env|var\(|/dev/tty|OpenOptions|File::open|Command::new|ratcore|meteorite|tile|dioxus|ratatui' "$CRATE/src" && fail 'checked writer imports host or downstream authority'
rg -n 'write_all|stdout|stderr|terminal.*open|parse.*reply|OpenType.*parser' "$CRATE/src" && fail 'writer boundary contains forbidden convenience or parser behavior'
rg -q 'pub fn prepare_glyph_support' "$CRATE/src/lib.rs" || fail 'support preparation missing'
rg -q 'pub fn prepare_glyph_query' "$CRATE/src/lib.rs" || fail 'query preparation missing'
rg -q 'pub fn prepare_glyph_registration' "$CRATE/src/lib.rs" || fail 'registration preparation missing'
rg -q 'pub fn prepare_glyph_clear' "$CRATE/src/lib.rs" || fail 'clear preparation missing'
rg -q 'pub fn write_prepared_glyph_frames' "$CRATE/src/lib.rs" || fail 'explicit writer missing'
printf 'terminal-glyph boundary validation: pass\n'
