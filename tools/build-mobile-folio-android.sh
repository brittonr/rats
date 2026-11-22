#!/usr/bin/env bash
# Build the Rats Iced shell under Folio's permanent Play identity.
#
# The showcase is APK-only. Only the Iced EPUB reader may be signed for Play.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FOLIO_DIR="$ROOT/mobile/folio-cutover"
APP_DIR="$ROOT/mobile/iced-showcase-mobile"
EX_DATAERR=65
WORK="${MOBILE_FOLIO_WORK:-$ROOT/target/folio-cutover}"
MODE=""
READER=0
INSTALL=0
DEVICE=""
VERSION_CODE_OVERRIDE=""
VERSION_NAME_OVERRIDE=""

usage() {
  cat <<'USAGE'
Usage: tools/build-mobile-folio-android.sh --apk | --aab [options]

Build the Rats Iced shell (or reader with --reader) under Folio's package identity.

Modes (choose at least one):
  --apk               Build a debug-signed installable APK
  --aab               Build the signed Play App Bundle (requires --reader and upload key)
  --reader            Package the Iced EPUB reader instead of the showcase

Options:
  --install           Install the debug APK on --device (APK mode only)
  --device <serial>   adb serial for --install
  --version-code <n>  Override VERSION_CODE from mobile/folio-cutover/version.env
  --version-name <s>  Override VERSION_NAME
  -h, --help          Show this help

Required environment:
  ANDROID_HOME        SDK root with platforms/android-<COMPILE_SDK> and
                      build-tools/35.0.0 (or newer 35.x)
  ANDROID_NDK_HOME    NDK root
  JAVA_HOME           JDK 17+ (jar, jarsigner, keytool)
  FOLIO_UPLOAD_KEYSTORE        AAB upload key (default ~/.config/folio/upload-keystore.p12)
  FOLIO_UPLOAD_PASSWORD_FILE   its password (default: keystore path with .pass)

Optional:
  FOLIO_BUNDLETOOL_JAR      bundletool-all-1.18.3.jar path; downloaded to the
                            Android cache when absent
  MOBILE_FOLIO_CARGO_TARGET_DIR  cargo target root
  MOBILE_FOLIO_WORK         artifact and packaging work directory
  FOLIO_UPLOAD_KEY_ALIAS    upload key alias (default upload)
  MOBILE_FOLIO_DEBUG_KEYSTORE    debug APK signer (default ~/.android/debug.keystore)
USAGE
}

die() {
  printf 'mobile-folio: %s\n' "$*" >&2
  exit "$EX_DATAERR"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --apk) MODE="${MODE:+$MODE }apk"; shift ;;
    --aab) MODE="${MODE:+$MODE }aab"; shift ;;
    --reader) READER=1; shift ;;
    --install) INSTALL=1; shift ;;
    --device) [[ $# -ge 2 ]] || die "--device requires an adb serial"; DEVICE="$2"; shift 2 ;;
    --version-code) [[ $# -ge 2 ]] || die "--version-code requires a value"; VERSION_CODE_OVERRIDE="$2"; shift 2 ;;
    --version-name) [[ $# -ge 2 ]] || die "--version-name requires a value"; VERSION_NAME_OVERRIDE="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) die "unknown argument: $1 (see --help)" ;;
  esac
done

[[ -n "$MODE" ]] || { usage >&2; exit 64; }
if [[ "$MODE" == *aab* && "$READER" -ne 1 ]]; then
  die "--aab requires --reader; the showcase is not a Play update"
fi
if [[ "$INSTALL" -eq 1 ]]; then
  [[ "$MODE" == *apk* ]] || die "--install requires --apk"
  [[ -n "$DEVICE" ]] || die "--install requires --device <serial>"
fi

# shellcheck source=mobile/folio-cutover/version.env
set -a
source "$FOLIO_DIR/version.env"
set +a
VERSION_CODE="${VERSION_CODE_OVERRIDE:-$VERSION_CODE}"
VERSION_NAME="${VERSION_NAME_OVERRIDE:-$VERSION_NAME}"

command -v cargo >/dev/null 2>&1 || die "cargo is not on PATH"
[[ -n "${ANDROID_HOME:-}" ]] || die "ANDROID_HOME is not set"
[[ -n "${ANDROID_NDK_HOME:-}" ]] || die "ANDROID_NDK_HOME is not set"
[[ -n "${JAVA_HOME:-}" ]] || die "JAVA_HOME is not set"
[[ -x "$JAVA_HOME/bin/java" ]] || die "$JAVA_HOME/bin/java does not exist"
[[ -x "$JAVA_HOME/bin/jar" ]] || die "$JAVA_HOME/bin/jar does not exist"
[[ -x "$JAVA_HOME/bin/jarsigner" ]] || die "$JAVA_HOME/bin/jarsigner does not exist"
export PATH="$JAVA_HOME/bin:$PATH"

AJ="$ANDROID_HOME/platforms/android-$COMPILE_SDK/android.jar"
[[ -f "$AJ" ]] || die "missing $AJ (install Android platform $COMPILE_SDK)"
BT="$ANDROID_HOME/build-tools/35.0.0"
AAPT2="$BT/aapt2"
ZIPALIGN="$BT/zipalign"
APKSIGNER="$BT/apksigner"
D8="$BT/d8"
JAVAC="$JAVA_HOME/bin/javac"
[[ -x "$AAPT2" ]] || die "missing $AAPT2"
[[ -x "$ZIPALIGN" ]] || die "missing $ZIPALIGN"
[[ -x "$APKSIGNER" ]] || die "missing $APKSIGNER"
[[ -x "$D8" ]] || die "missing $D8"
[[ -x "$JAVAC" ]] || die "missing $JAVAC"

NDK_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_DIR="${MOBILE_FOLIO_CARGO_TARGET_DIR:-${CARGO_TARGET_DIR:-$ROOT/target/mobile-folio-cargo}}"

build_native() (
  local target="$1" linker="$NDK_BIN/${1}24-clang" upper under
  [[ -x "$linker" ]] || die "missing NDK linker $linker"
  upper="$(tr 'a-z-' 'A-Z_' <<<"$target")"
  under="${target//-/_}"
  cd "$APP_DIR"
  env "CARGO_TARGET_${upper}_LINKER=$linker" "CC_${under}=$linker" \
    "AR_${under}=$NDK_BIN/llvm-ar" cargo build --locked --release --lib --target "$target"
)

APP_ACTIVITY="android.app.NativeActivity"
HAS_CODE="false"
READER_PERMISSIONS=""
READER_SERVICES=""
READER_BACK=""
CLEARTEXT="false"
EXTRACT_NATIVE="true"
CONFIG_CHANGES="orientation|keyboardHidden|screenSize|screenLayout|uiMode"
if [[ "$READER" -eq 1 ]]; then
  APP_DIR="$ROOT/mobile/folio/app"
  LIB_NAME=folio_reader
  LIB_PACKAGE=folio-reader
  APP_ACTIVITY="ch.robitzs.rats.reader.MainActivity"
  HAS_CODE="true"
  READER_PERMISSIONS='<uses-permission android:name="android.permission.INTERNET" />
    <uses-permission android:name="android.permission.FOREGROUND_SERVICE" />
    <uses-permission android:name="android.permission.FOREGROUND_SERVICE_MEDIA_PLAYBACK" />
    <uses-permission android:name="android.permission.WAKE_LOCK" />
    <queries><intent><action android:name="android.intent.action.TTS_SERVICE" /></intent></queries>'
  READER_SERVICES='<uses-library android:name="androidx.window.extensions" android:required="false" />
        <service android:name="ch.robitzs.rats.reader.AudioService"
        android:exported="false" android:foregroundServiceType="mediaPlayback" />
        <activity android:name="ch.robitzs.rats.reader.AboutActivity"
            android:exported="false" android:process=":about"
            android:theme="@android:style/Theme.Material.Light.NoActionBar" />'
  READER_BACK='android:enableOnBackInvokedCallback="true"'
  CLEARTEXT="true"
  EXTRACT_NATIVE="false"
  CONFIG_CHANGES+='|density|smallestScreenSize'
fi

prepare_reader_dex() {
  local work="$1"
  rm -rf "$work/classes" "$work/dex"
  mkdir -p "$work/classes" "$work/dex"
  "$JAVAC" -source 8 -target 8 -Xlint:-options -classpath "$AJ" \
    -d "$work/classes" "$APP_DIR"/android/*.java
  mapfile -t class_files < <(find "$work/classes" -name '*.class' -print)
  [[ "${#class_files[@]}" -gt 0 ]] || die "javac produced no reader classes"
  "$D8" --release --min-api "$MIN_SDK" --lib "$AJ" --output "$work/dex" "${class_files[@]}"
}

printf 'mobile-folio: app=%s version=%s (%s) sdk=%s..%s mode=%s\n' \
  "$APP_ID" "$VERSION_NAME" "$VERSION_CODE" "$MIN_SDK" "$TARGET_SDK" "$([[ "$READER" -eq 1 ]] && echo reader || echo showcase)"

mkdir -p "$WORK" "$CARGO_TARGET_DIR"
WORK="$(cd "$WORK" && pwd)"
CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
build_native aarch64-linux-android
SO="$CARGO_TARGET_DIR/aarch64-linux-android/release/lib$LIB_NAME.so"
[[ -f "$SO" ]] || die "built library not found: $SO"
X86_SO=""
if [[ "$READER" -eq 1 && "$MODE" == *aab* ]]; then
  build_native x86_64-linux-android
  X86_SO="$CARGO_TARGET_DIR/x86_64-linux-android/release/lib$LIB_NAME.so"
  [[ -f "$X86_SO" ]] || die "built library not found: $X86_SO"
fi

write_manifest() {
  local path="$1" debuggable="$2"
  cat >"$path" <<MANIFEST
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="$APP_ID">
    $READER_PERMISSIONS
    <uses-sdk android:minSdkVersion="$MIN_SDK" android:targetSdkVersion="$TARGET_SDK" />
    <application
        android:label="@string/app_name"
        android:icon="@mipmap/ic_launcher"
        android:roundIcon="@mipmap/ic_launcher"
        android:hasCode="$HAS_CODE"
        android:usesCleartextTraffic="$CLEARTEXT"
        android:extractNativeLibs="$EXTRACT_NATIVE"
        android:allowBackup="false"
        android:supportsRtl="true"
        $READER_BACK
        $debuggable
        android:theme="@android:style/Theme.NoTitleBar.Fullscreen">
        $READER_SERVICES
        <activity
            android:name="$APP_ACTIVITY"
            android:exported="true"
            android:configChanges="$CONFIG_CHANGES"
            android:theme="@android:style/Theme.NoTitleBar.Fullscreen">
            <meta-data android:name="android.app.lib_name" android:value="$LIB_NAME" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
MANIFEST
}

build_apk() {
  local work="$WORK/apk"
  rm -rf "$work"
  mkdir -p "$work"
  local assets=()
  if [[ "$READER" -eq 1 ]]; then
    python3 "$APP_DIR/prepare-about.py" "$work/assets" "$VERSION_NAME" "$VERSION_CODE" aarch64-linux-android
    assets=(-A "$work/assets")
  fi
  "$AAPT2" compile --dir "$FOLIO_DIR/res" -o "$work/res.zip"
  write_manifest "$work/AndroidManifest-debug.xml" 'android:debuggable="true"'
  local unsigned="$work/folio-debug-unsigned.apk"
  local aligned="$work/folio-debug-aligned.apk"
  local apk="$WORK/folio-debug.apk"
  "$AAPT2" link -I "$AJ" --manifest "$work/AndroidManifest-debug.xml" \
    -o "$unsigned" "${assets[@]}" "$work/res.zip" \
    --min-sdk-version "$MIN_SDK" --target-sdk-version "$TARGET_SDK" \
    --version-code "$VERSION_CODE" --version-name "$VERSION_NAME"
  mkdir -p "$work/apk-lib/lib/arm64-v8a"
  cp "$SO" "$work/apk-lib/lib/arm64-v8a/"
  (
    cd "$work/apk-lib"
    "$JAVA_HOME/bin/jar" uf0 "$unsigned" "lib/arm64-v8a/lib$LIB_NAME.so"
  )
  if [[ "$READER" -eq 1 ]]; then
    prepare_reader_dex "$work"
    (
      cd "$work/dex"
      "$JAVA_HOME/bin/jar" uf0 "$unsigned" classes.dex
    )
  fi
  "$ZIPALIGN" -P 16 -f 4 "$unsigned" "$aligned"
  KEYSTORE="${MOBILE_FOLIO_DEBUG_KEYSTORE:-$HOME/.android/debug.keystore}"
  [[ -f "$KEYSTORE" ]] || die "debug keystore not found: $KEYSTORE"
  "$APKSIGNER" sign --ks "$KEYSTORE" --ks-pass pass:android \
    --key-pass pass:android --ks-key-alias androiddebugkey \
    --out "$apk" "$aligned"
  "$AAPT2" dump badging "$apk" | grep -E "^package:|^sdkVersion:|^targetSdkVersion:|^native-code:|^application-label:" || true
  printf 'mobile-folio: apk=%s\n' "$apk"
  printf '%s  %s\n' "$(sha256sum "$apk" | cut -d' ' -f1)" "$apk"
  if [[ "$INSTALL" -eq 1 ]]; then
    local adb="$ANDROID_HOME/platform-tools/adb"
    [[ -x "$adb" ]] || adb="$(command -v adb || true)"
    [[ -n "$adb" ]] || die "adb is not available"
    timeout 10 "$adb" -s "$DEVICE" get-state >/dev/null 2>&1 || die "adb device $DEVICE is not available"
    local packages
    packages="$(timeout 10 "$adb" -s "$DEVICE" shell pm list packages "$APP_ID")" || die "cannot inspect installed packages"
    if grep -qx "package:$APP_ID" <<< "${packages//$'\r'/}"; then
      die "refusing to install the debug-signed APK over an existing $APP_ID; back up and uninstall it manually, or use a different device"
    fi
    timeout 90 "$adb" -s "$DEVICE" install -t "$apk"
  fi
}

ensure_bundletool() {
  local version="1.18.3"
  local sha="a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29"
  local jar="${FOLIO_BUNDLETOOL_JAR:-$HOME/.cache/rats-android-sdk/tools/bundletool-all-$version.jar}"
  if [[ ! -f "$jar" ]]; then
    command -v curl >/dev/null 2>&1 || die "bundletool not found and curl is unavailable"
    mkdir -p "$(dirname "$jar")"
    curl -fsSL -o "$jar.tmp" \
      "https://github.com/google/bundletool/releases/download/$version/bundletool-all-$version.jar"
    local actual
    actual="$(sha256sum "$jar.tmp" | cut -d' ' -f1)"
    [[ "$actual" == "$sha" ]] || die "bundletool checksum mismatch: $actual"
    mv "$jar.tmp" "$jar"
  fi
  printf '%s\n' "$jar"
}

build_aab() {
  local keystore="${FOLIO_UPLOAD_KEYSTORE:-$HOME/.config/folio/upload-keystore.p12}"
  local password_file="${FOLIO_UPLOAD_PASSWORD_FILE:-${keystore%.*}.pass}"
  local alias="${FOLIO_UPLOAD_KEY_ALIAS:-upload}"
  [[ -f "$keystore" ]] || die "upload keystore not found: $keystore"
  [[ -f "$password_file" ]] || die "upload password file not found: $password_file"

  local work="$WORK/aab"
  rm -rf "$work"
  mkdir -p "$work"
  python3 "$APP_DIR/prepare-about.py" "$work/assets" "$VERSION_NAME" "$VERSION_CODE" \
    aarch64-linux-android x86_64-linux-android
  "$AAPT2" compile --dir "$FOLIO_DIR/res" -o "$work/res.zip"
  write_manifest "$work/AndroidManifest-release.xml" ""
  local linked="$work/linked.apk"
  "$AAPT2" link -I "$AJ" --manifest "$work/AndroidManifest-release.xml" \
    -o "$linked" -A "$work/assets" "$work/res.zip" --proto-format \
    --min-sdk-version "$MIN_SDK" --target-sdk-version "$TARGET_SDK" \
    --version-code "$VERSION_CODE" --version-name "$VERSION_NAME"

  local module="$work/module"
  rm -rf "$module"
  mkdir -p "$module/manifest" "$module/lib/arm64-v8a"
  (
    cd "$work"
    rm -rf linked
    mkdir linked
    unzip -q "$linked" -d linked
    mv linked/AndroidManifest.xml module/manifest/AndroidManifest.xml
    cp linked/resources.pb module/
    cp -r linked/res module/
    cp -r linked/assets module/
    cp "$SO" "module/lib/arm64-v8a/lib$LIB_NAME.so"
    prepare_reader_dex "$work"
    mkdir -p module/dex module/lib/x86_64
    cp "$work/dex/classes.dex" module/dex/classes.dex
    cp "$X86_SO" "module/lib/x86_64/lib$LIB_NAME.so"
    cd module
    "$JAVA_HOME/bin/jar" cfM "$work/base.zip" .
  )
  cat > "$work/BundleConfig.json" <<'JSON'
{
  "optimizations": {
    "splitsConfig": {"splitDimension": [{"value": "ABI"}, {"value": "SCREEN_DENSITY"}, {"value": "LANGUAGE"}]},
    "uncompressNativeLibraries": {"enabled": true, "alignment": "PAGE_ALIGNMENT_16K"}
  }
}
JSON
  local bundletool_jar
  bundletool_jar="$(ensure_bundletool)"
  local unsigned="$work/folio-unsigned.aab"
  local filename="folio-$VERSION_NAME-$VERSION_CODE.aab"
  local signed="$work/$filename"
  "$JAVA_HOME"/bin/java -jar "$bundletool_jar" build-bundle \
    --modules="$work/base.zip" --config="$work/BundleConfig.json" --output="$unsigned"
  "$JAVA_HOME/bin/jarsigner" -keystore "$keystore" -storetype PKCS12 \
    -storepass:file "$password_file" -sigalg SHA256withRSA -digestalg SHA-256 \
    -signedjar "$signed" "$unsigned" "$alias" >/dev/null
  "$JAVA_HOME/bin/jarsigner" -verify "$signed" > "$work/signature.txt"
  grep -q '^jar verified' "$work/signature.txt" || die "bundle signature does not verify"
  if [[ -n "${UPLOAD_CERT_SHA256:-}" ]]; then
    local actual_cert
    actual_cert="$("$JAVA_HOME/bin/keytool" -printcert -jarfile "$signed" 2>/dev/null \
      | awk '/SHA256:/ { print $2; exit }')"
    [[ "$actual_cert" == "$UPLOAD_CERT_SHA256" ]] \
      || die "bundle signer $actual_cert does not match Folio upload certificate $UPLOAD_CERT_SHA256"
  fi
  "$JAVA_HOME"/bin/java -jar "$bundletool_jar" validate --bundle="$signed" >/dev/null
  "$JAVA_HOME"/bin/java -jar "$bundletool_jar" dump manifest --bundle="$signed" > "$work/manifest.xml"
  grep -q "package=\"$APP_ID\"" "$work/manifest.xml" || die "bundle package mismatch"
  grep -q "versionCode=\"$VERSION_CODE\"" "$work/manifest.xml" || die "bundle versionCode mismatch"
  grep -q "versionName=\"$VERSION_NAME\"" "$work/manifest.xml" || die "bundle versionName mismatch"
  grep -q "minSdkVersion=\"$MIN_SDK\"" "$work/manifest.xml" || die "bundle minSdkVersion mismatch"
  grep -q "targetSdkVersion=\"$TARGET_SDK\"" "$work/manifest.xml" || die "bundle targetSdkVersion mismatch"
  if grep -q 'debuggable="true"' "$work/manifest.xml"; then die "bundle is debuggable"; fi
  local aab="$WORK/$filename"
  mv -f -- "$signed" "$aab"
  printf 'mobile-folio: aab=%s\n' "$aab"
  sha256sum "$aab" "$module/lib/arm64-v8a/lib$LIB_NAME.so" "$module/lib/x86_64/lib$LIB_NAME.so"
}

if [[ "$MODE" == *apk* ]]; then
  build_apk
fi
if [[ "$MODE" == *aab* ]]; then
  build_aab
fi
