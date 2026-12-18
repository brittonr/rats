#!/usr/bin/env bash
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

usage() {
  echo "usage: tools/run-host-portability-profile.sh <profile> <target> <grade> <receipt-tsv>" >&2
  exit 64
}
[[ "$#" -eq 4 ]] || usage
PROFILE="$1"
TARGET="$2"
GRADE="$3"
RECEIPTS="$4"

for command_name in cargo rustc git awk sort; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "missing direct-host prerequisite: $command_name" >&2
    exit 65
  }
done

PROFILES="docs/generated/host-portability-matrix/profiles.tsv"
REQUIREMENTS="docs/generated/host-portability-matrix/requirements.tsv"
[[ -f "$PROFILES" && -f "$REQUIREMENTS" ]] || {
  echo "generated portability profiles are missing" >&2
  exit 65
}
if ! awk -F '\t' -v profile="$PROFILE" -v target="$TARGET" -v grade="$GRADE" \
  'NR > 1 && $2 == profile && $3 == target && $4 == grade { found=1 } END { exit !found }' \
  "$REQUIREMENTS"; then
  echo "no maintained exact requirement for profile=$PROFILE target=$TARGET grade=$GRADE" >&2
  exit 64
fi

HOST_TARGET="$(rustc -vV | awk '/^host:/ {print $2}')"
METHOD="direct"
if [[ "$TARGET" != "wasm32-unknown-unknown" && "$HOST_TARGET" != "$TARGET" ]]; then
  if [[ "$GRADE" == "compile" && "${HOST_PORTABILITY_ALLOW_CROSS_COMPILE:-0}" == "1" ]]; then
    METHOD="cross-compile"
  else
    echo "matching host required: runner=$HOST_TARGET target=$TARGET grade=$GRADE" >&2
    exit 65
  fi
fi

PACKAGES=()
while IFS= read -r pkg; do
  [[ -n "$pkg" ]] && PACKAGES+=("$pkg")
done < <(
  awk -F '\t' -v profile="$PROFILE" 'NR > 1 && $1 == profile {print $3}' "$PROFILES" | sort -u
)
[[ "${#PACKAGES[@]}" -gt 0 ]] || {
  echo "profile has no packages: $PROFILE" >&2
  exit 65
}
PACKAGE_ARGS=()
for package in "${PACKAGES[@]}"; do
  PACKAGE_ARGS+=( -p "$package" )
done

run_compile() {
  local feature_args=()
  if [[ "$PROFILE" == "meteorite-components-wasm" ]]; then
    feature_args=(
      --features meteorite/web,met-overlay/web,met-widgets/web
    )
  fi
  cargo check --locked --target "$TARGET" "${PACKAGE_ARGS[@]}" "${feature_args[@]}"
}

run_native_tests() {
  local package
  local status=0
  for package in "${PACKAGES[@]}"; do
    if [[ "$package" == "rat-showcase" ]]; then
      cargo test --locked --target "$TARGET" -p "$package" || status=$?
    else
      cargo test --locked --target "$TARGET" -p "$package" --lib || status=$?
    fi
  done
  mkdir -p target/host-portability-tools
  rustc --edition=2024 --test tools/host-portability-host-semantics.rs \
    -o target/host-portability-tools/host-semantics || status=$?
  if [[ -x target/host-portability-tools/host-semantics ]]; then
    target/host-portability-tools/host-semantics || status=$?
  fi
  return "$status"
}

run_terminal_runtime() {
  cargo run --locked --manifest-path tools/host-portability-terminal-smoke/Cargo.toml \
    --bin rats-host-portability-terminal-smoke -- --parent
}

# Bounded native smoke of the Iced showcase on the window path the profile names. Linux uses the
# checked wrappers (X11 under Xvfb, or Wayland against the compositor in WAYLAND_DISPLAY) and
# compares the receipt with the checked one. Windows and macOS run the binary and validate the
# receipt it wrote, because the checked receipts belong to Linux.
run_iced_runtime() {
  local receipt="target/portability-receipts/iced-$PROFILE-$TARGET.json"
  mkdir -p "$(dirname "$receipt")"
  case "$TARGET" in
    x86_64-unknown-linux-gnu)
      local binary
      binary="$(cargo build --locked --target "$TARGET" -p iced-showcase --bin iced-showcase \
        --message-format=json-render-diagnostics \
        | sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' | tail -n 1)" || return $?
      [[ -x "$binary" ]] || { echo "iced-showcase binary was not built" >&2; return 1; }
      if [[ "$PROFILE" == "native-iced-wayland" ]]; then
        bash tools/run-iced-wayland-smoke.sh "$binary" "$receipt"
      else
        bash tools/run-iced-native-smoke.sh "$binary" "$receipt"
      fi
      ;;
    *)
      cargo run --locked --target "$TARGET" -p iced-showcase --bin iced-showcase -- \
        --smoke --receipt "$receipt" || return $?
      cargo run --locked --target "$TARGET" -p iced-showcase --bin iced-showcase -- \
        --validate-receipt "$receipt"
      ;;
  esac
}

run_browser_runtime() {
  case "$PROFILE" in
    ratzilla-web)
      ./tools/check-workspace.sh subwayrat-web
      ;;
    meteorite-web)
      ./tools/check-workspace.sh browser-accessibility-runtime
      ;;
    meteorite-showcase-web)
      ./tools/check-workspace.sh meteorite-showcase-web
      ;;
    *)
      echo "profile has no browser runtime command: $PROFILE" >&2
      return 64
      ;;
  esac
}

set +e
case "$GRADE" in
  compile) run_compile ;;
  native-host-test)
    if [[ "$HOST_TARGET" != "$TARGET" ]]; then
      echo "native tests require matching host" >&2
      command_status=65
    else
      run_native_tests
    fi
    ;;
  native-runtime-smoke)
    if [[ "$HOST_TARGET" != "$TARGET" ]]; then
      echo "native runtime requires a matching host: runner=$HOST_TARGET target=$TARGET" >&2
      command_status=65
    else
      case "$PROFILE" in
        native-terminal) run_terminal_runtime ;;
        native-iced | native-iced-wayland) run_iced_runtime ;;
        *)
          echo "profile has no native runtime command: $PROFILE" >&2
          command_status=64
          ;;
      esac
    fi
    ;;
  browser-runtime)
    if [[ "$TARGET" != "wasm32-unknown-unknown" ]]; then
      echo "browser runtime requires exact WASM target" >&2
      command_status=65
    else
      run_browser_runtime
    fi
    ;;
  *) usage ;;
esac
command_status="${command_status:-$?}"
set -e

STATE="passed"
if [[ "$command_status" -ne 0 ]]; then
  if [[ "$command_status" -eq 65 ]]; then
    STATE="blocked"
  else
    STATE="failed"
  fi
fi
SOURCE_REVISION="$(git rev-parse HEAD)"
SOURCE_HASH="$(bash tools/host-portability-source-hash.sh)"
RUSTC_RELEASE="$(rustc -vV | awk '/^release:/ {print $2}')"
TOOLCHAIN="rustc-${RUSTC_RELEASE//[^a-zA-Z0-9._-]/-}"
mkdir -p "$(dirname "$RECEIPTS")"
if [[ ! -f "$RECEIPTS" ]]; then
  printf 'schema\tid\tprofile\ttarget\trunner_host\tgrade\tmethod\tstate\tsource_revision\tsource_hash\tpackage_set_hash\tcommand\tcommand_hash\ttoolchain\tfreshness\tdiagnostic\tnon_claims\tbinding_hash\treserved\n' >"$RECEIPTS"
fi
ROW="$(cargo xtask matrix dump receipt-row \
  "$PROFILE" "$TARGET" "$HOST_TARGET" "$GRADE" "$METHOD" "$STATE" \
  "$SOURCE_REVISION" "$SOURCE_HASH" "$TOOLCHAIN")" || exit 1
if awk -F '\t' -v id="$(printf '%s' "$ROW" | cut -f2)" 'NR > 1 && $2 == id { found=1 } END { exit !found }' "$RECEIPTS"; then
  echo "receipt identity already exists in $RECEIPTS" >&2
  exit 1
fi
printf '%s\n' "$ROW" >>"$RECEIPTS"

if [[ "$command_status" -ne 0 ]]; then
  echo "portability profile non-passing: profile=$PROFILE target=$TARGET grade=$GRADE state=$STATE" >&2
  exit "$command_status"
fi
printf 'portability profile passed: profile=%s target=%s grade=%s runner=%s method=%s\n' \
  "$PROFILE" "$TARGET" "$GRADE" "$HOST_TARGET" "$METHOD"
