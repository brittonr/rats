#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/downstream-authority}"
INVENTORY="$ROOT/docs/generated/downstream-authority/tile-inventory.tsv"
MATRIX="$ROOT/docs/generated/downstream-authority/authority-matrix.tsv"
EXAMPLES="$ROOT/tools/downstream-authority-examples.rs"
RECEIPT="$ROOT/docs/generated/downstream-authority/contract-receipt.txt"
COMPATIBILITY_BLOCKER="$ROOT/docs/generated/downstream-authority/tile-compatibility-blocker.txt"
PINNED_TILE_REVISION="62df72ca1ebbb33d96ca3c2714efed15054afe99"
mkdir -p "$TARGET"

# Folio owns EPUB parsing, text layout, narration, library persistence, and
# Android lifecycle. Ratcore and iced-widgets receive values and return
# projections; neither may name or depend on a Folio crate.
scan_folio_authority() {
  local path="$1"
  rg -n --glob 'Cargo.toml' --glob '*.rs' \
    '(^|[^[:alnum:]_])(folio_engine|folio_reader|folio-engine|folio-reader)([^[:alnum:]_]|$)' \
    "$path"
}

# report_folio_authority PATH: prints one diagnostic per offending file and
# downstream type. Returns 1 when any match exists.
report_folio_authority() {
  local path="$1" matches status=0 line file type
  matches="$(scan_folio_authority "$path" || true)"
  [[ -z "$matches" ]] && return 0
  while IFS= read -r line; do
    file="${line%%:*}"
    type="$(sed -nE 's/.*((folio_engine|folio_reader)::[A-Za-z0-9_:]+|folio-(engine|reader)).*/\1/p' <<<"$line" | head -1)"
    echo "downstream Folio authority violation: $file: downstream type ${type:-folio}" >&2
    status=1
  done <<<"$matches"
  return "$status"
}

validate_inventory() {
  local file="$1"
  awk -F '\t' '
    NR == 1 {
      if ($0 != "fact\towner\tevidence\tclassification") exit 10
      next
    }
    NF != 4 || $1 == "" || $2 == "" || $3 == "" || $4 == "" { exit 11 }
    { rows += 1; facts[$1] += 1 }
    END {
      if (rows < 20) exit 12
      if (facts["source-revision"] != 1) exit 13
      if (facts["direct-rats-dependency.rat-chrome"] != 1) exit 14
      if (facts["direct-rats-dependency.rat-keymap"] != 1) exit 15
      if (facts["direct-rats-dependency.rat-leaderkey"] != 1) exit 16
      if (facts["direct-rats-dependency.rat-scrolltile"] != 1) exit 17
      if (facts["direct-rats-dependency.rat-widgets"] != 1) exit 18
    }
  ' "$file"
}

validate_matrix() {
  local file="$1"
  awk -F '\t' '
    NR == 1 {
      if ($0 != "domain\tdeployment\tcanonical_writer\tfinal_validator_effect_owner\tallowed_inbound\tallowed_outbound\tfrontend_local_scope\tforbidden_dual_authority") exit 20
      next
    }
    NF != 8 { exit 21 }
    $1 == "" || seen[$1]++ { exit 22 }
    $3 !~ /^(ratcore|renderer-adapter|application-shell|external-service)$/ { exit 23 }
    $4 !~ /^(renderer-adapter|application-shell|external-service)$/ { exit 24 }
    $5 == "" || $6 == "" || $7 == "" || $8 == "" { exit 25 }
    $2 == "externally-authoritative" && $3 != "external-service" { exit 26 }
    { rows += 1 }
    END { if (rows < 14) exit 27 }
  ' "$file"
}

scan_forbidden_source() {
  local path="$1"
  if rg -n --glob 'Cargo.toml' --glob '*.rs' \
    '(^|[^[:alnum:]_])(tile-core|tile-protocol|tile-daemon|tile-tui)([^[:alnum:]_]|$)|\.\./tile|TILE_SOURCE|use[[:space:]]+tile_(core|protocol|daemon)|extern[[:space:]]+crate[[:space:]]+tile_' \
    "$path" >/dev/null; then
    return 1
  fi
}

validate_inventory "$INVENTORY"
validate_matrix "$MATRIX"
rg -q "$PINNED_TILE_REVISION" "$INVENTORY" "$ROOT/docs/downstream-application-authority.md"
rg -q '^result=blocked$' "$COMPATIBILITY_BLOCKER"
rg -q '^claim=no source compatibility evidence$' "$COMPATIBILITY_BLOCKER"
rg -q "^downstream_revision=$PINNED_TILE_REVISION$" "$COMPATIBILITY_BLOCKER"

rustc --edition 2024 --test "$EXAMPLES" -o "$TARGET/downstream-authority-examples"
"$TARGET/downstream-authority-examples"

cat > "$TARGET/identity-domain-mismatch.rs" <<'RS'
struct ComponentRowId(u64);
struct DownstreamViewId(u64);
fn main() {
    let component = ComponentRowId(11);
    let _downstream: DownstreamViewId = component;
}
RS
if rustc --edition 2024 "$TARGET/identity-domain-mismatch.rs" -o "$TARGET/identity-domain-mismatch" \
  >"$TARGET/identity-domain-mismatch.log" 2>&1; then
  echo "nominal downstream identity mismatch unexpectedly compiled" >&2
  exit 1
fi

metadata="$(cargo metadata --locked --no-deps --format-version 1)"
if grep -Eq '"name":"tile-(core|protocol|daemon|tui)"|/tile/crates/tile-' <<<"$metadata"; then
  echo "downstream Tile package entered Rats workspace metadata" >&2
  exit 1
fi
for reusable_path in \
  "$ROOT/ratcore" \
  "$ROOT/subwayrat/crates" \
  "$ROOT/meteorite/crates" \
  "$ROOT/iced/crates"; do
  scan_forbidden_source "$reusable_path" || {
    echo "downstream authority source entered reusable Rats path: $reusable_path" >&2
    exit 1
  }
done
for manifest in \
  "$ROOT/Cargo.toml" \
  "$ROOT/ratcore/Cargo.toml" \
  "$ROOT/subwayrat/crates/rat-widgets/Cargo.toml" \
  "$ROOT/meteorite/crates/met-widgets/Cargo.toml"; do
  scan_forbidden_source "$manifest" || {
    echo "downstream dependency entered reusable manifest: $manifest" >&2
    exit 1
  }
done

for reusable_path in "$ROOT/ratcore" "$ROOT/iced/crates/iced-widgets"; do
  if ! report_folio_authority "$reusable_path"; then
    echo "downstream Folio authority source entered reusable Rats path: $reusable_path" >&2
    exit 1
  fi
done
for manifest in "$ROOT/ratcore/Cargo.toml" "$ROOT/iced/crates/iced-widgets/Cargo.toml"; do
  if ! report_folio_authority "$manifest"; then
    echo "downstream Folio dependency entered reusable Rats manifest: $manifest" >&2
    exit 1
  fi
done

for seed in forbidden-import forbidden-path hidden-source generated-dto direct-callback shadow-persistence; do
  seed_dir="$TARGET/$seed"
  mkdir -p "$seed_dir"
  case "$seed" in
    forbidden-import) printf 'use tile_core::ViewId;\n' > "$seed_dir/lib.rs" ;;
    forbidden-path) printf '[dependencies]\ntile-protocol = { path = "../tile/crates/tile-protocol" }\n' > "$seed_dir/Cargo.toml" ;;
    hidden-source) printf 'const SOURCE: &str = env!("TILE_SOURCE");\n' > "$seed_dir/build.rs" ;;
    generated-dto) printf 'extern crate tile_protocol;\nstruct GeneratedWire(tile_protocol::PaneId);\n' > "$seed_dir/generated.rs" ;;
    direct-callback) printf 'use tile_daemon::Daemon;\nfn callback(_: Daemon) {}\n' > "$seed_dir/lib.rs" ;;
    shadow-persistence) printf 'use tile_protocol::WorkspaceSnapshot;\nfn persist(_: WorkspaceSnapshot) {}\n' > "$seed_dir/storage.rs" ;;
  esac
  if scan_forbidden_source "$seed_dir"; then
    echo "forbidden downstream seed escaped source scan: $seed" >&2
    exit 1
  fi
done

for seed in folio-import folio-reader-import folio-manifest folio-generated-source; do
  seed_dir="$TARGET/$seed"
  mkdir -p "$seed_dir"
  case "$seed" in
    folio-import) printf 'use folio_engine::doc::Locator;\n' > "$seed_dir/lib.rs" ;;
    folio-reader-import) printf 'fn open(_: folio_reader::FolioReader) {}\n' > "$seed_dir/lib.rs" ;;
    folio-manifest) printf '[dependencies]\nfolio-engine = { path = "../../mobile/folio/engine" }\n' > "$seed_dir/Cargo.toml" ;;
    folio-generated-source) printf 'fn locator() { let _ = folio_engine::doc::Locator::default(); }\n' > "$seed_dir/generated.rs" ;;
  esac
  if report_folio_authority "$seed_dir" >"$seed_dir.log" 2>&1; then
    echo "Folio authority seed escaped the source scan: $seed" >&2
    exit 1
  fi
  grep -Fq "$seed_dir/" "$seed_dir.log" || {
    echo "Folio authority seed diagnostic omitted the file: $seed" >&2
    exit 1
  }
  grep -Eq 'downstream type (folio_engine::doc::Locator|folio_reader::FolioReader|folio-engine)' "$seed_dir.log" || {
    echo "Folio authority seed diagnostic omitted the type: $seed" >&2
    cat "$seed_dir.log" >&2
    exit 1
  }
done

cp "$MATRIX" "$TARGET/invalid-authority-matrix.tsv"
printf 'ambiguous\tinvalid\tunresolved\tunresolved\tnone\tnone\tnone\ttwo writers\n' >> "$TARGET/invalid-authority-matrix.tsv"
if validate_matrix "$TARGET/invalid-authority-matrix.tsv" >/dev/null 2>&1; then
  echo "ambiguous authority row unexpectedly passed" >&2
  exit 1
fi

inventory_hash="$(sha256sum "$INVENTORY" | awk '{print $1}')"
matrix_hash="$(sha256sum "$MATRIX" | awk '{print $1}')"
example_hash="$(sha256sum "$EXAMPLES" | awk '{print $1}')"
cat > "$TARGET/contract-receipt.txt" <<EOF
schema=downstream-application-authority-v1
tile_revision=$PINNED_TILE_REVISION
inventory_sha256=$inventory_hash
matrix_sha256=$matrix_hash
examples_sha256=$example_hash
identity_namespace_negative=pass
ambiguous_owner_negative=pass
forbidden_dependency_seeds=pass
folio_authority_negative=pass
normal_metadata_without_downstream=pass
claim=owner-relative-contract-only
EOF
cmp "$RECEIPT" "$TARGET/contract-receipt.txt"

echo "downstream application authority inventory, examples, and boundaries passed"
