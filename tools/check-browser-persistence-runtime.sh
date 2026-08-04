#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C
for command_name in cargo rustc rustfmt dx chromium git jq rg awk sort cmp sha256sum; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "browser persistence runtime requires $command_name" >&2
    exit 65
  }
done

TARGET="${CARGO_TARGET_DIR:-$ROOT/target/browser-persistence-runtime}"
FIXTURE="$ROOT/meteorite/crates/met-storage-runtime-fixture"
DIST="$TARGET/dx/met-storage-runtime-fixture/debug/web/public"
HARNESS_SOURCE="$ROOT/tools/meteorite-showcase-browser-smoke.rs"
HARNESS_BIN="$TARGET/browser-persistence-smoke"
HARNESS_TESTS="$TARGET/browser-persistence-smoke-tests"
CAPABILITIES="$ROOT/docs/generated/browser-persistence-runtime/capabilities.tsv"
CHECKED_RECEIPT="$ROOT/docs/generated/browser-persistence-runtime/receipt.json"
TMP="$TARGET/browser-persistence-check"
ARTIFACTS="$TARGET/browser-persistence-artifacts"
mkdir -p "$TARGET" "$TMP" "$ARTIFACTS" "$(dirname "$CHECKED_RECEIPT")"

rustfmt --edition 2024 --check "$HARNESS_SOURCE"
rustfmt --edition 2024 --check --config-path "$ROOT/meteorite/rustfmt.toml" \
  "$FIXTURE/src/main.rs" \
  "$ROOT/meteorite/crates/met-hooks/src/use/local/storage.rs"
cargo test --locked -p met-hooks
cargo clippy --locked -p met-hooks --all-targets --no-deps -- -D warnings
cargo test --locked -p met-storage-runtime-fixture
cargo check --locked --target wasm32-unknown-unknown -p met-storage-runtime-fixture
rustc --edition=2024 --test "$HARNESS_SOURCE" -o "$HARNESS_TESTS"
"$HARNESS_TESTS"
rustc --edition=2024 "$HARNESS_SOURCE" -o "$HARNESS_BIN"
(
  cd "$FIXTURE"
  CARGO_TARGET_DIR="$TARGET" dx build --platform web
)
[[ -f "$DIST/index.html" && -f "$DIST/wasm/met-storage-runtime-fixture_bg.wasm" ]] || {
  echo "browser persistence fixture bundle is incomplete" >&2
  exit 1
}

awk -F '\t' '
  NR == 1 { if ($0 != "case\tclassification\tobserved_status\treason\tnext_action") exit 10; next }
  NF != 5 || $1 == "" || $2 !~ /^(direct|simulated|unsupported|untested)$/ || $4 == "" || $5 == "" || seen[$1]++ { exit 11 }
  $2 == "direct" { direct++ }
  $2 == "simulated" { simulated++ }
  END { if (NR != 11 || direct != 6 || simulated < 3) exit 12 }
' "$CAPABILITIES"

scenarios=(storage-missing storage-valid storage-write-reload storage-clear storage-malformed)
rm -rf "$ARTIFACTS"
for run in one two; do
  : >"$TMP/$run.normalized"
  for scenario in "${scenarios[@]}"; do
    artifact="$ARTIFACTS/$run/$scenario"
    "$HARNESS_BIN" "$DIST" chromium "$artifact" "$scenario"
    source_class="$(rg -o 'data-storage-source-class="[^"]+"' "$artifact/browser-smoke-dom.html" | sort -u)"
    [[ -n "$source_class" ]] || { echo "missing normalized storage class for $scenario" >&2; exit 1; }
    printf '%s\t%s\n' "$scenario" "$source_class" >>"$TMP/$run.normalized"
  done
done
cmp "$TMP/one.normalized" "$TMP/two.normalized"

# Infrastructure failures and malformed evidence remain non-passing and never
# publish the post-validation rendered marker.
rm -rf "$TMP/missing-browser" "$TMP/missing-bundle"
if "$HARNESS_BIN" "$DIST" missing-storage-browser "$TMP/missing-browser" storage-valid >/dev/null 2>&1; then
  echo "missing browser unexpectedly passed storage runtime" >&2
  exit 1
fi
mkdir -p "$TMP/empty-dist"
if "$HARNESS_BIN" "$TMP/empty-dist" chromium "$TMP/missing-bundle" storage-valid >/dev/null 2>&1; then
  echo "missing bundle unexpectedly passed storage runtime" >&2
  exit 1
fi
[[ ! -f "$TMP/missing-browser/browser-smoke-rendered.txt" ]] || {
  echo "failed storage run published a success artifact" >&2
  exit 1
}

# The fixture mounts the production hook and contains no Web Storage, browser,
# codec, process, persistence-service, or downstream implementation of its own.
if rg -n 'web_sys|localStorage|sessionStorage|Storage|serde_json|std::(fs|process|env)|amethystate|Tile(Resource|Buffer|View)|authorization' \
  "$FIXTURE/src" "$FIXTURE/Cargo.toml"; then
  echo "storage fixture gained an alternate backend or authority" >&2
  exit 1
fi
if rg -n 'amethystate|web_sys::.*[Ss]torage|local_storage' ratcore --glob '*.rs' --glob '*.toml'; then
  echo "browser storage leaked into Ratcore" >&2
  exit 1
fi

source_hash="$({
  git ls-files --cached --others --exclude-standard -- \
    meteorite/crates/met-storage-runtime-fixture \
    meteorite/crates/met-hooks/src/use/local/storage.rs \
    meteorite/crates/met-hooks/src/lib.rs \
    Cargo.toml Cargo.lock meteorite/Cargo.toml meteorite/Cargo.lock \
    tools/meteorite-showcase-browser-smoke.rs \
    tools/check-browser-persistence-runtime.sh \
    docs/generated/browser-persistence-runtime/capabilities.tsv
} | sort -u | while IFS= read -r path; do
  [[ -f "$path" ]] && printf '%s\t%s\n' "$(git hash-object -- "$path")" "$path"
done | git hash-object --stdin)"
command_text='met-hooks native tests/clippy; fixture native/WASM; dx build; exact Chromium missing/valid/write-reload/clear/malformed x2'
command_hash="$(printf '%s\n' "$command_text" | git hash-object --stdin)"
bundle_hash="$(find "$DIST" -type f -printf '%P\n' | sort | while IFS= read -r path; do
  printf '%s\t%s\n' "$(git hash-object -- "$DIST/$path")" "$path"
done | git hash-object --stdin)"
capability_hash="$(sha256sum "$CAPABILITIES" | awk '{print $1}')"
browser_version="$(chromium --version | awk '{$1=$1; print}')"
runner="$(rustc -vV | awk '/^host:/ { print $2 }')"
revision="$(git rev-parse HEAD)"

jq -nS \
  --arg source_hash "$source_hash" --arg command_hash "$command_hash" \
  --arg bundle_hash "$bundle_hash" --arg capability_hash "$capability_hash" \
  --arg browser "$browser_version" --arg runner "$runner" --arg revision "$revision" \
  '{
    schema: "rats.browser-persistence-runtime.v1",
    fixture: "met-storage-runtime-fixture",
    adapter: "met-hooks.use_local_storage_checked.v1",
    target: "wasm32-unknown-unknown",
    runner: $runner,
    browser: $browser,
    origin_class: "isolated-loopback-same-origin",
    source_revision: $revision,
    source_hash: $source_hash,
    command_hash: $command_hash,
    bundle_hash: $bundle_hash,
    capability_hash: $capability_hash,
    key_class: "fixed-frontend-local-preference-v1",
    direct_scenarios: ["missing", "valid-initial-read", "explicit-changed-write", "same-origin-reload", "clear", "malformed-preserved"],
    simulated_scenarios: ["denied-security", "quota", "unavailable-storage"],
    untested_scenarios: ["wrong-origin"],
    value_class: "bounded-level-3-7-8",
    result: "pass",
    non_claims: ["not Amethystate browser support", "not database durability, secrets, sync, every browser or quota policy", "not downstream recovery, authority, release, accessibility, or security evidence"]
  }' >"$TMP/receipt.json"

if [[ "${UPDATE_BROWSER_PERSISTENCE_RECEIPT:-0}" == "1" ]]; then
  cp "$TMP/receipt.json" "$CHECKED_RECEIPT"
fi
[[ -f "$CHECKED_RECEIPT" ]] || { echo "missing checked browser persistence receipt" >&2; exit 1; }
cmp "$CHECKED_RECEIPT" "$TMP/receipt.json"
if rg -n '/home/|/tmp/|timestamp|credential|raw storage|exception text|browser profile|raw DOM|raw stderr|user content' "$CHECKED_RECEIPT"; then
  echo "private, volatile, or unbounded data entered browser persistence receipt" >&2
  exit 1
fi

echo "browser persistence production hook, direct/simulated matrix, repeated Chromium lifecycle, failures, boundaries, and receipt passed"
