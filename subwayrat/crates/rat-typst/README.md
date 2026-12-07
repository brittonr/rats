# rat-typst

`rat-typst` exports `ratatui` render output to standalone Typst documents. The default font is `DejaVu Sans Mono`; override `TypstExportOptions::font_family` when your docs use another monospace font.

Use it when you want visual documentation, golden snapshots, or printable exports for subwayrat widgets without launching a terminal emulator.

```rust,no_run
use rat_typst::render_to_typst;
use ratatui::widgets::Paragraph;

let typst = render_to_typst(80, 24, |frame| {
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
  is keyed on source, appearance, raster settings, and page index.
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
evicts comemo after every run. It does not watch the file system; live reload
belongs to an application shell, which can call `Preview::refresh` when its own
watcher reports a change.

### Terminal limits

At HEAD `rat-image` admits encoded PNG/JPEG/GIF/WebP and emits a one-line text
placeholder when no protocol is detected. Typst preview therefore encodes PNG
and has no half-block fallback. Kitty image IDs, delete/re-place, and reply
suppression are issues #36/#37 and are not implemented here, so this crate does
not claim stale-image cleanup or typst-reply isolation. The application owns the
writer and must position the image at its reserved rows.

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
  `effect.rat-typst.compiler-root-files` and
  `effect.rat-typst.compiler-root-paths`.

### Markdown fences

`rat-markdown` has its own default-off `typst` feature. With it enabled,
`TypstFenceRenderer` compiles fenced `typst` snippets to one auto-sized page,
returns a `PreparedPage` anchored at `TypstFence::start_line`, and falls back to
the original source-text fence with typed diagnostics on any compile,
containment, or raster failure. The same root, theme, no-colour, raster, and
protocol policy is used for fences and full previews.
