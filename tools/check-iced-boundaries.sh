#!/usr/bin/env bash
# Iced dependency boundary rail.
#
# Enforces r[iced_native_renderer.boundary] and r[iced_native_renderer.support_window]:
#   * the audited exact Iced release and feature set (docs/iced-native-renderer.md);
#   * Iced, Winit, Softbuffer, and the Wayland client reachable only from the two Iced packages;
#   * no Iced manifest entry or framework type in Ratcore, Subwayrat, or Meteorite.
#
# Usage:
#   tools/check-iced-boundaries.sh               check the workspace
#   tools/check-iced-boundaries.sh --self-test   prove the rail rejects drift
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

# The audited fork revision and feature set. Changing either is a focused change that
# updates the dependency audit, regenerates visual artifacts, and reruns every rail.
EXPECTED_ICED_VERSION="0.15.0-dev"
EXPECTED_ICED_GIT="https://github.com/ibaryshnikov/iced"
EXPECTED_ICED_REV="1296490"
EXPECTED_ICED_FEATURES="advanced fira-sans thread-pool tiny-skia wayland x11"
# cargo tree marks an already-printed node with a trailing " (*)".
ICED_MEMBER_PATTERN='\(.*/iced/crates/(iced-widgets|iced-showcase)\)( \(\*\))?$'

# validate_iced_requirement LINE: succeeds only for the exact audited requirement.
validate_iced_requirement() {
  local line="$1" features
  [[ "$line" == *'default-features = false'* ]] || return 1
  [[ "$line" == *"git = \"$EXPECTED_ICED_GIT\""* ]] || return 1
  [[ "$line" == *"rev = \"$EXPECTED_ICED_REV\""* ]] || return 1
  features="$(sed -nE 's/.*features = \[([^]]*)\].*/\1/p' <<<"$line" | tr -d ' "' | tr ',' '\n' | sort | tr '\n' ' ' | sed -E 's/ $//')"
  [[ "$features" == "$EXPECTED_ICED_FEATURES" ]]
}

# scan_manifest_leaks PATH...: prints matches and succeeds when an Iced
# requirement is declared in any scanned manifest.
scan_manifest_leaks() {
  rg -n '^[[:space:]]*iced([_-][a-z_]+)?([[:space:]]*=|\.)' "$@" \
    -g 'Cargo.toml' -g '!target' -g '!.cairn/archive'
}

if [[ "${1:-}" == "--self-test" ]]; then
  fail() { echo "iced boundary self-test failed: $1" >&2; exit 1; }
  good='iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["advanced", "fira-sans", "tiny-skia", "thread-pool", "wayland", "x11"] }'
  validate_iced_requirement "$good" || fail "the audited requirement was rejected"
  reordered='iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["x11", "wayland", "thread-pool", "tiny-skia", "fira-sans", "advanced"] }'
  validate_iced_requirement "$reordered" || fail "feature order must not matter"
  while IFS='|' read -r label bad; do
    if validate_iced_requirement "$bad"; then
      fail "accepted a $label requirement"
    fi
  done <<'FIXTURES'
missing revision|iced = { git = "https://github.com/ibaryshnikov/iced", default-features = false, features = ["advanced", "fira-sans", "tiny-skia", "thread-pool", "wayland", "x11"] }
wrong revision|iced = { git = "https://github.com/ibaryshnikov/iced", rev = "deadbeef", default-features = false, features = ["advanced", "fira-sans", "tiny-skia", "thread-pool", "wayland", "x11"] }
registry pin|iced = { version = "=0.14.0", default-features = false, features = ["advanced", "fira-sans", "tiny-skia", "thread-pool", "wayland", "x11"] }
unaudited feature|iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["advanced", "fira-sans", "tiny-skia", "thread-pool", "wayland", "wgpu", "x11"] }
missing feature|iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["advanced", "tiny-skia", "thread-pool", "wayland", "x11"] }
missing wayland feature|iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["advanced", "fira-sans", "tiny-skia", "thread-pool", "x11"] }
default features|iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", features = ["advanced", "fira-sans", "tiny-skia", "thread-pool", "wayland", "x11"] }
FIXTURES
  scratch="$(mktemp -d)"
  trap 'rm -rf "$scratch"' EXIT
  mkdir -p "$scratch/member"
  printf '[package]\nname = "member"\n\n[dependencies]\niced = "0.14"\n' >"$scratch/member/Cargo.toml"
  scan_manifest_leaks "$scratch" >/dev/null || fail "an Iced manifest outside the Iced packages was not detected"
  mkdir -p "$scratch/clean"
  printf '[package]\nname = "clean"\n\n[dependencies]\nserde = "1"\n' >"$scratch/clean/Cargo.toml"
  rm "$scratch/member/Cargo.toml"
  if scan_manifest_leaks "$scratch" >/dev/null; then fail "flagged a manifest with no Iced entry"; fi
  echo "Iced boundary self-test passed: pin, feature, and manifest drift are rejected"
  exit 0
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Iced boundary check requires cargo" >&2
  exit 65
fi

iced_line="$(rg -n '^iced = ' Cargo.toml | head -1 | cut -d: -f2-)"
if ! validate_iced_requirement "$iced_line"; then
  echo "workspace Iced requirement is not the audited git revision and feature set:" >&2
  echo "  found:    ${iced_line:-<none>}" >&2
  echo "  expected: git = $EXPECTED_ICED_GIT, rev = $EXPECTED_ICED_REV (version $EXPECTED_ICED_VERSION), default-features = false, features = $EXPECTED_ICED_FEATURES" >&2
  exit 1
fi
if ! rg -Fxq "iced_runtime = { git = \"$EXPECTED_ICED_GIT\", rev = \"$EXPECTED_ICED_REV\" }" Cargo.toml; then
  echo "workspace iced_runtime requirement must be the audited git revision $EXPECTED_ICED_REV from $EXPECTED_ICED_GIT" >&2
  exit 1
fi

for package in ratcore rat-showcase met-showcase rat-widgets met-widgets; do
  if cargo tree -p "$package" -e normal --prefix none | grep -Eq '^iced v|^iced_(core|futures|graphics|renderer|runtime|tiny_skia|widget|winit) v|^winit v|^softbuffer v|^wayland-client v'; then
    echo "Iced native dependency leaked into existing package: $package" >&2
    exit 1
  fi
done

for crate in iced iced_runtime winit softbuffer wayland-client; do
  inverse="$(cargo tree -i "$crate" -e normal --prefix none)"
  while IFS= read -r member; do
    if ! grep -Eq "$ICED_MEMBER_PATTERN" <<<"$member"; then
      echo "workspace package outside the Iced packages depends on $crate: $member" >&2
      exit 1
    fi
  done < <(grep -E ' \(/' <<<"$inverse" | sort -u)
done

inverse="$(cargo tree -i iced -e normal --prefix none)"
for member in iced-widgets iced-showcase; do
  if ! grep -Eq "^$member v[^ ]+ \\(.*/iced/crates/$member\\)( \\(\\*\\))?\$" <<<"$inverse"; then
    echo "Iced inverse dependency tree is missing $member" >&2
    printf '%s\n' "$inverse" >&2
    exit 1
  fi
done

if scan_manifest_leaks ratcore/Cargo.toml subwayrat meteorite >/tmp/rats-iced-manifest-leaks.txt; then
  echo "Iced dependency declaration leaked outside the Iced packages:" >&2
  cat /tmp/rats-iced-manifest-leaks.txt >&2
  exit 1
fi

if rg -n '^[[:space:]]*(pub[[:space:]]+)?use[[:space:]]+iced(_runtime|_widgets)?(::|;)|iced(_runtime|_widgets)?::(Element|Task|Subscription|Event|Theme|window|Renderer|user_interface)' \
  ratcore/src subwayrat/crates meteorite/crates \
  -g '*.rs' -g '!target' >/tmp/rats-iced-source-leaks.txt; then
  echo "Iced framework type leaked into an existing source tree:" >&2
  cat /tmp/rats-iced-source-leaks.txt >&2
  exit 1
fi

echo "Iced dependency boundary passed: exact audited git revision and features; native graph terminates in iced-widgets and iced-showcase"
