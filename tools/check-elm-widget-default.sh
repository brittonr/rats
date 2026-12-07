#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
cd "$ROOT"

fail() { echo "elm widget default: $*" >&2; exit 1; }

receipt="docs/generated/elm-widget-default/render-count.tsv"
allowlist="docs/generated/elm-widget-default/legacy-prop-sync-effects.tsv"
showcase="meteorite/crates/met-showcase/src/lib.rs"

[[ -f "$receipt" ]] || fail "missing checked render-count receipt: $receipt"
[[ -f "$allowlist" ]] || fail "missing prop-sync allowlist: $allowlist"

# The guideline is only enforceable while the source reader and the receipt
# agree on the subscriber set. A new Signal<AppModel> read must also add a
# render probe, or this rail fails before the count silently under-reports.
subscriber_count="$(rg -c '^\s*let model = use_context::<Signal<state::AppModel>>\(\);$' "$showcase")"
[[ "$subscriber_count" == "5" ]] || fail "expected 5 model subscribers, found $subscriber_count"
probe_count="$(rg -c 'render_probe::record\("' "$showcase")"
[[ "$probe_count" == "6" ]] || fail "expected 6 instrumented component bodies (5 subscribers plus Showcase), found $probe_count"
for component in Showcase RuntimeEvidencePanel ButtonDemo ChromeDemo FormControlsDemo FormFieldDemo; do
  rg -q "render_probe::record\(\"$component\"\)" "$showcase" \
    || fail "missing render probe for $component"
done

# A controlled default forbids the old copy-props-into-a-signal-and-write-back
# shape. The four exceptions are named with reasons; a fifth is a review
# failure, not an implicit allowance. No state-reconciliation effect remains:
# the table and date/time components derive their state per render.
actual_effects="$(rg -U -P --count-matches \
  '(?s)(?:dioxus::prelude::)?use_effect\(\s*(?:dioxus::prelude::)?use_reactive\(.{0,300}?&props\.' \
  meteorite/crates --glob '*.rs' | sort)"
expected_effects="$(
  awk -F '\t' 'NR > 1 && $1 != "" { printf "%s:%s\n", $1, $2 }' "$allowlist" | sort
)"
[[ "$actual_effects" == "$expected_effects" ]] || {
  printf 'actual prop-reactive effects:\n%s\n' "$actual_effects" >&2
  printf 'reviewed allowlist:\n%s\n' "$expected_effects" >&2
  fail "a prop-sync effect is not named in $allowlist; derive the value per render or record a reviewed exception"
}
awk -F '\t' 'NR == 1 { if ($1 != "path" || $2 != "matches" || $3 != "reason") exit 10; next } NF != 3 || $1 == "" || $2 !~ /^[0-9]+$/ || $3 == "" { exit 11 } END { if (NR != 5) exit 12 }' "$allowlist" \
  || fail "legacy prop-sync allowlist is malformed"

if rg -n '^\s*(pub(\([^)]*\))?\s+)?trait\s+(App|Runtime)\b' \
  ratcore/src subwayrat/crates meteorite/crates --glob '*.rs'; then
  fail "a universal App/Runtime trait is forbidden by docs/elm-refactor-ledger.md"
fi

# External facts must enter as messages. The render receipt covers viewport;
# reduced motion must stay a subscription message as well.
rg -q 'AppMessage::ReducedMotion' "$showcase" || fail "reduced motion is no longer a subscription message"
rg -q 'AppMessage::ViewportChanged' "$showcase" || fail "viewport size is no longer a subscription message"

# The receipt is executable: the test rebuilds the production showcase tree,
# dispatches one selection and one viewport message, and compares the actual
# component-body counts with the checked table.
awk -F '\t' '
  NR == 1 { if ($1 != "message" || $2 != "component" || $3 != "executions" || $4 != "output_changed" || $5 != "dom_edits") exit 10; next }
  NF != 5 || $1 == "" || $2 == "" || $3 != "1" || ($4 != "true" && $4 != "false") || $5 !~ /^[0-9]+$/ { exit 11 }
  { messages[$1]++; components[$2]++; if ($4 == "true") changed[$1]++ }
  END {
    if (NR != 13) exit 12
    if (messages["TabSelected"] != 6 || messages["ViewportChanged"] != 6) exit 13
    if (changed["TabSelected"] != 1 || changed["ViewportChanged"] != 1) exit 14
  }
' "$receipt" || fail "render-count receipt is malformed"

if command -v cargo >/dev/null 2>&1; then
  CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}" \
    cargo test --offline -p met-showcase one_state_message_only_reruns_model_signal_subscribers \
    >/dev/null
else
  fail "cargo is not on PATH; cannot execute the render-count receipt"
fi

echo "elm widget default rail passed: 4 reviewed side-effect exceptions, 6 instrumented bodies, 2 checked message receipts"
