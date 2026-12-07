#!/usr/bin/env bash
# Build and optionally install the Rats Workbench Android application.
#
# Iced is a native winit/wgpu application, so this uses cargo-ndk-style
# environment variables directly and packages a NativeActivity APK with the
# Android build tools. It does not use dx or Gradle.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_DIR="$ROOT/mobile/iced-workbench-mobile"
PACKAGE="ch.robitzs.rats.workbench"
ACTIVITY="$PACKAGE/android.app.NativeActivity"
LIB_NAME="iced_workbench_mobile"
EX_DATAERR=65

TARGET="aarch64-linux-android"
INSTALL=0
VERIFY=0
DEVICE=""

usage() {
  cat <<'USAGE'
Usage: tools/build-mobile-workbench-android.sh [options]

Build the Rats Workbench for Android.

Options:
  --target <triple>   Rust target triple (default: aarch64-linux-android)
  --install           Install the signed debug APK on --device
  --verify            Launch on --device, require foreground focus, and fail on
                      fatal logcat output (implies --install)
  --device <serial>   adb serial for --install/--verify
  -h, --help          Show this help

Required environment:
  ANDROID_HOME        Android SDK root (platform 35, build-tools 35.0.0)
  ANDROID_NDK_HOME    Android NDK root
  JAVA_HOME           JDK 17+ root (jar is used for APK assembly)

Optional environment:
  MOBILE_WORKBENCH_CARGO_TARGET_DIR  Cargo target root
                                (default: CARGO_TARGET_DIR, then
                                 target/mobile-workbench-android-cargo)
  MOBILE_WORKBENCH_KEYSTORE     debug signing keystore
                                (default: ~/.android/debug.keystore)
USAGE
}

die() {
  printf 'mobile-workbench-android: %s\n' "$*" >&2
  exit "$EX_DATAERR"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target)
      [[ $# -ge 2 ]] || die "--target requires a triple"
      TARGET="$2"
      shift 2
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

command -v cargo >/dev/null 2>&1 || die "cargo is not on PATH"
[[ -n "${ANDROID_HOME:-}" ]] || die "ANDROID_HOME is not set"
[[ -n "${ANDROID_NDK_HOME:-}" ]] || die "ANDROID_NDK_HOME is not set"
[[ -n "${JAVA_HOME:-}" ]] || die "JAVA_HOME is not set"
[[ -d "$ANDROID_HOME/platforms/android-35" ]] || die "$ANDROID_HOME has no platforms/android-35"
[[ -d "$ANDROID_HOME/build-tools/35.0.0" ]] || die "$ANDROID_HOME has no build-tools/35.0.0"
[[ -d "$ANDROID_NDK_HOME" ]] || die "$ANDROID_NDK_HOME does not exist"
[[ -x "$JAVA_HOME/bin/java" ]] || die "$JAVA_HOME/bin/java does not exist"
[[ -x "$JAVA_HOME/bin/jar" ]] || die "$JAVA_HOME/bin/jar does not exist"

BT="$ANDROID_HOME/build-tools/35.0.0"
AAPT2="$BT/aapt2"
ZIPALIGN="$BT/zipalign"
APKSIGNER="$BT/apksigner"
[[ -x "$AAPT2" ]] || die "missing $AAPT2"
[[ -x "$ZIPALIGN" ]] || die "missing $ZIPALIGN"
[[ -x "$APKSIGNER" ]] || die "missing $APKSIGNER"
export PATH="$JAVA_HOME/bin:$PATH"

NDK_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_DIR="${MOBILE_WORKBENCH_CARGO_TARGET_DIR:-${CARGO_TARGET_DIR:-$ROOT/target/mobile-workbench-android-cargo}}"
TARGET_UPPER="$(printf '%s' "$TARGET" | tr '[:lower:]-' '[:upper:]_')"
case "$TARGET" in
  aarch64-linux-android) CLANG_PREFIX="aarch64-linux-android"; ABI="arm64-v8a" ;;
  x86_64-linux-android) CLANG_PREFIX="x86_64-linux-android"; ABI="x86_64" ;;
  armv7-linux-androideabi) CLANG_PREFIX="armv7a-linux-androideabi"; ABI="armeabi-v7a" ;;
  i686-linux-android) CLANG_PREFIX="i686-linux-android"; ABI="x86" ;;
  *) die "unsupported Android target: $TARGET" ;;
esac
LINKER="$NDK_BIN/${CLANG_PREFIX}24-clang"
[[ -x "$LINKER" ]] || die "missing NDK linker $LINKER"
export "CARGO_TARGET_${TARGET_UPPER}_LINKER=$LINKER"
export "CC_${TARGET//-/_}=$LINKER"
export "AR_${TARGET//-/_}=$NDK_BIN/llvm-ar"

printf 'mobile-workbench-android: target=%s cargo_target=%s\n' "$TARGET" "$CARGO_TARGET_DIR"

(
  cd "$APP_DIR"
  cargo build --locked --release --target "$TARGET"
)

SO="$CARGO_TARGET_DIR/$TARGET/release/lib$LIB_NAME.so"
[[ -f "$SO" ]] || die "built library not found: $SO"

WORK="$CARGO_TARGET_DIR/mobile-workbench-android-apk"
rm -rf "$WORK"
mkdir -p "$WORK/lib/$ABI"
cp "$SO" "$WORK/lib/$ABI/"
cat > "$WORK/AndroidManifest.xml" <<'MANIFEST'
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="ch.robitzs.rats.workbench">
    <uses-sdk android:minSdkVersion="24" android:targetSdkVersion="35" />
    <application android:label="Rats Workbench" android:hasCode="false" android:debuggable="true" android:extractNativeLibs="true">
        <activity android:name="android.app.NativeActivity"
            android:exported="true"
            android:configChanges="orientation|keyboardHidden|screenSize|screenLayout|uiMode"
            android:theme="@android:style/Theme.NoTitleBar.Fullscreen">
            <meta-data android:name="android.app.lib_name" android:value="iced_workbench_mobile" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
MANIFEST

(
  cd "$WORK"
  "$AAPT2" link -I "$ANDROID_HOME/platforms/android-35/android.jar" \
    --manifest AndroidManifest.xml -o base.apk \
    --min-sdk-version 24 --target-sdk-version 35
  "$JAVA_HOME/bin/jar" uf0 base.apk "lib/$ABI/lib$LIB_NAME.so"
  "$ZIPALIGN" -p -f 4 base.apk aligned.apk
  KEYSTORE="${MOBILE_WORKBENCH_KEYSTORE:-$HOME/.android/debug.keystore}"
  [[ -f "$KEYSTORE" ]] || die "debug keystore not found: $KEYSTORE"
  "$APKSIGNER" sign --ks "$KEYSTORE" --ks-pass pass:android \
    --key-pass pass:android --ks-key-alias androiddebugkey \
    --out workbench-debug.apk aligned.apk
)

APK="$WORK/workbench-debug.apk"
"$AAPT2" dump badging "$APK" | grep -E "^package:|^sdkVersion:|^targetSdkVersion:|^native-code:|^application-label:" || true
printf 'mobile-workbench-android: apk=%s\n' "$APK"

if [[ "$INSTALL" -eq 0 ]]; then
  exit 0
fi

ADB="$ANDROID_HOME/platform-tools/adb"
[[ -x "$ADB" ]] || ADB="$(command -v adb || true)"
[[ -n "$ADB" ]] || die "adb is not available"
"$ADB" -s "$DEVICE" get-state >/dev/null 2>&1 || die "adb device $DEVICE is not available"

"$ADB" -s "$DEVICE" install -r -t "$APK"
"$ADB" -s "$DEVICE" shell am force-stop "$PACKAGE"
"$ADB" -s "$DEVICE" logcat -c
"$ADB" -s "$DEVICE" shell am start -W -n "$ACTIVITY"

if [[ "$VERIFY" -eq 1 ]]; then
  sleep 6
  FOCUS="$("$ADB" -s "$DEVICE" shell dumpsys window | grep -E 'mCurrentFocus|mFocusedApp' | head -n 1 || true)"
  case "$FOCUS" in
    *"$PACKAGE"*) ;;
    *) die "app is not focused after launch: $FOCUS" ;;
  esac
  if "$ADB" -s "$DEVICE" logcat -d -v brief | grep -E 'FATAL EXCEPTION|panicked at|AndroidRuntime.*FATAL'; then
    die "fatal runtime output found in logcat"
  fi
  printf 'mobile-workbench-android: verified foreground package=%s focus=%s\n' "$PACKAGE" "$FOCUS"
fi
