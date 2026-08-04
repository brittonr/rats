#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C
for command_name in cargo rustc rustfmt dx chromium git jq rg awk sort cmp sha256sum; do
  command -v "$command_name" >/dev/null 2>&1 || { echo "browser application effects require $command_name" >&2; exit 65; }
done

TARGET="${CARGO_TARGET_DIR:-$ROOT/target/browser-application-effects}"
DIST="$TARGET/dx/met-showcase/debug/web/public"
HARNESS_MANIFEST="$ROOT/tools/browser-accessibility-harness/Cargo.toml"
HARNESS_SOURCE="$ROOT/tools/browser-accessibility-harness/src/bin/browser-effects-harness.rs"
HARNESS_BIN="$TARGET/debug/browser-effects-harness"
CAPABILITIES="$ROOT/docs/generated/browser-application-effects/capabilities.tsv"
CHECKED_RECEIPT="$ROOT/docs/generated/browser-application-effects/receipt.json"
TMP="$TARGET/browser-effects-check"
RESULTS="$TARGET/browser-effects-results"
mkdir -p "$TARGET" "$TMP" "$RESULTS" "$(dirname "$CHECKED_RECEIPT")"

rustfmt --edition 2024 --check --config-path "$ROOT/meteorite/rustfmt.toml" \
  "$ROOT/meteorite/crates/met-showcase/src/browser_effects.rs" \
  "$ROOT/meteorite/crates/met-showcase/src/main.rs" \
  "$ROOT/meteorite/crates/met-showcase/src/mobile.rs"
rustfmt --edition 2024 --check "$HARNESS_SOURCE"
cargo test --locked -p met-showcase
cargo clippy --locked -p met-showcase --all-targets --no-deps -- -D warnings
cargo check --locked --target wasm32-unknown-unknown -p met-showcase
cargo clippy --locked --manifest-path "$HARNESS_MANIFEST" --bin browser-effects-harness -- -D warnings
cargo build --locked --manifest-path "$HARNESS_MANIFEST" --bin browser-effects-harness
"$HARNESS_BIN" --self-test
(
  cd "$ROOT/meteorite/crates/met-showcase"
  CARGO_TARGET_DIR="$TARGET" dx build --platform web
)
[[ -f "$DIST/index.html" && -f "$DIST/wasm/met-showcase_bg.wasm" ]] || {
  echo "browser effects production bundle is incomplete" >&2
  exit 1
}

awk -F '\t' '
 NR==1 { if ($0 != "mechanism\tclassification\toutcome\tbound_or_reason\tnon_claim") exit 10; next }
 NF!=5 || $1=="" || $2 !~ /^(direct|simulated|unsupported|untested)$/ || $3=="" || $4=="" || $5=="" || seen[$1]++ { exit 11 }
 $2=="direct" { direct++ }
 END { if (NR != 11 || direct != 4) exit 12 }
' "$CAPABILITIES"

rm -rf "$RESULTS"
for run in one two; do
  for scenario in success invalid; do
    "$HARNESS_BIN" "$DIST" chromium "$scenario" "$RESULTS/$run-$scenario.json"
  done
  jq -S . "$RESULTS/$run-success.json" >"$TMP/$run-success.json"
  jq -S . "$RESULTS/$run-invalid.json" >"$TMP/$run-invalid.json"
done
cmp "$TMP/one-success.json" "$TMP/two-success.json"
cmp "$TMP/one-invalid.json" "$TMP/two-invalid.json"
jq -e '
  .scenario == "success"
  and .facts.clipboard == "completed"
  and .facts.import == "completed"
  and .facts.import_bytes == 4
  and .facts.export == "initiated"
  and .facts.export_cleanup == "pass"
  and .console_runtime == "pass"
' "$RESULTS/one-success.json" >/dev/null
jq -e '
  .scenario == "invalid"
  and .facts.invalid_import == "rejected"
  and .facts.prior_state == "preserved"
  and .facts.mechanism_fallbacks == 0
' "$RESULTS/one-invalid.json" >/dev/null

rm -rf "$TMP/missing-dist"; mkdir -p "$TMP/missing-dist"
if "$HARNESS_BIN" "$TMP/missing-dist" chromium success "$TMP/missing-dist-result.json" >/dev/null 2>&1; then
  echo "missing effects bundle unexpectedly passed" >&2; exit 1
fi
if "$HARNESS_BIN" "$DIST" missing-effects-browser success "$TMP/missing-browser-result.json" >/dev/null 2>&1; then
  echo "missing effects browser unexpectedly passed" >&2; exit 1
fi
[[ ! -f "$TMP/missing-browser-result.json" && ! -f "$TMP/missing-dist-result.json" ]] || {
  echo "failed effects run published a result" >&2; exit 1
}

if rg -n 'clipboard\(\).*read|read_text|Command::new|std::process|OSC ?52|stdout\(|localStorage|sessionStorage|fetch\(|XMLHttpRequest|WebSocket|showDirectoryPicker|FileSystemHandle' \
  meteorite/crates/met-showcase/src/browser_effects.rs; then
  echo "browser effects pilot gained a forbidden read, fallback, persistence, network, or directory path" >&2
  exit 1
fi
if rg -n 'web_sys::|navigator\(\).*clipboard|DOM\.setFileInputFiles|Browser\.setPermission|HtmlAnchorElement|ClipboardItem' \
  ratcore/src subwayrat/crates/rat-selection/src; then
  echo "browser effect or automation handles leaked into reusable cores" >&2
  exit 1
fi

source_hash="$({
  git ls-files --cached --others --exclude-standard -- \
    meteorite/crates/met-showcase \
    subwayrat/crates/rat-selection/src/clipboard.rs \
    tools/browser-accessibility-harness/Cargo.toml \
    tools/browser-accessibility-harness/Cargo.lock \
    tools/browser-accessibility-harness/src/bin/browser-effects-harness.rs \
    tools/check-browser-application-effects.sh \
    docs/generated/browser-application-effects/capabilities.tsv \
    Cargo.toml Cargo.lock meteorite/Cargo.toml meteorite/Cargo.lock
} | sort -u | while IFS= read -r path; do
  [[ -f "$path" ]] && printf '%s\t%s\n' "$(git hash-object -- "$path")" "$path"
done | git hash-object --stdin)"
command_hash="$(printf '%s\n' 'met-showcase tests/clippy/WASM/dx; CDP trusted clipboard/import/export success and invalid x2' | git hash-object --stdin)"
bundle_hash="$(find "$DIST" -type f -printf '%P\n' | sort | while IFS= read -r path; do printf '%s\t%s\n' "$(git hash-object -- "$DIST/$path")" "$path"; done | git hash-object --stdin)"
capability_hash="$(sha256sum "$CAPABILITIES" | awk '{print $1}')"
result_hash="$(jq -cS . "$RESULTS/one-success.json" "$RESULTS/one-invalid.json" | git hash-object --stdin)"
browser_product="$(jq -r .browser_product "$RESULTS/one-success.json")"
protocol="$(jq -r .protocol_version "$RESULTS/one-success.json")"
runner="$(rustc -vV | awk '/^host:/ {print $2}')"
revision="$(git rev-parse HEAD)"

jq -nS \
 --arg source_hash "$source_hash" --arg command_hash "$command_hash" --arg bundle_hash "$bundle_hash" \
 --arg capability_hash "$capability_hash" --arg result_hash "$result_hash" --arg browser "$browser_product" \
 --arg protocol "$protocol" --arg runner "$runner" --arg revision "$revision" \
 '{
   schema: "rats.browser-application-effects.v1",
   adapter: "met-showcase.browser-effects.v1",
   target: "wasm32-unknown-unknown",
   runner: $runner,
   browser_product: $browser,
   protocol_version: $protocol,
   source_revision: $revision,
   source_hash: $source_hash,
   command_hash: $command_hash,
   bundle_hash: $bundle_hash,
   capability_hash: $capability_hash,
   normalized_result_hash: $result_hash,
   authority: "current-application-operation-generation-capability-privacy-authorization",
   direct: {clipboard_write: "completed", file_import: "completed-4-bytes-bounded-text", file_export: "initiated-and-cleaned", invalid_import: "rejected-state-preserved"},
   partial: {file_picker_cancel: "simulated", download_completion: "untested"},
   result: "pass",
   non_claims: ["not clipboard read, directories, persistent handles, network transfer, native effects, or all browsers", "not security certification, downstream authorization, persistence, recovery, or release evidence"]
 }' >"$TMP/receipt.json"
if [[ "${UPDATE_BROWSER_EFFECTS_RECEIPT:-0}" == "1" ]]; then cp "$TMP/receipt.json" "$CHECKED_RECEIPT"; fi
[[ -f "$CHECKED_RECEIPT" ]] || { echo "missing checked browser effects receipt" >&2; exit 1; }
cmp "$CHECKED_RECEIPT" "$TMP/receipt.json"
if rg -n '/home/|/tmp/|credential|clipboard bytes|file bytes|filename|object.?url|permission payload|exception text|raw DOM|raw stderr|ambient page' "$CHECKED_RECEIPT"; then
  echo "private, volatile, or unbounded data entered browser effects receipt" >&2; exit 1
fi
echo "browser application effects authority, direct clipboard/import/export, invalid state, cleanup, privacy, and receipt passed"
