#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/downstream-authority-compat}"
SOURCE="${TILE_SOURCE:-}"
PINNED_REVISION="62df72ca1ebbb33d96ca3c2714efed15054afe99"
RECEIPT="$ROOT/docs/generated/downstream-authority/tile-compatibility.txt"
mkdir -p "$TARGET"

if [[ -z "$SOURCE" || ! -d "$SOURCE/.git" ]]; then
  echo "TILE_SOURCE must explicitly name a Tile Git checkout" >&2
  exit 1
fi
SOURCE="$(cd "$SOURCE" >/dev/null && pwd -P)"
actual_revision="$(git -C "$SOURCE" rev-parse HEAD)"
if [[ "$actual_revision" != "$PINNED_REVISION" ]]; then
  echo "Tile revision mismatch: expected $PINNED_REVISION, found $actual_revision" >&2
  exit 1
fi
before_status="$(git -C "$SOURCE" status --porcelain --untracked-files=all)"
if [[ -n "$before_status" ]]; then
  echo "Tile compatibility source must be clean" >&2
  exit 1
fi
tile_tui_manifest="$SOURCE/crates/tile-tui/Cargo.toml"
for rats_crate in rat-chrome rat-keymap rat-leaderkey rat-scrolltile rat-widgets; do
  if ! grep -Eq "^${rats_crate}[[:space:]]*=[[:space:]]*\\{[[:space:]]*path[[:space:]]*=" "$tile_tui_manifest"; then
    echo "pinned tile-tui Rats dependency inventory is missing $rats_crate" >&2
    exit 1
  fi
done
if [[ "$(grep -Ec '^rat-[[:alnum:]-]+[[:space:]]*=[[:space:]]*\{[[:space:]]*path[[:space:]]*=' "$tile_tui_manifest")" -ne 5 ]]; then
  echo "pinned tile-tui direct Rats dependency inventory drifted" >&2
  exit 1
fi
expected_rats="$(cd "$SOURCE/.." >/dev/null && pwd -P)/rats"
if [[ ! -d "$expected_rats" || "$(cd "$expected_rats" >/dev/null && pwd -P)" != "$ROOT" ]]; then
  echo "pinned tile-tui path dependencies do not resolve to this Rats checkout" >&2
  exit 1
fi

log="$TARGET/tile-tui-check.log"
set +e
(
  cd "$SOURCE"
  CARGO_TARGET_DIR="$TARGET/tile-target" cargo check --locked -p tile-tui
) >"$log" 2>&1
status=$?
set -e
after_revision="$(git -C "$SOURCE" rev-parse HEAD)"
after_status="$(git -C "$SOURCE" status --porcelain --untracked-files=all)"
if [[ "$after_revision" != "$actual_revision" || "$after_status" != "$before_status" ]]; then
  echo "Tile compatibility check mutated its source checkout" >&2
  exit 1
fi
if [[ $status -ne 0 ]]; then
  tail -100 "$log" >&2
  echo "pinned Tile source compatibility compile failed without mutating source" >&2
  exit "$status"
fi

manifest_hash="$(sha256sum "$tile_tui_manifest" | awk '{print $1}')"
cat > "$TARGET/tile-compatibility.txt" <<EOF
schema=downstream-source-compatibility-v1
downstream=tile
downstream_revision=$PINNED_REVISION
package=tile-tui
command=cargo check --locked -p tile-tui
manifest_sha256=$manifest_hash
source_clean_before=true
source_clean_after=true
source_mutated=false
result=pass
claim=source-compatibility-only
not_evidence=runtime,semantics,authority,accessibility,security,release,product-support,other-revisions
EOF
cmp "$RECEIPT" "$TARGET/tile-compatibility.txt"

echo "pinned clean Tile tile-tui source compatibility passed (non-promoting)"
