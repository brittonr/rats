#!/usr/bin/env bash
# Build and optionally install the Iced Folio reader on Android without Gradle.
#
# This is the development package (ch.robitzs.rats.reader), not the Play cutover
# package. It packages the Rust cdylib directly into a NativeActivity APK.
#
# Usage: tools/build-mobile-folio-reader-android.sh [--install] [--device SERIAL]
#        [--target aarch64-linux-android|x86_64-linux-android]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP="$ROOT/mobile/folio/app"
MANIFEST="$APP/AndroidManifest.xml"
TARGET="aarch64-linux-android"
ABI="arm64-v8a"
LIB="folio_reader"
INSTALL=0
DEVICE="${ANDROID_SERIAL:-}"

usage() {
  cat >&2 <<'USAGE'
Usage: tools/build-mobile-folio-reader-android.sh [options]

  --install           Install the APK on the selected device.
  --device SERIAL     adb serial for --install (default: ANDROID_SERIAL or the only device).
  --target TARGET     aarch64-linux-android (default) or x86_64-linux-android.
  -h, --help          Show this help.

Requires ANDROID_HOME, ANDROID_NDK_HOME, and JAVA_HOME. The NDK linkers must
exist below $ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/.
USAGE
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --install) INSTALL=1; shift ;;
    --device) DEVICE="${2:?--device needs a serial}"; shift 2 ;;
    --target) TARGET="${2:?--target needs a Rust target}"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown option: $1" >&2; usage; exit 2 ;;
  esac
done

die() { printf 'mobile-folio-reader: %s\n' "$*" >&2; exit 65; }

[[ -n "${ANDROID_HOME:-}" ]] || die "ANDROID_HOME is not set"
[[ -n "${ANDROID_NDK_HOME:-}" ]] || die "ANDROID_NDK_HOME is not set"
[[ -n "${JAVA_HOME:-}" ]] || die "JAVA_HOME is not set"
[[ -x "$JAVA_HOME/bin/java" ]] || die "missing $JAVA_HOME/bin/java"
[[ -x "$JAVA_HOME/bin/jar" ]] || die "missing $JAVA_HOME/bin/jar"
export PATH="$JAVA_HOME/bin:$PATH"

BT="${ANDROID_BUILD_TOOLS:-$ANDROID_HOME/build-tools/35.0.0}"
AJ="${ANDROID_PLATFORM_JAR:-$ANDROID_HOME/platforms/android-35/android.jar}"
AAPT2="$BT/aapt2"
ZIPALIGN="$BT/zipalign"
APKSIGNER="$BT/apksigner"
D8="$BT/d8"
JAVAC="$JAVA_HOME/bin/javac"
[[ -x "$AAPT2" && -x "$ZIPALIGN" && -x "$APKSIGNER" && -x "$D8" && -x "$JAVAC" ]] ||
  die "missing aapt2/zipalign/apksigner/d8/javac"
[[ -f "$AJ" ]] || die "missing $AJ"

NDK_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
case "$TARGET" in
  aarch64-linux-android) ABI="arm64-v8a" ;;
  x86_64-linux-android) ABI="x86_64" ;;
  *) die "unsupported Android target: $TARGET" ;;
esac
LINKER="$NDK_BIN/${TARGET}24-clang"
[[ -x "$LINKER" ]] || die "missing NDK linker $LINKER"

TARGET_UPPER="$(tr 'a-z-' 'A-Z_' <<<"$TARGET")"
TARGET_UNDER="${TARGET//-/_}"
export "CARGO_TARGET_${TARGET_UPPER}_LINKER=$LINKER"
export "CC_${TARGET_UNDER}=$LINKER"
export "AR_${TARGET_UNDER}=$NDK_BIN/llvm-ar"
export CARGO_TARGET_DIR="${MOBILE_FOLIO_READER_TARGET_DIR:-$ROOT/target/mobile-folio-reader-cargo}"

WORK="${MOBILE_FOLIO_READER_WORK:-$ROOT/target/mobile-folio-reader-apk}"
rm -rf "$WORK/apk-lib"
mkdir -p "$WORK/apk-lib/lib/$ABI" "$CARGO_TARGET_DIR"
WORK="$(cd "$WORK" && pwd)"
CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"

printf 'mobile-folio-reader: package=%s target=%s lib=%s\n' \
  "ch.robitzs.rats.reader" "$TARGET" "$LIB"
(
  cd "$APP"
  cargo build --locked --release --lib --target "$TARGET"
)
SO="$CARGO_TARGET_DIR/$TARGET/release/lib$LIB.so"
[[ -f "$SO" ]] || die "built library not found: $SO"
cp "$SO" "$WORK/apk-lib/lib/$ABI/"

rm -rf "$WORK/classes" "$WORK/dex" "$WORK/unsigned.apk" "$WORK/aligned.apk" "$WORK/folio-reader.apk"
mkdir -p "$WORK/classes" "$WORK/dex"
"$JAVAC" -source 8 -target 8 -Xlint:-options -classpath "$AJ" \
  -d "$WORK/classes" "$APP"/android/*.java
mapfile -t class_files < <(find "$WORK/classes" -name '*.class' -print)
[[ "${#class_files[@]}" -gt 0 ]] || die "javac produced no classes"
"$D8" --release --min-api 24 --lib "$AJ" --output "$WORK/dex" "${class_files[@]}"
python3 "$APP/prepare-about.py" "$WORK/assets" 0.1.0 1 "$TARGET"
"$AAPT2" link -I "$AJ" --manifest "$MANIFEST" -o "$WORK/unsigned.apk" \
  -A "$WORK/assets" \
  --min-sdk-version 24 --target-sdk-version 35 \
  --version-code 1 --version-name 0.1.0
(
  cd "$WORK/apk-lib"
  "$JAVA_HOME/bin/jar" uf0 "$WORK/unsigned.apk" "lib/$ABI/lib$LIB.so"
)
(
  cd "$WORK/dex"
  "$JAVA_HOME/bin/jar" uf0 "$WORK/unsigned.apk" classes.dex
)
"$ZIPALIGN" -P 16 -f 4 "$WORK/unsigned.apk" "$WORK/aligned.apk"
KEYSTORE="${MOBILE_FOLIO_READER_DEBUG_KEYSTORE:-$HOME/.android/debug.keystore}"
[[ -f "$KEYSTORE" ]] || die "debug keystore not found: $KEYSTORE"
"$APKSIGNER" sign --ks "$KEYSTORE" --ks-pass pass:android \
  --key-pass pass:android --ks-key-alias androiddebugkey \
  --out "$WORK/folio-reader.apk" "$WORK/aligned.apk"
"$AAPT2" dump badging "$WORK/folio-reader.apk" | grep -E '^package:|^native-code:' || true
printf 'mobile-folio-reader: apk=%s\n' "$WORK/folio-reader.apk"
printf '%s  %s\n' "$(sha256sum "$WORK/folio-reader.apk" | cut -d' ' -f1)" "$WORK/folio-reader.apk"

if [[ "$INSTALL" -eq 1 ]]; then
  adb="${ANDROID_HOME}/platform-tools/adb"
  [[ -x "$adb" ]] || adb="$(command -v adb || true)"
  [[ -n "$adb" ]] || die "adb is not available"
  if [[ -z "$DEVICE" ]]; then
    mapfile -t devices < <(timeout 10 "$adb" devices | awk 'NR>1 && $2=="device" {print $1}')
    [[ "${#devices[@]}" -eq 1 ]] || die "select a device with --device or ANDROID_SERIAL"
    DEVICE="${devices[0]}"
  fi
  timeout 90 "$adb" -s "$DEVICE" install -r "$WORK/folio-reader.apk"
  timeout 10 "$adb" -s "$DEVICE" shell am force-stop ch.robitzs.rats.reader
  timeout 15 "$adb" -s "$DEVICE" shell am start -n ch.robitzs.rats.reader/.MainActivity
  sleep 2
  timeout 10 "$adb" -s "$DEVICE" shell dumpsys activity activities |
    grep -m1 'topResumedActivity=.*ch.robitzs.rats.reader' ||
    die "reader did not become the resumed activity"
  echo "mobile-folio-reader: launched on $DEVICE"
fi
