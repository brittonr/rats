#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KIT="$ROOT/subwayrat/crates/rat-test-kit"
DOC="$ROOT/docs/consumer-app-testing.md"

for path in \
  "$KIT/Cargo.toml" \
  "$KIT/src/lib.rs" \
  "$KIT/src/model.rs" \
  "$KIT/src/driver.rs" \
  "$KIT/src/snapshot.rs" \
  "$KIT/src/tests.rs" \
  "$ROOT/subwayrat/crates/rat-starter/tests/test_kit.rs" \
  "$ROOT/meteorite/crates/met-widgets/tests/test_kit_snapshot.rs" \
  "$DOC"; do
  [[ -f "$path" ]] || { echo "consumer test-kit file missing: $path" >&2; exit 1; }
done

metadata="$(cargo metadata --locked --format-version 1)"
if ! jq -e '
  def package($name): .packages[] | select(.name == $name);
  ([package("rat-test-kit").dependencies[].name] | sort == ["blake3"]) and
  ([package("rat-starter").dependencies[] | select(.name == "rat-test-kit" and .kind == "dev")] | length == 1) and
  ([package("rat-showcase").dependencies[] | select(.name == "rat-test-kit" and .kind == "dev")] | length == 1) and
  ([package("met-widgets").dependencies[] | select(.name == "rat-test-kit" and .kind == "dev")] | length == 1)
' <<<"$metadata" >/dev/null; then
  echo "consumer test-kit production/dev dependency boundary failed" >&2
  exit 1
fi

if rg -n 'crossterm::|ratatui::|dioxus::|web_sys::|std::(fs|env|process|net)::|(Instant|SystemTime)::now\(|thread::|tokio::|async[[:space:]]+fn' "$KIT/src"; then
  echo "consumer test-kit acquired a renderer, host resource, clock, thread, or executor" >&2
  exit 1
fi

for token in \
  'StepLimitExceeded' \
  'WaitError::Unmet' \
  'fact_values_reject_private_or_unbounded_content' \
  'pure_snapshot_cannot_claim_mounted_runtime' \
  'starter_accepted_script_uses_public_test_api' \
  'starter_rejected_script_preserves_state' \
  'consumer_test_kit_drives_accepted_showcase_flow' \
  'consumer_test_kit_reports_rejected_showcase_flow_without_mutation' \
  'meteorite_owns_its_deterministic_projection_adapter'; do
  rg -q "$token" "$KIT/src" "$ROOT/subwayrat/crates/rat-starter" \
    "$ROOT/subwayrat/crates/rat-showcase" "$ROOT/meteorite/crates/met-widgets" || {
      echo "consumer test-kit evidence token missing: $token" >&2
      exit 1
    }
done

for claim in \
  'never sleeps' \
  'never rewrites' \
  'cannot use the `MountedRuntime` role' \
  'does not replace exact browser or PTY receipts' \
  'does not inspect private state'; do
  grep -Fq "$claim" "$DOC" || {
    echo "consumer test-kit claim boundary missing: $claim" >&2
    exit 1
  }
done

echo "consumer test-kit dependency/privacy/snapshot/adoption boundaries passed"
