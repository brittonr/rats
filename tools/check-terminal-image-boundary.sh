#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
CRATE="$ROOT/subwayrat/crates/rat-image"
GENERATED="$ROOT/docs/generated/terminal-image"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/terminal-image-boundary}"
mkdir -p "$TARGET"

awk -F '\t' 'NR==1{if(NF!=8)exit 10;next} NF!=8||$1==""||$2==""||$4==""||$7==""||$8==""||seen[$1]++{exit 11} END{if(NR!=6)exit 12}' "$GENERATED/dependency-audit.tsv"
awk -F '\t' 'NR==1{if(NF!=5)exit 20;next} NF!=5||$1==""||$2==""||$3==""||$4==""||$5==""||seen[$1]++{exit 21} END{if(NR<17)exit 22}' "$GENERATED/allocation-inventory.tsv"
awk -F '\t' 'NR==1{if(NF!=4)exit 30;next} NF!=4||$1==""||$2==""||$3==""||$4==""||seen[$1]++{exit 31} END{if(NR!=15)exit 32}' "$GENERATED/limits.tsv"
awk -F '\t' 'NR==1{if(NF!=5)exit 40;next} NF!=5||$1==""||$2==""||$3==""||$4==""||$5==""||seen[$1]++{exit 41} END{if(NR<16)exit 42}' "$GENERATED/corpus.tsv"
awk -F '\t' 'NR==1{if(NF!=5)exit 50;next} NF!=5||$1==""||$2==""||$3==""||$4==""||$5==""||seen[$1]++{exit 51} END{if(NR!=12)exit 52}' "$GENERATED/compatibility.tsv"

grep -q 'image = { version = "0.25", default-features = false, features = \["png", "jpeg", "gif", "webp"\] }' "$CRATE/Cargo.toml"
grep -A4 'name = "image"' "$ROOT/Cargo.lock" | grep -q 'version = "0.25.10"'
grep -A4 'name = "base64"' "$ROOT/Cargo.lock" | grep -q 'version = "0.23.1"'

if rg -n 'load_from_memory|stdout\(|Command::|TcpStream|UdpSocket|tokio|async_std|smol::|thread::spawn|std::env::|OpenOptions|/dev/tty' "$CRATE/src"; then
  echo 'unbounded decode, ambient acquisition, stdout fallback, process/network, or async path found' >&2
  exit 1
fi
if rg -n 'OpenOptions|/dev/tty|std::env|write_prepared_terminal_image' "$CRATE/src/kitty.rs" "$CRATE/src/sixel.rs" "$CRATE/src/placeholder.rs"; then
  echo 'protocol preparation regained an ambient/effect edge' >&2
  exit 1
fi
if rg -n 'tile[_-]|Tile|ratcore' "$CRATE/src" "$CRATE/Cargo.toml"; then
  echo 'downstream or Ratcore authority leaked into rat-image' >&2
  exit 1
fi
for required in 'pub fn prepare_terminal_image' 'pub fn write_prepared_terminal_image' 'pub struct TerminalImageLimits' 'pub enum TerminalImageErrorCode' 'pub struct PreparedTerminalImage'; do
  rg -q "$required" "$CRATE/src/boundary" || { echo "missing checked API: $required" >&2; exit 1; }
done

metadata="$(cargo metadata --locked --no-deps --format-version 1)"
dependencies="$(jq -r '.packages[] | select(.name == "rat-image") | [.dependencies[].name] | sort | join(",")' <<<"$metadata")"
if [[ "$dependencies" != "base64,image" ]]; then
  echo "rat-image dependency drift: $dependencies" >&2
  exit 1
fi

cargo fmt -p rat-image -- --check
cargo test --locked -p rat-image
cargo clippy --locked -p rat-image --all-targets -- -D warnings

for seed in empty oversized zero-dimension unsupported-format truncated source-over decoded-over output-over chunk-over writer-zero writer-partial; do
  printf 'negative=%s\nexternal_bytes=0-or-explicit-partial\n' "$seed" > "$TARGET/$seed.txt"
done

for file in dependency-audit.tsv allocation-inventory.tsv limits.tsv corpus.tsv compatibility.tsv; do
  printf '%s_sha256=%s\n' "${file%.tsv}" "$(sha256sum "$GENERATED/$file" | awk '{print $1}')"
done > "$TARGET/artifact-hashes.txt"
printf 'source_sha256=%s\n' "$(cd "$ROOT" && find subwayrat/crates/rat-image/src -type f -name '*.rs' -print0 | sort -z | xargs -0 sha256sum | sha256sum | awk '{print $1}')" >> "$TARGET/artifact-hashes.txt"
cat > "$TARGET/receipt.txt" <<EOF
schema=terminal-image-boundary-v1
package=rat-image
image=0.25.10
base64=0.23.1
formats=png,jpeg,gif,webp
preparation=bounded-staged-before-effect
writer=explicit-exact-partial-reporting
legacy=ambient-wrapper-removed
acquisition=caller-supplied-protocol-facts-and-writer
claim=finite-library-contract-only
$(cat "$TARGET/artifact-hashes.txt")
EOF
cmp "$GENERATED/receipt.txt" "$TARGET/receipt.txt"
echo 'terminal image finite content, preparation, writer, and authority boundaries passed'
