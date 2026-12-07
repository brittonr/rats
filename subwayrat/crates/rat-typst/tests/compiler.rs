#![cfg(feature = "compiler")]

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use rat_typst::{
    CompileAppearance, Compiler, CompilerOptions, Datetime, DiagnosticSeverity, ImageOptions,
    ImageProtocol, PageMode, Preview, PreviewError, PreviewOptions, PreviewWidget, RasterOptions,
    Rgb, SourceSnapshot, TerminalCellHeight, TerminalCellWidth, TerminalImageBounds,
    TerminalImageLimits, Theme, WatchError,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

static TEST_LOCK: Mutex<()> = Mutex::new(());
const FIXED_DAY: u8 = 1;
const FIXED_MONTH: u8 = 1;
const FIXED_YEAR: i32 = 2024;
const FIXTURE_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/root");
const DATE_FIXTURE: &str =
    "Fixed date: #datetime.today().display()\n\n$sum_(i=1)^n i = (n(n+1))/2$";
const HASH_HEX_LEN: usize = 64;
const SNAPSHOT_HASH: &str = "570beeda1478c3b7c5a9f02eeb2d5e27a2e85d15451b02df9ca8c3dff4afaad4";
const TEMP_ROOT_PREFIX: &str = "rat_typst_compiler_test";

fn test_lock() -> MutexGuard<'static, ()> {
    TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn fixed_datetime() -> Datetime {
    Datetime::from_ymd(FIXED_YEAR, FIXED_MONTH, FIXED_DAY).expect("fixed date is valid")
}

fn compiler(root: Option<&str>) -> Compiler {
    let mut options = CompilerOptions::new().with_today(fixed_datetime());
    if let Some(root) = root {
        options = options.with_root(root);
    }
    Compiler::new(options)
}

fn temp_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "{TEMP_ROOT_PREFIX}_{}_{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temporary fixture root");
    root
}

fn remove_temp_root(root: &PathBuf) {
    let _ = std::fs::remove_dir_all(root);
}

fn image_options(protocol: ImageProtocol) -> ImageOptions {
    ImageOptions {
        protocol,
        bounds: TerminalImageBounds {
            max_width: TerminalCellWidth::new(20),
            max_height: TerminalCellHeight::new(10),
        },
        limits: TerminalImageLimits::conservative(),
    }
}

#[test]
fn compiles_fixture_and_rasterizes_png() {
    let _guard = test_lock();
    let mut compiler = compiler(None);
    let output = compiler.compile("= Fixture\n\nrat typst preview fixture");
    assert!(output.is_ok(), "diagnostics: {:?}", output.diagnostics);
    assert_eq!(output.page_count(), 1);
    assert!(output.diagnostics.is_empty());
    assert!(compiler.font_count() > 0, "embedded fonts must be loaded");

    let document = output.document.expect("compiled document");
    let size = document.page_size(0).expect("page size");
    assert!(size.width_pt > 0.0 && size.height_pt > 0.0);
    let rendered = document
        .render_page(0, &RasterOptions::default())
        .expect("page rasterizes");
    assert!(rendered.width() > 0 && rendered.height() > 0);
    assert!(rendered.png().starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(rendered.content_hash_hex().len(), HASH_HEX_LEN);
}

#[test]
fn raster_and_fixed_date_are_reproducible() {
    let _guard = test_lock();
    let mut compiler = compiler(None);
    let first = compiler.compile(DATE_FIXTURE);
    let first_page = first
        .document
        .expect("first document")
        .render_page(0, &RasterOptions::default())
        .expect("first raster");
    let second = compiler.compile(DATE_FIXTURE);
    let second_page = second
        .document
        .expect("second document")
        .render_page(0, &RasterOptions::default())
        .expect("second raster");

    assert_eq!(first_page.content_hash(), second_page.content_hash());
    assert_eq!(compiler.compile_count(), 2);
    assert_eq!(compiler.evictions(), 2);
    assert_eq!(first_page.content_hash_hex(), SNAPSHOT_HASH);
}

#[test]
fn bad_document_returns_typed_diagnostics() {
    let _guard = test_lock();
    let mut compiler = compiler(None);
    let output = compiler.compile("#panic(\"fixture failure\")");

    assert!(!output.is_ok());
    assert!(output.has_errors());
    let error = output
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
        .expect("error diagnostic");
    assert!(error.message.contains("fixture failure"));
    let location = error.location.as_ref().expect("source location");
    assert_eq!(location.file, "source.typ");
    assert_eq!(location.line, 1);
}

#[test]
fn file_access_is_rooted_and_packages_fail_closed() {
    let _guard = test_lock();
    let mut compiler = compiler(Some(FIXTURE_ROOT));

    let allowed = compiler.compile("#read(\"allowed.txt\")");
    assert!(allowed.is_ok(), "diagnostics: {:?}", allowed.diagnostics);

    let escaped = compiler.compile("#read(\"../outside.txt\")");
    assert!(!escaped.is_ok(), "parent traversal must fail closed");

    let absolute = compiler.compile("#read(\"/etc/passwd\")");
    assert!(!absolute.is_ok(), "absolute virtual paths must stay rooted");

    let package = compiler.compile("#import \"@preview/cetz:0.3.0\": *");
    assert!(!package.is_ok());
    assert!(
        package
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.to_lowercase().contains("package")),
        "package diagnostics: {:?}",
        package.diagnostics
    );
}

#[test]
fn no_color_and_theme_fills_change_raster_hashes() {
    let _guard = test_lock();
    let mut compiler = compiler(None);
    let themed = CompileAppearance {
        theme: Theme {
            text: Some(Rgb::new(255, 0, 0)),
            page: Some(Rgb::new(0, 0, 255)),
        },
        no_color: false,
        page_mode: PageMode::Document,
    };
    let monochrome = CompileAppearance {
        theme: Theme::default(),
        no_color: true,
        page_mode: PageMode::Document,
    };
    let explicit_monochrome = CompileAppearance {
        theme: Theme::monochrome(),
        no_color: false,
        page_mode: PageMode::Document,
    };
    let source = "Themed fixture";

    let themed = compiler
        .compile_with_appearance(source, themed)
        .document
        .expect("themed document")
        .render_page(0, &RasterOptions::default())
        .expect("themed raster");
    let monochrome = compiler
        .compile_with_appearance(source, monochrome)
        .document
        .expect("monochrome document")
        .render_page(0, &RasterOptions::default())
        .expect("monochrome raster");
    let explicit_monochrome = compiler
        .compile_with_appearance(source, explicit_monochrome)
        .document
        .expect("explicit monochrome document")
        .render_page(0, &RasterOptions::default())
        .expect("explicit monochrome raster");

    assert_ne!(themed.content_hash(), monochrome.content_hash());
    assert_eq!(
        monochrome.content_hash(),
        explicit_monochrome.content_hash()
    );
}

#[test]
fn document_fills_override_the_injected_prelude() {
    let _guard = test_lock();
    let mut compiler = compiler(None);
    let source = "#set text(fill: rgb(0, 0, 255))\nOverride fixture";
    let themed = CompileAppearance {
        theme: Theme {
            text: Some(Rgb::new(255, 0, 0)),
            page: None,
        },
        no_color: false,
        page_mode: PageMode::Document,
    };
    let default = CompileAppearance::default();

    let themed = compiler
        .compile_with_appearance(source, themed)
        .document
        .expect("themed document")
        .render_page(0, &RasterOptions::default())
        .expect("themed raster");
    let default = compiler
        .compile_with_appearance(source, default)
        .document
        .expect("default document")
        .render_page(0, &RasterOptions::default())
        .expect("default raster");

    assert_eq!(themed.content_hash(), default.content_hash());
}

#[test]
fn raster_limits_reject_oversized_pages() {
    let _guard = test_lock();
    let mut compiler = compiler(None);
    let document = compiler
        .compile("limit fixture")
        .document
        .expect("compiled document");
    let options = RasterOptions {
        max_width: 10,
        ..RasterOptions::default()
    };

    assert!(matches!(
        document.render_page(0, &options),
        Err(PreviewError::RasterExceedsLimits { .. })
    ));
}

#[test]
fn protocols_produce_checked_bytes_or_placeholder() {
    let _guard = test_lock();
    let mut compiler = compiler(None);
    let document = compiler
        .compile("protocol fixture")
        .document
        .expect("compiled document");
    let rendered = document
        .render_page(0, &RasterOptions::default())
        .expect("raster");

    let placeholder =
        rat_typst::PreparedPage::prepare(rendered.clone(), &image_options(ImageProtocol::None))
            .expect("placeholder");
    let mut bytes = Vec::new();
    placeholder
        .write_to(&mut bytes)
        .expect("placeholder writes");
    assert!(bytes.starts_with(b"[Image:"));

    let kitty =
        rat_typst::PreparedPage::prepare(rendered.clone(), &image_options(ImageProtocol::Kitty))
            .expect("kitty");
    let mut bytes = Vec::new();
    kitty.write_to(&mut bytes).expect("kitty writes");
    assert!(bytes.starts_with(b"\x1b_Ga=T,f=100"));
    assert!(String::from_utf8_lossy(&bytes).contains("c=20,r=10"));

    let iterm2 =
        rat_typst::PreparedPage::prepare(rendered.clone(), &image_options(ImageProtocol::Iterm2))
            .expect("iterm2");
    let mut bytes = Vec::new();
    iterm2.write_to(&mut bytes).expect("iterm2 writes");
    assert!(bytes.starts_with(b"\x1b]1337;File=inline=1"));

    let sixel = rat_typst::PreparedPage::prepare(rendered, &image_options(ImageProtocol::Sixel))
        .expect("sixel");
    let mut bytes = Vec::new();
    sixel.write_to(&mut bytes).expect("sixel writes");
    assert!(bytes.starts_with(b"\x1bP0;1;0q"));
}

#[test]
fn multi_page_navigation_preserves_index_and_caches_rasters() {
    let _guard = test_lock();
    let mut preview = Preview::new(PreviewOptions::default());
    preview.set_source("first\n#pagebreak()\nsecond\n#pagebreak()\nthird");
    let report = preview.refresh().expect("multi-page refresh");
    assert!(report.compiled);
    assert_eq!(report.page_count, 3);
    assert_eq!(report.page_index, 0);
    assert_eq!(preview.stats().rasters, 1);

    preview.next_page().expect("next page");
    assert_eq!(preview.page_index(), 1);
    assert_eq!(preview.stats().rasters, 2);

    preview.previous_page().expect("previous page");
    assert_eq!(preview.page_index(), 0);
    assert_eq!(preview.stats().rasters, 2);
    assert_eq!(preview.stats().raster_cache_hits, 1);

    preview.set_page(2).expect("last page");
    assert_eq!(preview.page_index(), 2);
    assert_eq!(preview.stats().rasters, 3);

    preview.next_page().expect("clamped next page");
    assert_eq!(preview.page_index(), 2);
    assert_eq!(preview.stats().rasters, 3);

    preview.set_source("single page");
    let report = preview.refresh().expect("single-page refresh");
    assert_eq!(report.page_count, 1);
    assert_eq!(preview.page_index(), 0);
    assert_eq!(preview.stats().world_reuses, 1);
}

#[test]
fn unchanged_source_recompile_reuses_the_raster_cache() {
    let _guard = test_lock();
    let mut preview = Preview::new(PreviewOptions::default());
    preview.set_source("cache hit fixture");
    preview.refresh().expect("first refresh");
    let raster_hash = preview
        .prepared()
        .expect("prepared page")
        .rendered()
        .content_hash();

    preview.refresh().expect("unchanged refresh");
    let revisited = preview.prepared().expect("prepared page");

    assert_eq!(revisited.rendered().content_hash(), raster_hash);
    assert_eq!(preview.stats().rasters, 1);
    assert_eq!(preview.stats().raster_cache_hits, 1);
}

#[test]
fn included_file_change_invalidates_the_cached_page() {
    let _guard = test_lock();
    let root = temp_root("include_change");
    std::fs::write(root.join("allowed.txt"), "first payload").expect("initial include");
    let mut preview = Preview::new(PreviewOptions {
        compiler: CompilerOptions::new()
            .with_root(&root)
            .with_today(fixed_datetime()),
        ..PreviewOptions::default()
    });
    preview.set_source("#read(\"allowed.txt\")");
    preview.refresh().expect("first include compile");
    let first_hash = preview
        .prepared()
        .expect("first page")
        .rendered()
        .content_hash();
    assert_eq!(preview.stats().rasters, 1);

    std::fs::write(
        root.join("allowed.txt"),
        "second payload with visibly different content and length",
    )
    .expect("edited include");
    preview.refresh().expect("second include compile");
    let second_hash = preview
        .prepared()
        .expect("second page")
        .rendered()
        .content_hash();

    assert_ne!(first_hash, second_hash);
    assert_eq!(
        preview.stats().rasters,
        2,
        "an edited include must miss the raster cache"
    );
    remove_temp_root(&root);
}

#[test]
fn incremental_refresh_skips_unchanged_source_and_reuses_the_world() {
    let _guard = test_lock();
    let mut preview = Preview::new(PreviewOptions::default());
    preview.set_source("incremental fixture");
    preview.refresh().expect("initial refresh");
    assert!(!preview.needs_refresh());

    assert!(
        preview
            .refresh_if_changed()
            .expect("unchanged incremental refresh")
            .is_none()
    );
    assert_eq!(preview.stats().compiles, 1);
    assert_eq!(preview.stats().skipped_refreshes, 1);

    preview.set_source("incremental fixture with one small edit");
    assert!(preview.needs_refresh());
    let report = preview
        .refresh_if_changed()
        .expect("changed incremental refresh")
        .expect("changed source compiles");
    assert!(report.compiled);
    assert_eq!(preview.stats().compiles, 2);
    assert_eq!(preview.stats().world_reuses, 1);
    assert_eq!(preview.stats().evictions, 2);
}

#[test]
fn failed_incremental_refresh_does_not_recompile_the_same_error() {
    let _guard = test_lock();
    let mut preview = Preview::new(PreviewOptions::default());
    preview.set_source("good page before failure");
    preview.refresh().expect("initial refresh");
    let good_hash = preview
        .prepared()
        .expect("good page")
        .rendered()
        .content_hash();

    preview.set_source("#panic(\"incremental failure\")");
    let failed = preview
        .refresh_if_changed()
        .expect("failed compile is reported")
        .expect("changed source attempts a compile");
    assert!(!failed.compiled);
    assert_eq!(preview.stats().compiles, 2);
    assert!(
        preview
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
    );

    assert!(
        preview
            .refresh_if_changed()
            .expect("same failing source is skipped")
            .is_none()
    );
    assert_eq!(preview.stats().compiles, 2);
    assert_eq!(preview.stats().skipped_refreshes, 1);
    assert_eq!(
        preview
            .prepared()
            .expect("last good page")
            .rendered()
            .content_hash(),
        good_hash
    );
}

#[test]
fn source_snapshots_track_include_edits() {
    let _guard = test_lock();
    let root = temp_root("watch_include");
    std::fs::write(root.join("allowed.txt"), "first watched payload").expect("initial include");
    let mut preview = Preview::new(PreviewOptions {
        compiler: CompilerOptions::new()
            .with_root(&root)
            .with_today(fixed_datetime()),
        ..PreviewOptions::default()
    });
    preview.set_source("#read(\"allowed.txt\")");
    preview.refresh().expect("initial include compile");

    assert_eq!(preview.loaded_files(), vec!["allowed.txt".to_string()]);
    let first = preview
        .source_snapshot()
        .expect("snapshot")
        .expect("configured root");
    assert!(first.matches(&first));

    std::fs::write(
        root.join("allowed.txt"),
        "second watched payload with a longer value",
    )
    .expect("edited include");
    let updated = preview
        .source_snapshot()
        .expect("updated snapshot")
        .expect("configured root");
    assert_eq!(
        updated.changed_files(&first),
        vec!["allowed.txt".to_string()]
    );
    assert!(!first.matches(&updated));

    assert!(
        preview
            .refresh_if_changed()
            .expect("source string unchanged")
            .is_none()
    );
    assert!(preview.refresh().expect("file change reload").compiled);
    remove_temp_root(&root);
}

#[test]
fn source_snapshots_observe_a_missing_include_becoming_available() {
    let _guard = test_lock();
    let root = temp_root("watch_missing");
    let mut preview = Preview::new(PreviewOptions {
        compiler: CompilerOptions::new()
            .with_root(&root)
            .with_today(fixed_datetime()),
        ..PreviewOptions::default()
    });
    preview.set_source("#read(\"later.txt\")");
    let failed = preview.refresh().expect("missing include reports diagnostics");
    assert!(!failed.compiled);
    assert_eq!(preview.loaded_files(), vec!["later.txt".to_string()]);
    let missing = preview
        .source_snapshot()
        .expect("snapshot")
        .expect("configured root");
    assert!(missing.stamps()[0].is_missing());

    std::fs::write(root.join("later.txt"), "now available").expect("create include");
    let created = preview
        .source_snapshot()
        .expect("created snapshot")
        .expect("configured root");
    assert_eq!(
        created.changed_files(&missing),
        vec!["later.txt".to_string()]
    );
    assert!(preview.refresh().expect("created include reload").compiled);
    remove_temp_root(&root);
}

#[test]
fn source_snapshot_rejects_paths_outside_the_root() {
    let root = temp_root("watch_escape");
    let escaped = vec!["../outside.txt".to_string()];
    assert!(matches!(
        SourceSnapshot::capture(&root, &escaped),
        Err(WatchError::InvalidPath { .. })
    ));
    let absolute = vec!["/etc/passwd".to_string()];
    assert!(matches!(
        SourceSnapshot::capture(&root, &absolute),
        Err(WatchError::InvalidPath { .. })
    ));
    remove_temp_root(&root);
}

#[test]
fn compile_error_keeps_last_good_page() {
    let _guard = test_lock();
    let mut preview = Preview::new(PreviewOptions::default());
    preview.set_source("good page");
    preview.refresh().expect("initial refresh");
    let good_hash = preview
        .prepared()
        .expect("prepared page")
        .rendered()
        .content_hash();

    preview.set_source("#panic(\"broken after good page\")");
    let report = preview.refresh().expect("failed refresh is not a panic");
    assert!(!report.compiled);
    assert_eq!(report.page_count, 1);
    let kept_hash = preview
        .prepared()
        .expect("last good page retained")
        .rendered()
        .content_hash();
    assert_eq!(good_hash, kept_hash);
    assert!(
        preview
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
    );
}

#[test]
fn compile_error_keeps_last_good_page_at_nonzero_index() {
    let _guard = test_lock();
    let mut preview = Preview::new(PreviewOptions::default());
    preview.set_source("first\n#pagebreak()\nsecond\n#pagebreak()\nthird");
    preview.refresh().expect("multi-page refresh");
    preview.set_page(2).expect("last page");
    let good_hash = preview
        .prepared()
        .expect("third page")
        .rendered()
        .content_hash();

    preview.set_source("#panic(\"failure while reading page three\")");
    let report = preview.refresh().expect("failed refresh");

    assert!(!report.compiled);
    assert_eq!(report.page_count, 3);
    assert_eq!(preview.page_index(), 2);
    assert_eq!(
        preview
            .prepared()
            .expect("last good third page")
            .rendered()
            .content_hash(),
        good_hash
    );
}

#[test]
fn draw_path_does_not_compile_or_raster() {
    let _guard = test_lock();
    let mut preview = Preview::new(PreviewOptions::default());
    preview.set_source("draw path fixture");
    preview.refresh().expect("refresh");
    let stats = preview.stats();

    let area = Rect::new(0, 0, 60, 10);
    let mut buffer = Buffer::empty(area);
    PreviewWidget::new(&preview).render(area, &mut buffer);

    assert_eq!(preview.stats(), stats);
    let painted = buffer
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(painted.contains("typst: page 1/1"));
}

#[test]
fn placeholder_uses_rat_image_text_for_no_protocol() {
    let _guard = test_lock();
    let mut preview = Preview::new(PreviewOptions::default());
    preview.set_source("placeholder fixture");
    preview.refresh().expect("refresh");
    let mut bytes = Vec::new();
    preview.write_image(&mut bytes).expect("placeholder writes");
    assert!(String::from_utf8_lossy(&bytes).starts_with("[Image: "));
}
