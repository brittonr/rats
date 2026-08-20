#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Iced boundary check requires cargo" >&2
  exit 65
fi

for package in ratcore rat-showcase met-showcase rat-widgets met-widgets; do
  if cargo tree -p "$package" -e normal --prefix none | grep -Eq '^iced v|^iced_(core|futures|graphics|renderer|runtime|tiny_skia|widget|winit) v|^winit v|^softbuffer v'; then
    echo "Iced native dependency leaked into existing package: $package" >&2
    exit 1
  fi
done

inverse="$(cargo tree -i iced -e normal --prefix none)"
if ! grep -Eq '^iced-showcase v[^ ]+ \(.*/iced/crates/iced-showcase\)$' <<<"$inverse"; then
  echo "Iced inverse dependency tree does not terminate in iced-showcase" >&2
  printf '%s\n' "$inverse" >&2
  exit 1
fi

if rg -n '^[[:space:]]*iced([[:space:]]*=|\.)' \
  ratcore/Cargo.toml subwayrat meteorite \
  -g 'Cargo.toml' -g '!target' -g '!.cairn/archive' >/tmp/rats-iced-manifest-leaks.txt; then
  echo "Iced dependency declaration leaked outside iced-showcase:" >&2
  cat /tmp/rats-iced-manifest-leaks.txt >&2
  exit 1
fi

if rg -n '^[[:space:]]*(pub[[:space:]]+)?use[[:space:]]+iced(::|;)|iced::(Element|Task|Subscription|Event|Theme|window|Renderer)' \
  ratcore/src subwayrat/crates meteorite/crates \
  -g '*.rs' -g '!target' >/tmp/rats-iced-source-leaks.txt; then
  echo "Iced framework type leaked into an existing source tree:" >&2
  cat /tmp/rats-iced-source-leaks.txt >&2
  exit 1
fi

echo "Iced dependency boundary passed: native graph terminates in iced-showcase"
