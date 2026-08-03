#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
PILOT="$ROOT/tools/application-persistence-pilot"
GENERATED="$ROOT/docs/generated/application-persistence"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/application-persistence}"
mkdir -p "$TARGET"

awk -F '\t' 'NR==1{if(NF!=6)exit 10;next} NF!=6||$1==""||$2==""||$3==""||$4==""||$5==""||$6==""||seen[$1]++{exit 11} {classes[$2]++} END{if(NR<21||classes["durable"]<4||classes["transient"]<4||classes["sensitive"]<2||classes["externally authoritative"]<3)exit 12}' "$GENERATED/state-inventory.tsv"
awk -F '\t' 'NR==1{if(NF!=5)exit 20;next} NF!=5||$1==""||$2==""||$3==""||$4==""||$5==""||seen[$1]++{exit 21} END{if(NR<12)exit 22}' "$GENERATED/source-audit.tsv"
awk -F '\t' 'NR==1{if(NF!=5)exit 30;next} NF!=5||$1==""||$2==""||$3==""||$4==""||$5==""||seen[$1]++{exit 31} END{if(NR<22)exit 32}' "$GENERATED/corpus.tsv"
awk -F '\t' 'NR==1{if(NF!=6)exit 40;next} NF!=6||$1==""||$2==""||$3==""||$4==""||$5==""||$6==""||seen[$1]++{exit 41} END{if(NR<10)exit 42}' "$GENERATED/authority-matrix.tsv"

grep -q 'rev = "9cabc9cb03a77e2de973351cf2bb454ea6d62dd4"' "$PILOT/Cargo.toml"
grep -q 'default-features = false, features = \["redb"\]' "$PILOT/Cargo.toml"
grep -A3 'name = "amethystate"' "$PILOT/Cargo.lock" | grep -q 'version = "0.9.3"'
grep -A3 'name = "amethystate"' "$PILOT/Cargo.lock" | grep -q '#9cabc9cb03a77e2de973351cf2bb454ea6d62dd4'
grep -A3 'name = "redb"' "$PILOT/Cargo.lock" | grep -q 'version = "4.1.0"'
grep -A3 'name = "amethystate-dioxus"' "$PILOT/Cargo.lock" | grep -q 'version = "0.7.0"'
grep -A3 'name = "dioxus"' "$PILOT/Cargo.lock" | grep -q 'version = "0.7.10"'

root_metadata="$(cargo metadata --locked --no-deps --format-version 1)"
if grep -q 'amethystate' <<<"$root_metadata"; then
  echo 'Amethystate leaked into root workspace metadata' >&2
  exit 1
fi
if rg -n 'amethystate|web_sys::.*[Ss]torage|local_storage' "$ROOT/ratcore" --glob '*.rs' --glob '*.toml'; then
  echo 'storage dependency leaked into Ratcore' >&2
  exit 1
fi
if rg -n 'amethystate' "$ROOT/subwayrat/crates" "$ROOT/meteorite/crates" "$ROOT/iced/crates" --glob '*.rs' --glob '*.toml'; then
  echo 'private native adapter leaked into reusable/runtime package' >&2
  exit 1
fi
if rg -n 'Tile(Resource|Buffer|View|Command)|tile[_-](core|protocol)|process_id.*Serialize|authorization.*Serialize' "$PILOT/src"; then
  echo 'external authority entered durable DTO source' >&2
  exit 1
fi

cargo fmt --manifest-path "$PILOT/Cargo.toml" -- --check
cargo test --locked --manifest-path "$PILOT/Cargo.toml"
cargo clippy --locked --manifest-path "$PILOT/Cargo.toml" --all-targets -- -D warnings

store_dir="$(mktemp -d "$TARGET/store.XXXXXX")"
trap 'rm -rf "$store_dir"' EXIT
cargo run --quiet --locked --manifest-path "$PILOT/Cargo.toml" -- --store "$store_dir/reset.redb" --reset
[[ -s "$store_dir/reset.redb" ]]

inventory_hash="$(sha256sum "$GENERATED/state-inventory.tsv"|awk '{print $1}')"
audit_hash="$(sha256sum "$GENERATED/source-audit.tsv"|awk '{print $1}')"
corpus_hash="$(sha256sum "$GENERATED/corpus.tsv"|awk '{print $1}')"
authority_hash="$(sha256sum "$GENERATED/authority-matrix.tsv"|awk '{print $1}')"
source_hash="$(cd "$ROOT" && find tools/application-persistence-pilot/src -type f -name '*.rs' -print0|sort -z|xargs -0 sha256sum|sha256sum|awk '{print $1}')"
hook_hash="$(sha256sum "$ROOT/meteorite/crates/met-hooks/src/use/local/storage.rs"|awk '{print $1}')"
cat > "$TARGET/receipt.txt" <<EOF
schema=application-persistence-pilot-v1
decision=retain-private-revise-before-public-adoption
amethystate_revision=9cabc9cb03a77e2de973351cf2bb454ea6d62dd4
amethystate_version=0.9.3
amethystate_features=redb
native_schema=rats.application-persistence/v2
browser=target-gated-localStorage-with-explicit-status
inventory_sha256=$inventory_hash
source_audit_sha256=$audit_hash
corpus_sha256=$corpus_hash
authority_matrix_sha256=$authority_hash
native_source_sha256=$source_hash
browser_hook_sha256=$hook_hash
claim=private-native-contract-and-browser-compile-simulation-only
EOF
cmp "$GENERATED/receipt.txt" "$TARGET/receipt.txt"
echo 'versioned application persistence native, browser, migration, and authority boundaries passed'
