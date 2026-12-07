# Folio reader (experimental)

A Rats Iced reader for the Pixel 9 Pro Fold, built as the replacement path for
the existing GPUI Folio app. The first slice runs on Android and on the host:

- a cover grid with a bundled sample EPUB, reading-progress bars, and a
  dedicated Continue reading pane on wide windows;
- a Storage Access Framework import button that copies a chosen EPUB into the
  app's private `books/` directory;
- Bookshelf/calibre catalog sources and SAF folder sources in the settings
  panel; catalog EPUBs and Bookshelf/calibre positions are synced, while a
  folder uses Folio's `folio-positions.json` exchange; a first sync of at least
  20 books or 64 MiB asks for confirmation;
- native Android search and server-address dialogs, with catalog work running
  on a worker thread;
- an EPUB 3 reader with spine parsing, publisher CSS, chapter turns, coarse
  page turns, cover/in-chapter images, inline bold/italic/link styling, and
  Literata regular/bold/italic;
- a live display-settings sheet for typeface, type size, line spacing, margins,
  theme, system dark-mode override, text contrast, justification, book styles,
  images, language-specific hyphenation, paragraph indentation, swipe turns, tap zones,
  volume keys, keep-screen-on, and a clock/battery running head;
- shelf search, sort, unread filtering, source filters, one card per work with
  its copy count, a continue-reading card, per-source outcomes/removal, and
  book title/author overrides;
- system back closes the reader, contents, or settings instead of exiting;
- clickable internal EPUB links with a back history;
- per-page bookmarks in the contents panel;
- a table of contents with chapter jumps, horizontal swipe page turns, volume
  key turns, keep-screen-on, and single/auto/two-page spreads;
- four reading themes (Paper, Sepia, Night, Black), persisted in
  `library.json`;
- reading positions persisted as Folio locators;
- a host test suite for the shelf, paging, chapter boundaries, and themes.

The four reading themes are authored as explicit `#rrggbb` role tokens in
`app/src/appearance.rs` and validated by `ratcore::theme_tokens` at every Folio
text-contrast level. A token that drops body or shelf contrast below its
declared level fails the host test naming the theme, level, role pair, and
measured ratio.

The page and chapter progress tracks use the shared `ratcore::scrubber` drag
model through the `iced_widgets::scrubber` track. Dragging only previews the
fraction; release commits exactly once to the page and, when text/audio sync is
on, the linked narration position; cancellation commits nothing.

The fold, spread, and tabletop panes come from `ratcore::posture_layout`
through `iced_widgets::posture`: Folio supplies the reported hinge and posture,
the shared projection returns the page, hinge, content, and controls
rectangles, and no page crosses the hinge. Android Back is projected by
`ratcore::back_stack::next_back` over the existing modal frames; Folio commits
the typed intent and leaves the saved locator alone. Catalog refreshes and
narration seeks use `ratcore::task_slots::GenerationSlot`, so a completion from
a superseded request is reported stale instead of replacing the current shelf
or chapter.

Ratcore and `iced-widgets` are upstream of Folio. They name no `folio_engine`
or `folio_reader` type and take no Folio dependency; `cargo xtask check
downstream-authority` scans both trees and fails naming the file and type if
that direction is reversed.

The bundled Literata fonts are OFL-licensed; see
`app/assets/fonts/Literata-OFL.txt`.

`engine/` is the pure Folio EPUB engine extracted from
`~/git/epub-gpui/rust/src` (Apache-2.0; see `engine/LICENSE-APACHE` and
`engine/README.md`). It has no GPUI, Android, or Iced dependency.
`app/` is the Iced UI, the Java `MainActivity` shell, and
the custom Android runner. The settings panel is reachable from the shelf and
from the reader's Display control; values persist in Folio's `library.json`.

The reader opens with the book controls hidden. Page numbers sit under their
pages. The last visible page shows its chapter's total and a **Controls**
button, clear of the hinge. Tap it or the center of a page to reveal
**Library**, **Contents**, **Listen**, **Display**, and page buttons. Tap the
page again or press Android Back to dismiss the bars. They overlay the text
without moving or saving your place. With the bars hidden, edge taps follow
your tap-zone setting; swipes still turn pages and tapping a link opens it.

On Android, **Display → Turn animation** offers **Instant** (the default),
**Slide**, and **Fade**. Slide follows a horizontal swipe; a short drag that
isn't a flick returns to the same page without saving a new position. The
controls stay still. Android's **Remove animations** setting makes turns
instant. Chapter links, Contents, and progress scrubbing still jump directly.

In **tabletop posture** (a half-open Fold in landscape), Folio keeps the
pages above the hinge and puts page buttons, progress, Contents, Listen, and
Display below it. **Auto** uses a spread if there's room above the fold;
**One page** still works. Opening a panel or changing posture doesn't save a
different reading position. Phones without fold data use the regular layout.

On a vertical fold, **Auto** puts one page on each side when both panes are
wide enough. The gap follows the reported fold instead of the window's
midpoint. In a spread, Contents stays on the left and Display on the right.
**One page** stays available and uses the wider pane if the hinge hides pixels.

In a two-page spread, the next chapter starts on the right if the current
chapter ends on the left. The next turn starts after both visible pages.
The saved position is still an EPUB passage, not a spread number.

Running heads show the book title on the left and the right page’s section
on the right. A single page shows its own section. **Clock & battery** puts
the time and charge at the outer edges. Hiding the controls, folding, and
changing this setting leave the saved passage alone.

Section headings stay with their opening text when there is room on a fresh
page. Folio avoids starting a long paragraph with just one line at the foot
of a page; a complete one-line paragraph can still go there.

**Display → Book styles** honors the EPUB's left, centered, and right
alignment. Centered and right-aligned paragraphs don't get a first-line
indent. Turn Book styles off to use Folio's alignment instead.

**Display → Paragraphs → Indent** uses a first-line indent instead of a gap
between consecutive prose paragraphs. The opening paragraph after a heading
or section break stays flush. Turn Indent off for spaced paragraphs.

Illustrations keep their proportions and fit within one page, including above
the hinge in tabletop mode. Small ornaments keep their size instead of taking
up a full illustration slot. Turn **Images** off in Display to remove them
from the layout without changing your saved place.

Tap or drag the progress track in the reading controls to jump through the
book. The percentage is based on the amount of text, not chapter count.
Dragging previews the destination percentage without changing pages; release
to jump. With **Sync text and audio** on, only the release moves narration.

**Contents** keeps the book in view: it opens as a bottom sheet on a narrow
screen and over the left page of a wide spread. **Reading now** shows the
current section. A chapter or bookmark opens its exact EPUB position, even
when chapters share an XHTML file. Tap **Done**, Back, or the exposed page to
dismiss the sheet without changing your place.

Links in the reading text open their own destinations, even when adjacent
links share the same style. Back returns from an internal link.

## Host

```sh
export PATH="$HOME/.rustup/toolchains/1.96.1-x86_64-unknown-linux-gnu/bin:$PATH"
cd mobile/folio/engine && cargo test
cd ../app && cargo test
cargo run
```

The shared-model checks run from the repository root:

```sh
cargo test -p ratcore -p iced-widgets -p rat-showcase
cargo xtask check iced-showcase hygiene downstream-authority mobile-folio
```

`FOLIO_ROOT` selects the data directory; `FOLIO_OPEN=sample.epub` starts
directly in the sample book. The host build uses the Iced fork pinned by the
workspace. Import is implemented by the Android shell; the host **Add books**
button currently reports that the picker is Android-only.

## Android

The development package is `ch.robitzs.rats.reader`; it is not the Play cutover
package and does not replace installed Folio yet.

```sh
export ANDROID_HOME="$HOME/.cache/android-sdk"
export ANDROID_NDK_HOME=/path/to/android-ndk-r29
export JAVA_HOME=/path/to/openjdk
tools/build-mobile-folio-reader-android.sh --install --device <serial>
```

For an x86_64 emulator:

```sh
tools/build-mobile-folio-reader-android.sh \
  --target x86_64-linux-android --install --device emulator-5554
```

The APK has a tiny Java `MainActivity extends NativeActivity` for the document
picker, a `classes.dex`, and the Rust `libfolio_reader.so`; there is no Gradle.
`MainActivity.pickBook()` is invoked through JNI, `nativeImported(path)` queues
the copied file, and the runner rescans the shelf and opens it.

Verified on the Pixel 9 Pro Fold (outer display): the shelf opens, the sample
book renders, page and chapter turns work, Paper/Black themes apply and survive
a process restart, the position survives a process restart, and a picked EPUB
is imported and opened. The inner display and iOS are not verified here.

The x86_64 `herdr` AVD was also exercised with the measured-page build: at
28 px the sample rendered page 1/6 ending with "prove that an EPUB", page 2/6
started with its continuation "opens, a spine is read" without a first-line
indent, and a process restart returned to page 2/6. Previous/Next and
right-edge taps changed pages, Display repaginated after A+, and the IME
closed when the reader opened. The AVD has no hinge sensor, so that run used
the width fallback; `auto_spread_follows_hinge_angle` covers 0/90/180 degrees
and the missing-sensor case. This is emulator evidence, not a physical-device,
hinge-sensor, or inner-display claim.

## Read or listen on Android

Open a book, reveal the controls, and choose **Listen → Listen here**. The
Android voice uses a downloaded English voice from the system speech engine.
If none is installed, download one in Android's text-to-speech settings. A
sentence is the resume point even when an engine also provides per-word
highlights. **Tap a sentence to listen** lets you start in the middle of a page.

Audio keeps playing with the screen locked. The Android media card shows the
book title, its local cover when available, and the narrated chapter. Use its
controls to pause, resume, or skip chapters. A ready timed chapter has a
timeline on the media card and under **Listen → Chapter time**. In Listen,
drag to preview a time and release to jump to its sentence. Paused audio
stays paused. The reader's progress bar still jumps by position in the book,
not by audio time. Android voice and chapters still generating do not show a
seekable timeline.
By default, **Listen → Sync text and audio** keeps the text and narration
together: the highlight follows speech, and a page turn or a jump seeks the
active voice to the new passage. Paused narration stays paused.
Turn the setting off to browse without moving audio; **Follow audio** returns
to the spoken passage. **Read here** pauses and reveals the current passage.
A sleep timer and speed are in **Listen**. Folio shares one reading position;
it does not rewrite the EPUB or store a second position in the timing pack.

To add another voice without a server, choose **Import local audio pack** and
pick the voice directory containing `manifest.json` and its Opus parts. Folio
checks the edition, parser version, text ranges and audio checksums before
making a pack available. A stale pack is rejected; regenerate it for the same
EPUB rather than moving positions by guesswork.

For a book synced from a folder, put `Book.folio-audio/` next to `Book.epub`
in that folder. Put `manifest.json` and its Opus parts directly inside it, or
use one subdirectory per voice. Open the synced copy and choose **Import audio
from sync folder**. The library sync itself does not copy or delete audio.

For server audio, see [the companion service](deploy/folio-tts/). Set its
address under **Listen → Set audio server**, choose **Find server voices**, then
select a voice for this book. If the companion is served alongside the book's
linked Bookshelf or calibre catalog at `/folio/audio` and no audio server is
set, choose **Find audio on linked catalog**. The default voice is a preference,
not consent to download audio for every book. Folio sends the edition hash and
requested voice and chapter, not the EPUB or its text. The server uses its own
copy of the book. As you listen, Folio prepares upcoming parts and requests the
next chapters. For a trip, choose **Download for offline** for the selected
voice and wait for the download to finish. The panel shows how much is saved.
Partial narration downloads include only the passages the recording covers. Cached
parts play without a connection; **Remove downloaded audio** frees that
voice's cache without touching manually imported packs. Switching a voice
seeks by sentence rather than by time in the old recording.
Downloads are resumable and bounded to 512 MiB or 2,048 parts per voice and
book. If audio is still generating, keep the app running until it is saved.

The Android reader requests internet access for configured servers, foreground
service/media playback for listening in the background, and wake lock so audio
can continue while the screen is off. It includes no TTS model or narrator
recordings. **Settings → About Folio** includes the [privacy policy](app/about/PRIVACY.md)
and licence notices, available offline. See the [Play cutover checklist](../folio-cutover/PLAY_CUTOVER.md)
for the media playback declaration and listing changes.

## Limits

- Resume triggers a sequential sync of all sources (at most once a minute);
  scheduled sync while Folio is closed is not implemented.
- Pagination measures the same styled spans, wrapping, indentation, and
  discretionary dashes that the Iced reader paints. Long paragraphs split at
  shaped lines without changing EPUB byte offsets for links, bookmarks, or
  narration. Folio caches recent chapters by layout key so redraws and turns
  between nearby pages reuse pagination. Automatic spreads
  follow the Android hinge angle: folded or half-open devices stay single-page,
  while a flat, wide device gets a spread. Without a hinge sensor, Auto falls
  back to the window-width threshold; explicit One/Spread settings still win.
- External links open in the Android browser/mail app. Hyphenation uses
  [vetted bundled patterns](app/assets/hyphenation/NOTICE.txt) when available
  for the book's declared language. Dashes appear only at shaped line wraps;
  the EPUB text and read/listen locators never contain the inserted dashes.
- iOS has no Iced backend and cannot be built on this Linux host; it is not
  claimed as supported.
- On the x86_64 emulator, Folio found voices on a linked OPDS catalog and
  imported a narration pack beside a book in a nested sync folder. With the
  [Lantern fixture](app/android-test/LISTENING.md), both an imported Opus voice
  and the offline Android eSpeak NG voice crossed into chapter two in airplane
  mode with the screen off. System media pause saved the new chapter's locator;
  **Read here** and changing type size preserved it.
- Before Play cutover, repeat the listening handoff on the Fold with a
  downloaded Android voice and an Opus pack: lock through a chapter turn,
  pause with the media controls, then reopen at a different type size. Battery
  use and on-device neural synthesis have not been measured.
