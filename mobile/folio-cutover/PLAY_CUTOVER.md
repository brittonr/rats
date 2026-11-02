# Folio Play cutover checklist

Use this only after the reading features and data migration land. The package
identity is ready now; the current Iced shell is not an EPUB reader.

## Artifact and identity

- [ ] `mobile/folio-cutover/version.env`: `VERSION_CODE` greater than the last
      uploaded Play code (default here: `2`), `VERSION_NAME` in step with the
      listing.
- [ ] `tools/build-mobile-folio-android.sh --aab` succeeds.
- [ ] `bundletool validate` passes and the AAB manifest reports
      `package=ch.robitzs.folio`, `minSdk=30`, `targetSdk=36`, expected
      `versionCode`/`versionName`, and no `debuggable`.
- [ ] `jarsigner -verify` passes and `keytool -printcert -jarfile` reports the
      pinned `UPLOAD_CERT_SHA256` (`CN=Folio upload key, O=robitzs.ch`).
- [ ] The upload uses `~/.config/folio/upload-keystore.p12` (alias `upload`);
      Play App Signing keeps the installed Folio signature. Never upload the
      debug APK.
- [ ] `target/folio-cutover/folio-<version>-<code>.aab` is archived with its
      SHA-256 and native-library SHA-256.

## Listing material

The existing listing is the source of truth until the reader is implemented:
`~/git/epub-gpui/fastlane/metadata/android/en-US/` (title, short/full
description, changelogs, icon, feature graphic, phone/tablet screenshots) and
`~/git/epub-gpui/PRIVACY.md` (gist 28bdf89a0ab3c0106369a6dfcaf58933).
Do not replace those with the Iced showcase shots or description.

- [ ] Changelog describes the actual release; no feature the build lacks.
- [ ] Privacy policy still matches the shipping permissions and network use.
- [ ] Data safety answers match the shipping build. The current shell collects
      nothing and has no INTERNET permission; the final reader adds INTERNET
      only for user-configured folder/OPDS/calibre sync.
- [ ] Target 36 / min 30 accepted by Play Console.

## Upgrade and rollback

- [ ] Upload to internal testing first, then a staged rollout.
- [ ] Install the previous Play build, open a book, then upgrade to the
      candidate and verify the same package keeps `files/library.json`,
      `files/books/*.epub`, covers, and positions.
- [ ] Keep the prior AAB and the last Play build available for rollback. A
      version-code decrease cannot be uploaded; ship a new higher code instead.
- [ ] Never install the debug-signed `ch.robitzs.folio` APK over the Play app;
      the build script refuses when the package is already present.

## Data boundary

The package id is unchanged, so Android preserves app-private data across a
Play upgrade. The current shell does not read:

```text
files/library.json
files/books/*.epub
files/covers/*.png
```

A real cutover must read or migrate that schema. Folio's pure engine is in
`~/git/epub-gpui/rust` (`book`, `xhtml`, `css`, `doc`, `cfi`, `library`,
`sync`, `bookshelf`, `calibre`, `catalog`). Reuse or extract it rather than
inventing a second position/library format.
