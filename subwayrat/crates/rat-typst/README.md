# rat-typst

`rat-typst` exports `ratatui` render output to standalone Typst documents. The default font is `DejaVu Sans Mono`; override `TypstExportOptions::font_family` when your docs use another monospace font.

Use it when you want visual documentation, golden snapshots, or printable exports for subwayrat widgets without launching a terminal emulator.

```rust,no_run
use rat_typst::render_to_typst;
use ratatui::layout::Size;
use ratatui::widgets::Paragraph;

let typst = render_to_typst(Size::new(80, 24), |frame| {
    frame.render_widget(Paragraph::new("hello typst"), frame.area());
})?;
std::fs::write("widget.typ", typst)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Terminal preview (`compiler` feature)

The optional `compiler` feature is off by default and leaves the export API,
dependencies, and build unchanged. When enabled it pins `typst`,
`typst-layout`, `typst-kit`, and `typst-render` at exactly `0.15.1`, compiles
caller-owned Typst in process, rasterizes pages with `typst-render`, encodes
PNG, and hands the encoded page to `rat-image` for Kitty, iTerm2, Sixel, or the
checked text placeholder.

```rust
use rat_typst::{Preview, PreviewOptions, RasterOptions};

let mut preview = Preview::new(PreviewOptions {
    raster: RasterOptions::default(),
    ..PreviewOptions::default()
});
preview.set_source("= Hello\n\n#datetime.today().display()");
let report = preview.refresh()?;
assert!(report.compiled);

// After drawing the ratatui frame, let the application shell write the last
// prepared image at its already-reserved line.
preview.write_image(&mut std::io::stdout())?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

- Compilation and rasterization happen only in `refresh`, `prepare`, and
  navigation methods. `PreviewWidget` and `Preview::paint` only read cached
  status and diagnostics; they never compile or rasterize.
- `Preview` keeps the last good document and prepared page across compile,
  raster, and terminal-image failures. Page navigation is clamped, a successful
  recompile keeps the selected page when it still exists, and the raster cache
  is keyed on the compiled document's own content hash, raster settings, and
  page index. Editing an included `#read`/`#include` file therefore invalidates
  the cached page even when the caller's source string is unchanged.
- `RasterOptions` bounds pixel-per-point, dimensions, and total pixels before
  `typst-render` allocates. `ImageOptions` carries the caller-detected protocol,
  terminal bounds, and `rat-image::TerminalImageLimits`.
- `Theme` injects `#set page(fill: …)` and `#set text(fill: …)` before the
  source, so a document that sets those values itself overrides the theme.
  `no_color` replaces chromatic tokens with the documented black-on-white
  recipe. The application shell resolves `NO_COLOR` and passes the fact; this
  crate does not read the ambient process environment.
- `CompilerOptions::today` fixes `datetime.today()` for reproducible rasters.
  `RasterOptions` defaults to 2 pixels per point.

### File and package policy

Typst is a programming language, so compiling it is code execution. The
compiler has no hidden file access: `#read`, `#include`, and `#image` are served
only from the optional `CompilerOptions::root`, with canonical-path containment.
Without a root every file load fails closed. Package roots are always rejected;
there is no downloader, package feature, or `$PATH` Typst CLI dependency.

The compiler retains its Typst `World`, library, and embedded font book between
compiles, updates the caller source in place, resets ancillary file slots, and
evicts comemo after every run. There is still no ambient watcher, subprocess, or
background I/O: the `compiler` feature exposes a named caller-driven adapter.

### Incremental refresh and live reload

`Preview::refresh_if_changed` hashes the source and the generated theme/page
prelude. When both match the previous attempt it returns `None`, increments
`PreviewStats::skipped_refreshes`, and leaves the retained document, diagnostics,
and last good page untouched. A failed attempt is remembered too, so polling a
document that already failed does not recompile it. `Preview::needs_refresh`
exposes the same decision without doing any work.

For file edits, call [`Preview::loaded_files`] after a compile, then capture
`SourceSnapshot::capture(root, &files)` and poll again when the application
chooses. The snapshot stats only the document's attempted `#include`, `#read`,
and `#image` targets, including missing ones, so it is bounded by the include
graph rather than by a recursive root walk. Paths are rejected when absolute or
containing `..`, resolved symlinks must stay inside the canonical root, and at
most `DEFAULT_MAX_WATCHED_FILES` paths are observed. The application still owns
the timer and decides when to call `refresh`; neither `paint` nor
`PreviewWidget::render` performs I/O.

### Terminal limits

At HEAD `rat-image` admits encoded PNG/JPEG/GIF/WebP and emits a one-line text
placeholder when no protocol is detected. Typst preview therefore encodes PNG
and has no half-block fallback.

For Kitty, `PreparedPage::prepare_kitty_replacement` and
`Preview::write_kitty_replacement` use `rat-image`'s checked lifecycle: the
caller owns one `KittyImageKey`, each page or refresh emits a delete-image
followed by transmit-and-place with `q=2`, and `Preview::write_kitty_cleanup`
deletes a bounded caller-owned key set on exit or redraw. The application owns
the writer and positions the image at its reserved rows. Oracle-backed
libghostty-vt assertions and reply-to-stdin isolation remain #36/#37 evidence;
this crate tests the prepared bytes, not a live terminal.

### Showcase panel

`rat-showcase` has a default-off `typst` feature that enables
`rat-typst/compiler` and adds a `Typst` tab:

```bash
cargo run --offline -p rat-showcase --features typst
```

The tab compiles a two-page fixture when it is first selected, paints
`PreviewWidget` status and diagnostics, and writes one prepared page after a
successful draw at the rectangle that draw reserved. `n`/`p` (or Left/Right)
changes the page, `r` recompiles, and `1`-`4` supplies Kitty, iTerm2, Sixel, or
text-placeholder protocol facts. Kitty reuses one caller-owned key through
`write_kitty_replacement`; the other protocols use `write_image`. Compile and
raster run only on the update path; `PreviewWidget` painting does no work.

Without the feature the binary, tab registry, CLI, and `--export-typst` path are
unchanged and contain no `typst*`, `rat-image`, or `blake3` dependency edge from
the showcase. Live image replacement, leftover placements after a page change,
and Typst replies reaching stdin are not asserted by this panel: that evidence
is the #36 libghostty-vt oracle, still blocked as recorded by #48.

### Timing receipt

[`docs/generated/typst/timing-receipt.txt`](../../../docs/generated/typst/timing-receipt.txt)
records one debug, `x86_64-unknown-linux-gnu`, 80x24 observation of a one-page
and a three-page fixture. Each row records compile microseconds, first-page
raster microseconds, raster dimensions, and the deterministic PNG content hash.
It is a receipt, not a performance budget or a cross-machine claim.

Regenerate it with:

```bash
cargo run --offline -p rat-typst --features compiler \
  --example typst_timing > docs/generated/typst/timing-receipt.txt
./tools/check-typst-timing-receipt.sh
```

`tests/timing_receipt.rs` checks the committed schema, viewport, fixture page
counts, positive times, raster bounds, and hash shape. The check script
regenerates the example and compares every deterministic field against the
checked receipt; only the measured microsecond values may differ.

### Licensing, size, and inventory

- `typst`, `typst-layout`, `typst-kit`, and `typst-render` 0.15.1 are
  Apache-2.0. `typst-kit/embedded-fonts` also brings `typst-assets` 0.15.1.
- `typst-assets` is Apache-2.0 as a crate, but its `NOTICE` lists third-party
  font terms: OFL-1.1 for Libertinus, GUST for most New Computer Modern faces,
  and GPL-3+ with font/distribution exceptions for `NewCM10-Regular`. Enabling
  `compiler` embeds those assets; a distribution that enables the feature must
  ship the `typst-assets` `NOTICE` and preserve those terms. This records the
  dependency terms; it is not a legal opinion.
- Local debug measurement on x86_64 (`cargo run -p rat-typst --features compiler
  --example typst_preview` versus the default `export` example) produced a
  243,887,488-byte preview binary and a 6,744,888-byte export binary: roughly a
  226 MiB debug delta. This is a debug, x86_64 figure, not a release-size claim;
  no release delta has been measured. The feature remains default-off pending
  that release measurement and downstream license review. `rat-starter` does
  not enable it.
- New host effects are inventoried in `ratcore/src/host_portability/inventory.rs`:
  `effect.rat-typst.compiler-root-files`, `effect.rat-typst.compiler-root-paths`,
  `effect.rat-typst.compiler-watch-files`, and
  `effect.rat-typst.compiler-watch-paths`. The watch rows cover only the
  caller-driven `SourceSnapshot` adapter; there is no recursive root walk,
  process, thread, or clock effect.
- The feature stays verifiable off: `cargo test --offline -p rat-typst
  --no-default-features` runs the export-only suite, including
  `tests/export_without_compiler.rs`, and its dependency tree contains no
  `typst*`, `rat-image`, or `blake3` crates.

### Markdown fences

`rat-markdown` has its own default-off `typst` feature. With it enabled,
`TypstFenceRenderer` compiles fenced `typst` snippets to one auto-sized page,
returns a `PreparedPage` anchored at `TypstFence::start_line`, and falls back to
the original source-text fence with typed diagnostics on any compile,
containment, or raster failure. The same root, theme, no-colour, raster, and
protocol policy is used for fences and full previews.
