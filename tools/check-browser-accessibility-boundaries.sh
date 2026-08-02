#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"

if rg -n 'dioxus::|web_sys::|wasm_bindgen|chromium|Chrome DevTools|Accessibility\.get|tungstenite|AccessKit|accesskit|screen.?reader' \
  "$ROOT/ratcore/src" --glob '*.rs' --glob '!**/tests/**'; then
  echo "browser, framework, or platform accessibility dependency entered Ratcore semantics" >&2
  exit 1
fi

if rg -n 'tungstenite|headless_chrome|chromiumoxide|fantoccini|webdriver|accesskit' \
  "$ROOT/ratcore/Cargo.toml" "$ROOT/meteorite/crates/met-widgets/Cargo.toml" \
  "$ROOT/meteorite/crates/met-accessibility-runtime-fixture/Cargo.toml"; then
  echo "browser automation or native accessibility dependency entered a reusable/runtime crate" >&2
  exit 1
fi

metadata="$(cargo metadata --no-deps --format-version 1)"
if grep -q 'browser-accessibility-harness' <<<"$metadata"; then
  echo "standalone browser harness entered root workspace metadata" >&2
  exit 1
fi

if ! rg -q 'Accessibility\.getPartialAXTree' "$ROOT/tools/browser-accessibility-harness/src"; then
  echo "harness does not request a real browser accessibility tree" >&2
  exit 1
fi
if rg -n -- '--dump-dom|DOMSnapshot\.captureSnapshot|Page\.captureScreenshot' \
  "$ROOT/tools/browser-accessibility-harness/src"; then
  echo "DOM or screenshot capture cannot substitute for accessibility runtime evidence" >&2
  exit 1
fi

for marker in \
  'Chrome/149.0.7827.53' \
  '8c3cede7ddc26bd659d2d383b5610efbd2c7a16e' \
  'dioxus 0.7.9' \
  'tungstenite 0.28.0' \
  'browser-accessibility-tree-runtime'; do
  if ! rg -q "$marker" "$ROOT/docs/browser-accessibility-runtime.md"; then
    echo "missing pinned browser accessibility source marker: $marker" >&2
    exit 1
  fi
done

echo "browser accessibility dependency, evidence, and authority boundaries passed"
