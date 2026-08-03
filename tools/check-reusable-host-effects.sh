#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
DOC="$ROOT/docs/reusable-host-effects.md"
PACKAGE_TSV="$ROOT/docs/generated/host-portability/packages.tsv"
EFFECT_TSV="$ROOT/docs/generated/host-portability/effects.tsv"

reusable_sources=(
  "$ROOT/subwayrat/crates/rat-selection/src/lib.rs"
  "$ROOT/subwayrat/crates/rat-selection/src/clipboard.rs"
  "$ROOT/subwayrat/crates/rat-image/src/lib.rs"
  "$ROOT/subwayrat/crates/rat-widgets/src/path_complete.rs"
  "$ROOT/subwayrat/crates/rat-widgets/src/command_history.rs"
  "$ROOT/subwayrat/crates/rat-widgets/src/notification.rs"
  "$ROOT/subwayrat/crates/rat-diff/src/lib.rs"
  "$ROOT/meteorite/crates/met-overlay/src/toast.rs"
  "$ROOT/meteorite/crates/met-widgets/src/searchable_select.rs"
)

for source in "${reusable_sources[@]}"; do
  [[ -f "$source" ]] || { echo "missing reusable host-effect source: $source" >&2; exit 1; }
done

if rg -n 'std::fs::|(^|[^[:alnum:]_])fs::(read_dir|read_to_string|write|create_dir|create_dir_all|read)\(|std::env::|std::process::|/dev/tty|std::io::stdout\(|web_sys::window\(|(Instant|SystemTime)::now\(|gloo_timers|spawn\(async|spawn_local\(|std::thread::spawn|tokio::spawn|#\[cfg\([^]]*target_(arch|os|family)' "${reusable_sources[@]}"; then
  echo "reusable host-effect source regained ambient acquisition, execution, or target fallback" >&2
  exit 1
fi

if rg -n 'copy_to_clipboard|write_prepared_to_controlling_terminal|render_image_to_terminal|ProtocolEnvironment::from_process|DiffView::compute|path_completer|load_json|save_json|pub fn (info|warning|error)\(|pub fn is_expired\(' \
  "$ROOT/subwayrat/crates/rat-selection" \
  "$ROOT/subwayrat/crates/rat-image" \
  "$ROOT/subwayrat/crates/rat-widgets" \
  "$ROOT/subwayrat/crates/rat-diff"; then
  echo "an unbounded ambient compatibility API remains enabled" >&2
  exit 1
fi

contract_sources=(
  "$ROOT/subwayrat/crates/rat-selection/src/clipboard.rs"
  "$ROOT/subwayrat/crates/rat-image/src/lib.rs"
  "$ROOT/subwayrat/crates/rat-widgets/src/path_complete.rs"
  "$ROOT/subwayrat/crates/rat-widgets/src/command_history.rs"
  "$ROOT/subwayrat/crates/rat-widgets/src/notification.rs"
  "$ROOT/subwayrat/crates/rat-diff/src/lib.rs"
)
if rg -n -i 'trait (host|platform)|service.?locator|Box<dyn Fn|callback|WindowHandle|GraphicsContext|Executor|BackendEvent|tile::|amethyst|downstream::' "${contract_sources[@]}"; then
  echo "feature-specific data contracts contain broad runtime or downstream authority" >&2
  exit 1
fi

metadata="$(cargo metadata --locked --no-deps --format-version 1)"
if ! jq -e '
  def pkg($name): .packages[] | select(.name == $name);
  (pkg("rat-widgets").features.default == []) and
  ([pkg("rat-selection").dependencies[].name] | index("base64") | not) and
  ([pkg("rat-widgets").dependencies[].name] | index("serde_json") | not) and
  ([pkg("rat-diff").dependencies[].name] | index("tempfile") | not) and
  ([pkg("met-overlay").dependencies[].name] | index("gloo-timers") | not) and
  ([pkg("met-widgets").dependencies[].name] | index("gloo-timers") | not)
' <<<"$metadata" >/dev/null; then
  echo "reusable default dependency/features regained an effectful compatibility edge" >&2
  exit 1
fi

for package in rat-selection rat-image rat-widgets rat-diff met-overlay met-widgets; do
  awk -F '\t' -v package="$package" '
    NR > 1 && $2 == package && $1 ~ /^package\./ {
      found = 1
      if ($10 != "conforming") exit 2
    }
    END { if (!found) exit 3 }
  ' "$PACKAGE_TSV" || { echo "non-conforming reusable package inventory: $package" >&2; exit 1; }
done
awk -F '\t' '
  NR > 1 && $2 == "rat-inline" && $1 == "package.rat-inline.production" {
    found = 1
    if ($5 != "backend-adapter" || $10 != "conforming") exit 2
  }
  END { if (!found) exit 3 }
' "$PACKAGE_TSV" || { echo "rat-inline is not classified as the named terminal adapter" >&2; exit 1; }
if rg -n 'isolate-reusable-host-effects|migration-blocker.*(rat-selection|rat-image|rat-widgets|rat-diff|rat-inline|met-overlay|met-widgets)' "$PACKAGE_TSV" "$EFFECT_TSV"; then
  echo "completed reusable-host-effect migration remains classified as a blocker" >&2
  exit 1
fi

for marker in \
  'r[reusable_host_effects.contracts]' \
  'r[reusable_host_effects.clipboard]' \
  'r[reusable_host_effects.terminal_image]' \
  'r[reusable_host_effects.filesystem]' \
  'r[reusable_host_effects.history]' \
  'r[reusable_host_effects.time]' \
  'r[reusable_host_effects.defaults]' \
  'r[reusable_host_effects.authority]' \
  'r[reusable_host_effects.verification]'; do
  grep -Fq "$marker" "$DOC" || { echo "missing reusable host-effect documentation marker: $marker" >&2; exit 1; }
done

echo "reusable clipboard, terminal-image, filesystem, persistence, time, default, and authority boundaries passed"
