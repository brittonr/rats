# Folio package cutover

This directory prepares the Iced Android shell to take over Folio's permanent
Google Play identity. It is a **package/identity cutover profile**, not an EPUB
reader. The current shell is the Rats Iced showcase; do not publish it as a
Folio update until the reading features and data migration below are in place.

## Identity

| Item | Value |
| --- | --- |
| Package | `ch.robitzs.folio` (permanent; never change after publishing) |
| Label | `Folio` |
| Version | `0.1.0` / code `2` (`mobile/folio-cutover/version.env`; raise the code per upload) |
| SDK | min `30`, target `36`, compile `36` |
| ABI | `arm64-v8a` |
| Native library | `libiced_showcase_mobile.so` |
| Launcher icon | Folio adaptive icon (`res/mipmap/ic_launcher.xml`, `#2F5F9E` background, book foreground) |
| AAB signer | Folio upload key `~/.config/folio/upload-keystore.p12`, alias `upload`; certificate fingerprint pinned in `version.env` |
| Debug APK signer | `~/.android/debug.keystore` |

`targetSdkVersion 36` is the Play requirement for updates from 31 Aug 2026.
Platform 36 (`platforms/android-36/android.jar`) must be installed in
`ANDROID_HOME`.

## Build

```bash
export ANDROID_HOME="$HOME/.cache/rats-android-sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/29.0.14206865"
export JAVA_HOME=/path/to/jdk-21

tools/build-mobile-folio-android.sh --apk
tools/build-mobile-folio-android.sh --aab
```

Artifacts are written under `target/folio-cutover/`:

- `folio-debug.apk` — debug-signed, installable on a new device. Never use it
  to update a Play installation; Play's app-signing key differs from the upload
  key. `--install` refuses if `ch.robitzs.folio` is already present.
- `folio-<version>-<code>.aab` — upload-key-signed Play App Bundle, validated
  with `bundletool` and `jarsigner`.

The AAB contains no dex; the application is a `NativeActivity` with
`android:hasCode="false"` and no Java code. The native library is stored
uncompressed with 16 KB page alignment.

`FOLIO_BUNDLETOOL_JAR` selects a bundletool jar. Otherwise the script downloads
`bundletool-all-1.18.3.jar` into `~/.cache/rats-android-sdk/tools/` and verifies
its pinned SHA-256.

## Play cutover sequence

See [PLAY_CUTOVER.md](PLAY_CUTOVER.md) for the full listing, data-safety,
rollback, and upgrade checklist.

1. Raise `VERSION_CODE` in `version.env` for every upload.
2. Build the AAB, run `bundletool validate`, and upload to the existing Folio
   Play listing (Play App Signing keeps the installed app signature).
3. Put the release on internal testing first. The package id is the same, so a
   Play-installed Folio keeps its private app data directory; test an upgrade
   from the latest Play build before promoting.
4. The current shell has no permission requests and no network use. The final
   Folio shell must add INTERNET only for the user-configured sync features.

## Blocking gap before a real replacement

The package shell is ready; the reading product is not.

- No EPUB picker/import, bookshelf, cover extraction, reader, pagination,
  typography, themes, positions, bookmarks, or foldable layouts.
- Folio's persisted data (`files/library.json`, `files/books/*.epub`,
  `files/covers/*.png`) is compatible only if the final application reads the
  same schema. The current Iced showcase ignores it and renders its own gallery.
- Folio's pure engine lives in `~/git/epub-gpui/rust` (`book`, `xhtml`, `css`,
  `doc`, `cfi`, `library`, `sync`, `bookshelf`, `calibre`, `catalog`). A
  replacement should reuse or extract those modules rather than reimplement the
  EPUB container and position formats.
- The Play listing, screenshots, privacy policy, and data-safety answers still
  describe the EPUB reader. Do not reuse them for the showcase.

A functional replacement must land those features first, then rebuild this AAB
under the same identity.
