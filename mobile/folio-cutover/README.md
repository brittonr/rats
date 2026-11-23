# Folio package cutover

This directory packages the Iced EPUB reader from `mobile/folio/app` under
Folio's permanent Google Play identity. `--aab --reader` builds the candidate;
the showcase is available only as a debug APK and cannot be signed for Play.
See the [cutover checklist](PLAY_CUTOVER.md) before uploading anything.

## Identity

| Item | Value |
| --- | --- |
| Package | `ch.robitzs.folio` (permanent; never change after publishing) |
| Label | `Folio` |
| Version | `0.1.0` / code `2` (`mobile/folio-cutover/version.env`; raise the code per upload) |
| SDK | min `30`, target `36`, compile `36` |
| ABI | AAB: `arm64-v8a` and `x86_64`; debug APK: `arm64-v8a` |
| Reader native library | `libfolio_reader.so` |
| Launcher icon | Folio adaptive icon (`res/mipmap/ic_launcher.xml`, `#2F5F9E` background, book foreground) |
| AAB signer | Folio upload key `~/.config/folio/upload-keystore.p12`, alias `upload`; certificate fingerprint pinned in `version.env` |
| Debug APK signer | `~/.android/debug.keystore` |

The reader includes a Java Activity for Storage Access Framework and a media
playback service. Privacy and licence notices are bundled under **Settings →
About**; the reader does not need a network connection to display them.

`targetSdkVersion 36` is the Play requirement for updates from 31 Aug 2026.
Platform 36 (`platforms/android-36/android.jar`) must be installed in
`ANDROID_HOME`. Install the `aarch64-linux-android` and `x86_64-linux-android`
Rust standard libraries, Python 3.11+, NDK r29 and build-tools 35.0.0.

## Build

```bash
ANDROID_HOME=/path/to/android-sdk ANDROID_NDK_HOME=/path/to/android-ndk-r29 \
  JAVA_HOME=/path/to/jdk-21 tools/build-mobile-folio-android.sh --apk --aab --reader
```

Artifacts are written under `target/folio-cutover/` (override with `MOBILE_FOLIO_WORK`):

- `folio-debug.apk` — debug-signed, installable on a new device. Never use it
  to update a Play installation; Play's app-signing key differs from the upload
  key. `--install` refuses if `ch.robitzs.folio` is already present.
- `folio-<version>-<code>.aab` — upload-key-signed Play App Bundle, validated
  with `bundletool` and `jarsigner`.

The AAB includes `base/dex/classes.dex` and 16 KiB-aligned, uncompressed
libraries in the device splits. The build checks the bundle manifest and
pinned upload certificate before publishing the file to the output directory,
then prints the bundle and native library SHA-256 hashes.

`FOLIO_BUNDLETOOL_JAR` selects a bundletool jar. Otherwise the script downloads
`bundletool-all-1.18.3.jar` into `~/.cache/rats-android-sdk/tools/` and verifies
its pinned SHA-256.

## Differences from the GPUI build

The [reader](../folio/README.md) shares the library schema and adds listening
with the same saved EPUB position. It syncs on resume, not on a background
schedule. Import is through the file picker rather than the file manager's
Open with action. It offers single and two-page layouts, not the old tabletop
control deck, and does not reproduce GPUI's page-turn animations or typesetting
exactly. Do not copy those claims or the old screenshots into the
[new listing](PLAY_LISTING.md). Test a Play-signed upgrade and Fold playback
before promotion, even if a locally signed emulator migration passed.
