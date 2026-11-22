# Folio Play cutover checklist

The Iced reader candidate keeps Folio's package identity. Local validation is
not Play approval or permission to replace an installation. See the
[listing draft](PLAY_LISTING.md) for what this build can promise.

## Artifact and identity

- Build with `tools/build-mobile-folio-android.sh --aab --reader`. A showcase
  build cannot use the upload key. Save the candidate and the three SHA-256
  hashes printed by the build (bundle and two native libraries).
- [x] Verify `bundletool validate`, `jarsigner -verify`, and the signer pinned in
  `version.env`. The upload key signs the AAB; Play App Signing signs the
  installed APKs. Never upload the debug APK.
- [x] Check `ch.robitzs.folio`, `minSdk=30`, `targetSdk=36`, code/name, not debuggable,
  `hasCode=true`, reader `MainActivity`, foreground `AudioService`, offline
  About assets, `base/dex/classes.dex`, and the `arm64-v8a` and `x86_64` libraries.
  Check 16 KiB ELF load segments and APK ZIP alignment on both ABI split sets.
- [ ] Confirm the next unused version code across all tracks in Play Console.
      Local candidate `0.1.0` / code `2` is newer than the archived code-1
      build; that does not prove Play still has code `2` available.

## Play Console and listing

- [ ] Replace GPUI screenshots with captures from the candidate on the cover
      and inner displays; verify copy against this build. Keep the old listing
      intact while that build is still shipping.
- [ ] Publish this version's [privacy policy](../folio/app/about/PRIVACY.md) at
      an unauthenticated URL, compare the served text to the app's policy, and
      use that URL for the new release. **Settings → About** works offline.
- [x] Include the [embedded icon notices](../folio/app/about/fonts/Iced-Icons-OFL.txt).
      The six non-logo outlines match Font Awesome 4; the Iced mark comes
      from Iced. About includes the OFL, attribution and Iced licence and the
      generator rejects a changed font pending review.
- [ ] Review [Data safety](https://support.google.com/googleplay/android-developer/answer/10787469)
      for every active artifact. Folio runs no developer collection endpoint,
      analytics or ad SDK, but optional sync sends title identifiers, file
      metadata and positions to user-configured destinations. Audio requests
      include the edition SHA, voice and chapter. Android's selected offline
      TTS engine receives sentence text on-device. Review **Files and docs**
      and **App activity** for the optional exchanges; user-directed sharing
      exceptions do not make all transfers encrypted or exempt from collection
      disclosure. Plain HTTP for a local/tailnet address is not encrypted.
- [ ] Declare [foreground media playback](https://support.google.com/googleplay/android-developer/answer/13392821).
      Use case: the reader explicitly starts EPUB narration. If deferred,
      narration doesn't start; if interrupted, it pauses and resumes from the
      saved place. Record a video starting **Audio → Listen here**, locking the
      phone, pausing in Android's media controls and using **Read here**.
- [ ] Confirm Play accepts [target API 36](https://support.google.com/googleplay/android-developer/answer/11926878)
      and the artifact on the internal test track. Do not promote from local
      bundle validation alone.

For a reviewer, no account or external service is required: the bundled
sample opens offline. The Android voice requires an installed offline English
voice; a [test pack](../folio/app/android-test/LISTENING.md) covers listening
without a server or system voice download.

## Upgrade and rollback

- [ ] Repeat the upgrade on a test Fold using the latest Play-signed Folio and
      the internal-test update. No uninstall or app-data clear. Verify a real
      imported book, saved place, bookmarks, covers and a previously granted
      sync folder. Run the [offline listening handoff](../folio/app/android-test/LISTENING.md)
      on both display sizes; check media buttons and screen-off playback.
- [ ] Decide whether to accept the [remaining parity gaps](README.md#differences-from-the-gpui-build)
      before a staged production rollout. Keep the prior AAB and release
      sources. A rollback to the old reader must have a new higher version
      code and must read the library written by the replacement.

Never install the debug-signed `ch.robitzs.folio` APK over the Play app; the
build script refuses when the package is already installed. For a local
upgrade rehearsal only, extract device splits from the archived GPUI AAB and
the reader AAB with `bundletool` and the same test signing key. Install the
former on an isolated emulator, import an EPUB and save a position away from
the start, then `install-multiple -r` the candidate splits. Compare the book
and cover SHA-256 and the saved locator; reopen the book to check the passage.
This exercises the storage and code migration, not Play App Signing.

The x86_64 emulator rehearsal used code 1 (GPUI) → code 2 (Iced). An
imported EPUB named `sample.epub`, its generated cover, and the saved
chapter-two locator survived without clearing app data. Keeping that file
name in the fixture catches a collision with the Iced reader's bundled sample.
The final code-2 split set was installed over the rehearsed app and its
installed APK digests matched the splits extracted from the candidate.

## Data boundary

Android retains the package's app-private data on a same-signer version
upgrade. The reader reuses the existing layout:

```text
files/library.json
files/books/*.epub
files/covers/
```

using the engine extracted from `~/git/epub-gpui/rust` (`book`, `xhtml`, `css`,
`doc`, `cfi`, `library`, `sync`, `bookshelf`, `calibre`, `catalog`). The sample
is seeded only when no book named `sample.epub` already exists. Audio adds
pack/cache files and settings, not a second position index. Do not use a reader
installed under `dev.epubgpui.folio` or `ch.robitzs.rats.reader` as proof of a
same-package Play upgrade; those are different application IDs.
