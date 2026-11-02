# Folio reader (experimental)

A Rats Iced reader for the Pixel 9 Pro Fold, built as the replacement path for
the existing GPUI Folio app. The first slice runs on Android and on the host:

- a library shelf seeded with a bundled EPUB;
- an EPUB 3 reader with spine parsing, publisher CSS, chapter turns, and coarse
  page turns;
- four reading themes (Paper, Sepia, Night, Black);
- reading positions persisted through Folio's `library.json` and locator model;
- a host test suite for the shelf, paging, chapter boundaries, and themes.

`engine/` is the pure Folio EPUB engine extracted from
`~/git/epub-gpui/rust/src` (Apache-2.0; see `engine/LICENSE-APACHE` and
`engine/README.md`). It has no GPUI, Android, or Iced dependency and its 43
tests pass unchanged. `app/` is the Iced UI and the custom Android runner.

## Host

```sh
export PATH="$HOME/.rustup/toolchains/1.96.1-x86_64-unknown-linux-gnu/bin:$PATH"
cd mobile/folio/engine && cargo test
cd ../app && cargo test
cargo run
```

`FOLIO_ROOT` selects the data directory; `FOLIO_OPEN=sample.epub` starts
directly in the sample book. The host build uses the Iced fork pinned by the
workspace.

## Android

The development package is `ch.robitzs.rats.reader`; it is not the Play cutover
package and does not replace installed Folio yet.

```sh
export ANDROID_HOME="$HOME/.cache/android-sdk"
export ANDROID_NDK_HOME=/path/to/android-ndk-r29
export JAVA_HOME=/path/to/openjdk
tools/build-mobile-folio-reader-android.sh --install --device <serial>
```

The APK is a NativeActivity with the Rust `libfolio_reader.so`; there is no
Gradle or Java code. The runner is `app/src/android.rs`, adapted from the Iced
showcase: wgpu surface, tiny-skia rendering, touch mapping, and the Folio view.

Verified on the Pixel 9 Pro Fold (outer display): the shelf opens, the sample
book renders, page turns and chapter turns work, Paper/Black themes apply, and
the position survives the app process (library.json). The inner display and
iOS are not verified here.

## Limits

- No document picker or import UI yet; only the bundled sample and EPUBs placed
  in `<internal files>/books/` are listed.
- Pagination is block-based (five blocks per page), not pixel-accurate
  typesetting.
- Inline bold/italic spans, images, links, hyphenation, and covers are not
  rendered yet.
- iOS has no Iced backend and cannot be built on this Linux host; it is not
  claimed as supported.
