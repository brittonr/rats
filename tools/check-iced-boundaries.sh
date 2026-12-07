#!/usr/bin/env bash
# Iced dependency boundary rail.
#
# Enforces r[iced_native_renderer.boundary] and r[iced_native_renderer.support_window]:
#   * the audited exact Iced release and feature set (docs/iced-native-renderer.md);
#   * Iced, Winit, Softbuffer, and the Wayland client reachable only from the Iced renderer
#     packages and the cross-surface Workbench conformance harness;
#   * no Iced manifest entry or framework type in Ratcore, Subwayrat, or Meteorite.
#   * every fork commit classified in docs/iced-fork-delta.md.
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
# Folio is a standalone workspace that consumes the same audited pin. It may
# enable the image codecs its covers need; no other feature is audited.
FOLIO_MANIFEST="mobile/folio/app/Cargo.toml"
FOLIO_EXTRA_ICED_FEATURES="image"
# The Android Iced showcase is a standalone mobile workspace that must keep
# the single audited pin as well.
SHOWCASE_MOBILE_MANIFEST="mobile/iced-showcase-mobile/Cargo.toml"
# The fork delta is audited against this pinned range. Every commit in the
# range must appear as a row in docs/iced-fork-delta.md.
FORK_BASE_REV="74ac7fc6b9772dbf75d9c312b94daa25989db13a"
FORK_HEAD_REV="12964902550c35bd984d7628d646cd8190a92af6"
FORK_COMMITS="$FORK_HEAD_REV"
FORK_DELTA_DOC="docs/iced-fork-delta.md"
# cargo tree marks an already-printed node with a trailing " (*)".
ICED_MEMBER_PATTERN='\(.*/(iced/crates/[^/]+|crates/rats-workbench-conformance)\)( \(\*\))?$'

# validate_iced_requirement LINE: succeeds only for the exact audited requirement.
validate_iced_requirement() {
  local line="$1" features
  [[ "$line" == *'default-features = false'* ]] || return 1
  [[ "$line" == *"git = \"$EXPECTED_ICED_GIT\""* ]] || return 1
  [[ "$line" == *"rev = \"$EXPECTED_ICED_REV\""* ]] || return 1
  features="$(sed -nE 's/.*features = \[([^]]*)\].*/\1/p' <<<"$line" | tr -d ' "' | tr ',' '\n' | sort | tr '\n' ' ' | sed -E 's/ $//')"
  [[ "$features" == "$EXPECTED_ICED_FEATURES" ]]
}

# manifest_iced_line MANIFEST: prints the `iced = ...` requirement line.
manifest_iced_line() {
  rg -n '^[[:space:]]*iced = ' "$1" | head -1 | cut -d: -f2-
}

# manifest_field LINE NAME: prints the first quoted value for NAME.
manifest_field() {
  sed -nE "s/.*[[:space:]]$2 = \"([^\"]*)\".*/\1/p" <<<"$1" | head -1
}

# validate_folio_iced_requirement LINE: Folio must keep the audited pin and
# feature set, plus only the image codec feature it uses for covers.
validate_folio_iced_requirement() {
  local line="$1" feature extra allowed=0 features
  [[ "$line" == *'default-features = false'* ]] || return 1
  [[ "$line" == *"git = \"$EXPECTED_ICED_GIT\""* ]] || return 1
  [[ "$line" == *"rev = \"$EXPECTED_ICED_REV\""* ]] || return 1
  features="$(sed -nE 's/.*features = \[([^]]*)\].*/\1/p' <<<"$line" | tr -d ' "' | tr ',' '\n' | sort -u)"
  while IFS= read -r feature; do
    [[ -z "$feature" ]] && continue
    allowed=0
    for extra in $EXPECTED_ICED_FEATURES $FOLIO_EXTRA_ICED_FEATURES; do
      [[ "$feature" == "$extra" ]] && allowed=1
    done
    [[ "$allowed" == 1 ]] || return 1
  done <<<"$features"
  for extra in $EXPECTED_ICED_FEATURES; do
    grep -Fxq "$extra" <<<"$features" || return 1
  done
}

# compare_folio_iced_pin ROOT_MANIFEST FOLIO_MANIFEST: fails naming both
# manifests and both revisions when the standalone Folio workspace drifts.
compare_folio_iced_pin() {
  local root_manifest="$1" folio_manifest="$2" root_line folio_line
  local root_git root_rev folio_git folio_rev status=0
  if [[ ! -f "$root_manifest" ]]; then
    echo "Iced boundary: missing root manifest $root_manifest" >&2
    return 1
  fi
  if [[ ! -f "$folio_manifest" ]]; then
    echo "Iced boundary: missing Folio manifest $folio_manifest" >&2
    return 1
  fi
  root_line="$(manifest_iced_line "$root_manifest")"
  folio_line="$(manifest_iced_line "$folio_manifest")"
  root_git="$(manifest_field "$root_line" git)"
  root_rev="$(manifest_field "$root_line" rev)"
  folio_git="$(manifest_field "$folio_line" git)"
  folio_rev="$(manifest_field "$folio_line" rev)"
  if [[ -z "$folio_line" ]]; then
    echo "Iced boundary: $folio_manifest declares no iced requirement; expected $root_git rev $root_rev" >&2
    return 1
  fi
  if ! validate_iced_requirement "$root_line"; then
    echo "Iced boundary: $root_manifest is not the audited requirement" >&2
    return 1
  fi
  if [[ "$folio_git" != "$root_git" || "$folio_rev" != "$root_rev" ]]; then
    echo "Iced boundary: Folio Iced pin does not match the root workspace pin" >&2
    echo "  root:  $root_manifest: $root_git rev $root_rev" >&2
    echo "  folio: $folio_manifest: ${folio_git:-<missing>} rev ${folio_rev:-<missing>}" >&2
    status=1
  fi
  if ! validate_folio_iced_requirement "$folio_line"; then
    echo "Iced boundary: $folio_manifest does not use the audited feature set plus only $FOLIO_EXTRA_ICED_FEATURES" >&2
    status=1
  fi
  return "$status"
}

# compare_showcase_mobile_iced_pin ROOT_MANIFEST PACKAGE_MANIFEST: fails naming
# both manifests and both revisions when the standalone mobile Iced showcase
# workspace drifts from the single audited pin.
compare_showcase_mobile_iced_pin() {
  local root_manifest="$1" package_manifest="$2" root_line package_line
  local root_git root_rev package_git package_rev status=0
  if [[ ! -f "$root_manifest" ]]; then
    echo "Iced boundary: missing root manifest $root_manifest" >&2
    return 1
  fi
  if [[ ! -f "$package_manifest" ]]; then
    echo "Iced boundary: missing Iced showcase manifest $package_manifest" >&2
    return 1
  fi
  root_line="$(manifest_iced_line "$root_manifest")"
  package_line="$(manifest_iced_line "$package_manifest")"
  root_git="$(manifest_field "$root_line" git)"
  root_rev="$(manifest_field "$root_line" rev)"
  package_git="$(manifest_field "$package_line" git)"
  package_rev="$(manifest_field "$package_line" rev)"
  if [[ -z "$package_line" ]]; then
    echo "Iced boundary: $package_manifest declares no iced requirement; expected $root_git rev $root_rev" >&2
    return 1
  fi
  if ! validate_iced_requirement "$root_line"; then
    echo "Iced boundary: $root_manifest is not the audited requirement" >&2
    return 1
  fi
  if [[ "$package_git" != "$root_git" || "$package_rev" != "$root_rev" ]]; then
    echo "Iced boundary: Iced showcase Iced pin does not match the root workspace pin" >&2
    echo "  root:      $root_manifest: $root_git rev $root_rev" >&2
    echo "  showcase:  $package_manifest: ${package_git:-<missing>} rev ${package_rev:-<missing>}" >&2
    status=1
  fi
  if ! validate_iced_requirement "$package_line"; then
    echo "Iced boundary: $package_manifest is not the audited requirement" >&2
    status=1
  fi
  return "$status"
}

# scan_manifest_leaks PATH...: prints matches and succeeds when an Iced
# requirement is declared in any scanned manifest.
scan_manifest_leaks() {
  rg -n '^[[:space:]]*iced([_-][a-z_]+)?([[:space:]]*=|\.)' "$@" \
    -g 'Cargo.toml' -g '!target' -g '!.cairn/archive'
}

# validate_fork_delta_table DOC: requires the fork audit page to name the
# pinned range and to list every pinned fork commit exactly once.
validate_fork_delta_table() {
  local doc="$1" expected actual missing unknown
  if [[ ! -f "$doc" ]]; then
    echo "Iced boundary: missing fork audit page $doc" >&2
    return 1
  fi
  if ! grep -Fq "$FORK_BASE_REV" "$doc"; then
    echo "Iced boundary: $doc omits the pinned upstream base $FORK_BASE_REV" >&2
    return 1
  fi
  if ! grep -Fq "$FORK_HEAD_REV" "$doc"; then
    echo "Iced boundary: $doc omits the pinned fork head $FORK_HEAD_REV" >&2
    return 1
  fi
  actual="$(sed -nE 's/^\|[[:space:]]*`([0-9a-f]{40})`.*/\1/p' "$doc" | sort -u)"
  expected="$(printf '%s\n' $FORK_COMMITS | sort -u)"
  missing="$(comm -23 <(printf '%s\n' "$expected") <(printf '%s\n' "$actual"))"
  if [[ -n "$missing" ]]; then
    echo "Iced boundary: $doc omits fork commit(s):" >&2
    printf '%s\n' "$missing" >&2
    return 1
  fi
  unknown="$(comm -13 <(printf '%s\n' "$expected") <(printf '%s\n' "$actual"))"
  if [[ -n "$unknown" ]]; then
    echo "Iced boundary: $doc lists commit(s) outside the pinned range:" >&2
    printf '%s\n' "$unknown" >&2
    return 1
  fi
}

if [[ "${1:-}" == "--self-test" ]]; then
  fail() { echo "iced boundary self-test failed: $1" >&2; exit 1; }
  good='iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["advanced", "fira-sans", "tiny-skia", "thread-pool", "wayland", "x11"] }'
  validate_iced_requirement "$good" || fail "the audited requirement was rejected"
  reordered='iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["x11", "wayland", "thread-pool", "tiny-skia", "fira-sans", "advanced"] }'
  validate_iced_requirement "$reordered" || fail "feature order must not matter"
  folio_good='iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["advanced", "fira-sans", "image", "tiny-skia", "thread-pool", "wayland", "x11"] }'
  validate_folio_iced_requirement "$folio_good" || fail "the audited Folio requirement was rejected"
  while IFS='|' read -r label bad; do
    if validate_folio_iced_requirement "$bad"; then
      fail "accepted an unaudited Folio requirement: $label"
    fi
  done <<'FOLIO_FIXTURES'
wrong revision|iced = { git = "https://github.com/ibaryshnikov/iced", rev = "deadbeef", default-features = false, features = ["advanced", "fira-sans", "image", "tiny-skia", "thread-pool", "wayland", "x11"] }
unaudited feature|iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["advanced", "fira-sans", "image", "tiny-skia", "thread-pool", "wayland", "wgpu", "x11"] }
missing audited feature|iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", default-features = false, features = ["advanced", "fira-sans", "image", "tiny-skia", "thread-pool", "x11"] }
default features|iced = { git = "https://github.com/ibaryshnikov/iced", rev = "1296490", features = ["advanced", "fira-sans", "image", "tiny-skia", "thread-pool", "wayland", "x11"] }
FOLIO_FIXTURES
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
  mkdir -p "$scratch/pin/root" "$scratch/pin/folio" "$scratch/pin/showcase" "$scratch/leaks"
  pin_root="$scratch/pin/root/Cargo.toml"
  pin_folio="$scratch/pin/folio/Cargo.toml"
  pin_showcase="$scratch/pin/showcase/Cargo.toml"
  printf '[package]\nname = "root"\n\n[dependencies]\n%s\n' "$good" >"$pin_root"
  printf '[package]\nname = "folio"\n\n[dependencies]\n%s\n' "$folio_good" >"$pin_folio"
  printf '[package]\nname = "showcase"\n\n[dependencies]\n%s\n' "$good" >"$pin_showcase"
  if ! compare_folio_iced_pin "$pin_root" "$pin_folio"; then
    fail "matching Folio and root pins were rejected"
  fi
  if ! compare_showcase_mobile_iced_pin "$pin_root" "$pin_showcase"; then
    fail "matching Iced showcase and root pins were rejected"
  fi
  printf '[package]\nname = "folio"\n\n[dependencies]\n%s\n' \
    'iced = { git = "https://github.com/ibaryshnikov/iced", rev = "deadbeef", default-features = false, features = ["advanced", "fira-sans", "image", "tiny-skia", "thread-pool", "wayland", "x11"] }' \
    >"$pin_folio"
  if compare_folio_iced_pin "$pin_root" "$pin_folio" >"$scratch/pin.log" 2>&1; then
    fail "a divergent Folio Iced pin was accepted"
  fi
  grep -Fq "$pin_root" "$scratch/pin.log" || fail "divergent pin diagnostic omitted the root manifest"
  grep -Fq "$pin_folio" "$scratch/pin.log" || fail "divergent pin diagnostic omitted the Folio manifest"
  grep -Fq "rev $EXPECTED_ICED_REV" "$scratch/pin.log" || fail "divergent pin diagnostic omitted the root revision"
  grep -Fq "rev deadbeef" "$scratch/pin.log" || fail "divergent pin diagnostic omitted the Folio revision"
  printf '[package]\nname = "showcase"\n\n[dependencies]\n%s\n' \
    'iced = { git = "https://github.com/ibaryshnikov/iced", rev = "deadbeef", default-features = false, features = ["advanced", "fira-sans", "tiny-skia", "thread-pool", "wayland", "x11"] }' \
    >"$pin_showcase"
  if compare_showcase_mobile_iced_pin "$pin_root" "$pin_showcase" >"$scratch/showcase-pin.log" 2>&1; then
    fail "a divergent Iced showcase pin was accepted"
  fi
  grep -Fq "$pin_root" "$scratch/showcase-pin.log" || fail "divergent showcase pin diagnostic omitted the root manifest"
  grep -Fq "$pin_showcase" "$scratch/showcase-pin.log" || fail "divergent showcase pin diagnostic omitted the showcase manifest"
  grep -Fq "rev $EXPECTED_ICED_REV" "$scratch/showcase-pin.log" || fail "divergent showcase pin diagnostic omitted the root revision"
  grep -Fq "rev deadbeef" "$scratch/showcase-pin.log" || fail "divergent showcase pin diagnostic omitted the showcase revision"
  fork_doc="$scratch/iced-fork-delta.md"
  printf 'base %s head %s\n' "$FORK_BASE_REV" "$FORK_HEAD_REV" >"$fork_doc"
  if validate_fork_delta_table "$fork_doc" >"$scratch/fork.log" 2>&1; then
    fail "a fork audit page missing the pinned commit was accepted"
  fi
  grep -Fq "$FORK_HEAD_REV" "$scratch/fork.log" || fail "omitted-commit diagnostic omitted the commit"
  printf '| `%s` | fork | mixed |\n' "$FORK_HEAD_REV" >>"$fork_doc"
  validate_fork_delta_table "$fork_doc" || fail "the complete fork audit page was rejected"
  mkdir -p "$scratch/leaks/member"
  printf '[package]\nname = "member"\n\n[dependencies]\niced = "0.14"\n' >"$scratch/leaks/member/Cargo.toml"
  scan_manifest_leaks "$scratch/leaks" >/dev/null || fail "an Iced manifest outside the Iced packages was not detected"
  mkdir -p "$scratch/leaks/clean"
  printf '[package]\nname = "clean"\n\n[dependencies]\nserde = "1"\n' >"$scratch/leaks/clean/Cargo.toml"
  rm "$scratch/leaks/member/Cargo.toml"
  if scan_manifest_leaks "$scratch/leaks" >/dev/null; then fail "flagged a manifest with no Iced entry"; fi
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

# The standalone Folio workspace must consume the exact same pin, and its
# Android runner may not select another revision.
if ! compare_folio_iced_pin Cargo.toml "$FOLIO_MANIFEST"; then
  exit 1
fi
# The standalone mobile Iced showcase must keep the same single pin.
if ! compare_showcase_mobile_iced_pin Cargo.toml "$SHOWCASE_MOBILE_MANIFEST"; then
  exit 1
fi
# Every commit in the pinned fork range must stay classified in the audit page.
if ! validate_fork_delta_table "$FORK_DELTA_DOC"; then
  exit 1
fi
folio_iced_winit="$(rg -n '^iced_winit = ' "$FOLIO_MANIFEST" | head -1 | cut -d: -f2-)"
if [[ "$(manifest_field "$folio_iced_winit" git)" != "$EXPECTED_ICED_GIT" || "$(manifest_field "$folio_iced_winit" rev)" != "$EXPECTED_ICED_REV" ]]; then
  echo "Folio iced_winit requirement must use $EXPECTED_ICED_GIT rev $EXPECTED_ICED_REV" >&2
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

if scan_manifest_leaks ratcore/Cargo.toml subwayrat meteorite mobile/folio/engine >/tmp/rats-iced-manifest-leaks.txt; then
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

if rg -n '^[[:space:]]*(pub[[:space:]]+)?use[[:space:]]+iced(_runtime|_widgets)?(::|;)|iced(_runtime|_widgets)?::(Element|Task|Subscription|Event|Theme|window|Renderer|user_interface)' \
  mobile/folio/engine \
  -g '*.rs' -g '!target' >/tmp/rats-folio-engine-iced-leaks.txt; then
  echo "Iced framework type leaked into the Folio engine:" >&2
  cat /tmp/rats-folio-engine-iced-leaks.txt >&2
  exit 1
fi

echo "Iced dependency boundary passed: exact audited git revision and features; native graph terminates in iced-widgets and iced-showcase"
