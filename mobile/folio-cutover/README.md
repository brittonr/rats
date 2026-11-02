# Folio package cutover

This directory prepares the Iced Folio reader to take over Folio's permanent
Google Play identity. The default build still packages the Rats Iced showcase;
pass `--reader` to package `mobile/folio/app`, which is an EPUB reader with
Folio's library schema. Do not publish the reader preview until the gaps below
close.

## Identity

| Item | Value |
| --- | --- |
| Package | `ch.robitzs.folio` (permanent; never change after publishing) |
| Label | `Folio` |
| Version | `0.1.0` / code `2` (`mobile/folio-cutover/version.env`; raise the code per upload) |
| SDK | min `30`, target `36`, compile `36` |
| ABI | `arm64-v8a` |
| Native library | `libiced_showcase_mobile.so` (default) or `libfolio_reader.so` (`--reader`) |
| Launcher icon | Folio adaptive icon (`res/mipmap/ic_launcher.xml`, `#2F5F9E` background, book foreground) |
| AAB signer | Folio upload key `~/.config/folio/upload-keystore.p12`, alias `upload`; certificate fingerprint pinned in `version.env` |
| Debug APK signer | `~/.android/debug.keystore` |

`--reader` adds the Java `MainActivity` (`classes.dex`) that implements the
Storage Access Framework picker; the default showcase has no Java code.

`targetSdkVersion 36` is the Play requirement for updates from 31 Aug 2026.
Platform 36 (`platforms/android-36/android.jar`) must be installed in
`ANDROID_HOME`.

## Build

```bash
export ANDROID_HOME="$HOME/.cache/rats-android-sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/29.0.14206865"
export JAVA_HOME=/path/to/jdk-21

tools/build-mobile-folio-android.sh --apk --reader
tools/build-mobile-folio-android.sh --aab --reader

# Default showcase mode remains available without --reader.
```

Artifacts are written under `target/folio-cutover/`:

- `folio-debug.apk` — debug-signed, installable on a new device. Never use it
  to update a Play installation; Play's app-signing key differs from the upload
  key. `--install` refuses if `ch.robitzs.folio` is already present.
- `folio-<version>-<code>.aab` — upload-key-signed Play App Bundle, validated
  with `bundletool` and `jarsigner`.

The default showcase AAB contains no dex (`android:hasCode="false"`). The
`--reader` AAB contains `base/dex/classes.dex` and
`android:hasCode="true"`; only reader mode uses `MainActivity`. The
native library is stored uncompressed with 16 KB page alignment.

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
4. The reader preview requests INTERNET for user-configured catalog sources and
   allows cleartext for the private/tailnet addresses the engine accepts. Keep
   that boundary and revisit the Play data-safety answers before promotion.

## Reader preview

`mobile/folio/app` now supplies:

- the extracted pure engine (`mobile/folio/engine`, Apache-2.0), including the
  Folio `library.json`/`books/`/`covers/` schema;
- a shelf with generated covers, Storage Access Framework import,
  Bookshelf/calibre catalog downloads, and Bookshelf position exchange;
- EPUB spine/chapter parsing, images, inline styles, Literata, themes, type
  sizing, contents jumps, paged and swipe turning, and persisted positions.

The reader preview AAB was built and validated under `ch.robitzs.folio` with
`--aab --reader`; it is not an upload candidate yet.

## Blocking gaps before a real replacement

- SAF folder sync, Calibre position exchange, background sync, and scheduled
  source refresh remain.
- Bookmark/link/hyphenation/list-marker/foldable-specific layouts remain.
- Pagination is block-based and coarse; it is not pixel-accurate Folio
  typesetting.
- The Play listing, screenshots, privacy policy, and data-safety answers still
  describe the existing Folio app. They must be audited against the reader's
  actual behavior before promotion.
- An upgrade from the latest Play Folio must be tested on the same package to
  prove `files/library.json`, `files/books/*.epub`, covers, and positions survive.

Close those gaps, then rebuild this AAB under the unchanged identity.
