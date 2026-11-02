#!/usr/bin/env bash
# Build the Meteorite mobile shell for Android, optionally install/verify it.
#
# This is deliberately outside tools/check-workspace.sh's Nix-managed cargo
# path: the Dioxus CLI, Android SDK/NDK, and JDK are host tools whose exact
# identities are recorded in docs/mobile-applications.md.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_DIR="$ROOT/mobile/met-showcase-mobile"
PACKAGE="ch.robitzs.rats.metshowcase"
ACTIVITY="$PACKAGE/dev.dioxus.main.MainActivity"
EX_DATAERR=65

TARGET="aarch64-linux-android"
PROFILE="debug"
INSTALL=0
VERIFY=0
DEVICE=""

usage() {
  cat <<'USAGE'
Usage: tools/build-mobile-android.sh [options]

Build the Meteorite showcase for Android with the Dioxus CLI.

Options:
  --target <triple>   Rust target triple (default: aarch64-linux-android)
  --release           Build the release profile (APK may be unsigned)
  --install           Install the debug APK on --device
  --verify            Launch on --device, require foreground focus, and fail on
                      fatal logcat output (implies --install)
  --device <serial>   adb serial for --install/--verify
  -h, --help          Show this help

Required environment:
  ANDROID_HOME        Android SDK root
  ANDROID_NDK_HOME    Android NDK root
  JAVA_HOME           JDK 17+ root
  dx                  Dioxus CLI 0.7.10 on PATH

Optional environment:
  MOBILE_ANDROID_CARGO_TARGET_DIR  Cargo target root (default: CARGO_TARGET_DIR,
                                   then target/mobile-android-cargo)
USAGE
}

die() {
  printf 'mobile-android: %s\n' "$*" >&2
  exit "$EX_DATAERR"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target)
      [[ $# -ge 2 ]] || die "--target requires a triple"
      TARGET="$2"
      shift 2
      ;;
    --release)
      PROFILE="release"
      shift
      ;;
    --install)
      INSTALL=1
      shift
      ;;
    --verify)
      INSTALL=1
      VERIFY=1
      shift
      ;;
    --device)
      [[ $# -ge 2 ]] || die "--device requires an adb serial"
      DEVICE="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      die "unknown argument: $1 (see --help)"
      ;;
  esac
done

if [[ "$INSTALL" -eq 1 ]]; then
  [[ -n "$DEVICE" ]] || die "--install and --verify require --device <serial>"
fi

command -v dx >/dev/null 2>&1 || die "dx is not on PATH (Dioxus CLI 0.7.10 required)"
DX_VERSION="$(dx --version)"
case "$DX_VERSION" in
  *0.7.10*) ;;
  *) die "dx 0.7.10 is required; found: $DX_VERSION" ;;
esac
[[ -n "${ANDROID_HOME:-}" ]] || die "ANDROID_HOME is not set"
[[ -n "${ANDROID_NDK_HOME:-}" ]] || die "ANDROID_NDK_HOME is not set"
[[ -n "${JAVA_HOME:-}" ]] || die "JAVA_HOME is not set"
[[ -d "$ANDROID_HOME/platforms/android-35" ]] || die "$ANDROID_HOME has no platforms/android-35"
[[ -d "$ANDROID_HOME/build-tools/35.0.0" ]] || die "$ANDROID_HOME has no build-tools/35.0.0"
[[ -d "$ANDROID_NDK_HOME" ]] || die "$ANDROID_NDK_HOME does not exist"
[[ -x "$JAVA_HOME/bin/java" ]] || die "$JAVA_HOME/bin/java does not exist"

export ANDROID_HOME ANDROID_NDK_HOME JAVA_HOME
export CARGO_TARGET_DIR="${MOBILE_ANDROID_CARGO_TARGET_DIR:-${CARGO_TARGET_DIR:-$ROOT/target/mobile-android-cargo}}"

printf 'mobile-android: dx=%s target=%s profile=%s cargo_target=%s\n' \
  "$DX_VERSION" "$TARGET" "$PROFILE" "$CARGO_TARGET_DIR"

BUILD_ARGS=(build --platform android --target "$TARGET")
if [[ "$PROFILE" == "release" ]]; then
  BUILD_ARGS+=(--release)
fi

(
  cd "$APP_DIR"
  dx "${BUILD_ARGS[@]}"
)

APK="$CARGO_TARGET_DIR/dx/meteorite/$PROFILE/android/app/app/build/outputs/apk/$PROFILE/app-$PROFILE.apk"
if [[ ! -f "$APK" ]]; then
  APK="$(find "$CARGO_TARGET_DIR/dx" "$APP_DIR/target/dx" \
    -path "*/outputs/apk/$PROFILE/app-*.apk" -type f 2>/dev/null | sort | tail -n 1 || true)"
fi
[[ -f "$APK" ]] || die "APK path is not a file: $APK"

AAPT2="$ANDROID_HOME/build-tools/35.0.0/aapt2"
if [[ -x "$AAPT2" ]]; then
  "$AAPT2" dump badging "$APK" | grep -E "^package:|^sdkVersion:|^targetSdkVersion:|^native-code:|^application-label:" || true
fi
printf 'mobile-android: apk=%s\n' "$APK"

if [[ "$INSTALL" -eq 0 ]]; then
  exit 0
fi

ADB="$ANDROID_HOME/platform-tools/adb"
[[ -x "$ADB" ]] || ADB="$(command -v adb || true)"
[[ -n "$ADB" ]] || die "adb is not available"

"$ADB" -s "$DEVICE" get-state >/dev/null 2>&1 || die "adb device $DEVICE is not available"

if [[ "$PROFILE" == "release" ]]; then
  die "release APKs are unsigned without [android.signing]; install a debug APK"
fi

"$ADB" -s "$DEVICE" install -r -t "$APK"
"$ADB" -s "$DEVICE" shell am force-stop "$PACKAGE"
"$ADB" -s "$DEVICE" logcat -c
"$ADB" -s "$DEVICE" shell am start -W -n "$ACTIVITY"

if [[ "$VERIFY" -eq 1 ]]; then
  sleep 5
  FOCUS="$("$ADB" -s "$DEVICE" shell dumpsys window | grep -E 'mCurrentFocus|mFocusedApp' | head -n 1 || true)"
  case "$FOCUS" in
    *"$PACKAGE"*) ;;
    *) die "app is not focused after launch: $FOCUS" ;;
  esac
  if "$ADB" -s "$DEVICE" logcat -d -v brief | grep -E 'FATAL EXCEPTION|panicked at|AndroidRuntime.*FATAL'; then
    die "fatal runtime output found in logcat"
  fi
  printf 'mobile-android: verified foreground package=%s focus=%s\n' "$PACKAGE" "$FOCUS"
fi
