//! Checked typst page-change oracle backed by `libghostty-vt 0.2.2`.
//!
//! This binary exists only when the `ghostty-typst-oracle` feature is enabled.
//! It compiles a two-page document with the pinned `rat-typst` compiler
//! feature, feeds Kitty replacement bytes into the pinned libghostty terminal,
//! and checks placement geometry and cleanup. Run it with
//! `tools/check-ghostty-oracle.sh runtime`.

use rat_typst::{ImageOptions, ImageProtocol, KittyImageKey, Preview, PreviewOptions};
use rats_terminal_oracle::ghostty::{
    GHOSTTY_COMMIT, GHOSTTY_VT_HEADER_SHA256, GhosttyTerminal, LIBGHOSTTY_VT_SHA256,
    LIBGHOSTTY_VT_SYS_SHA256, LIBGHOSTTY_VT_SYS_VERSION, LIBGHOSTTY_VT_VERSION, ZIG_VERSION,
    verify_build_info, verify_lock_pins,
};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Err(error) = run() {
        eprintln!("typst-ghostty-oracle: {error}");
        std::process::exit(1);
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    verify_lock_pins(&manifest.join("Cargo.lock"))?;
    let info = verify_build_info()?;
    println!(
        "ghostty-pins crate={LIBGHOSTTY_VT_VERSION} crate_sha256={LIBGHOSTTY_VT_SHA256} sys={LIBGHOSTTY_VT_SYS_VERSION} sys_sha256={LIBGHOSTTY_VT_SYS_SHA256} zig={ZIG_VERSION} ghostty_commit={GHOSTTY_COMMIT} vt_h_sha256={GHOSTTY_VT_HEADER_SHA256} version={} optimize={} kitty_graphics={} lock=verified",
        info.version, info.optimize, info.kitty_graphics
    );

    let mut options = PreviewOptions::default();
    options.image = ImageOptions {
        protocol: ImageProtocol::Kitty,
        bounds: rat_typst::TerminalImageBounds {
            max_width: rat_typst::TerminalCellWidth::new(80),
            max_height: rat_typst::TerminalCellHeight::new(24),
        },
        limits: rat_typst::TerminalImageLimits::conservative(),
    };
    let mut preview = Preview::new(options);
    let key = KittyImageKey::try_new(42, 7).map_err(|error| format!("{error:?}"))?;
    let mut terminal = GhosttyTerminal::new(80, 24)?;

    let first = "= First page\n\nAlpha\n\n#pagebreak()\n\n= Second page\n\nBeta\n";
    preview.set_source(first);
    let report = preview.refresh().map_err(|error| format!("{error:?}"))?;
    expect_eq(preview.page_count(), 2, "page count")?;
    let page = report.image.expect("first page image");
    let prepared = preview
        .prepare_kitty_replacement(key, false)
        .map_err(|error| format!("{error:?}"))?;
    terminal.vt_write(prepared.bytes());
    let placements = terminal.placements()?;
    expect_eq(placements.len(), 1, "first page placement count")?;
    expect_eq(placements[0].image, 42, "first page image id")?;
    expect_eq(placements[0].columns, 80, "first page placement columns")?;
    expect_eq(
        placements[0].rows,
        u16::from(page.rows()),
        "first page placement rows",
    )?;
    if !terminal.image_present(42)? {
        return Err("first page image missing".to_string());
    }
    if terminal.response_count() != 0 {
        return Err(format!(
            "q=2 replacement emitted {} responses",
            terminal.response_count()
        ));
    }

    preview.set_page(1).map_err(|error| format!("{error:?}"))?;
    let page2 = preview
        .refresh()
        .map_err(|error| format!("{error:?}"))?
        .image
        .expect("second page image");
    let prepared2 = preview
        .prepare_kitty_replacement(key, false)
        .map_err(|error| format!("{error:?}"))?;
    terminal.vt_write(prepared2.bytes());
    let placements = terminal.placements()?;
    expect_eq(placements.len(), 1, "second page keeps one placement")?;
    expect_eq(placements[0].columns, 80, "second page placement columns")?;
    expect_eq(
        placements[0].rows,
        u16::from(page2.rows()),
        "second page placement rows",
    )?;
    if !terminal.image_present(42)? {
        return Err("second page image missing".to_string());
    }

    let second = "= First page\n\nGamma changed\n\n#pagebreak()\n\n= Second page\n\nDelta\n";
    preview.set_source(second);
    let report3 = preview.refresh().map_err(|error| format!("{error:?}"))?;
    let page3 = report3.image.expect("changed page image");
    let prepared3 = preview
        .prepare_kitty_replacement(key, false)
        .map_err(|error| format!("{error:?}"))?;
    terminal.vt_write(prepared3.bytes());
    let placements = terminal.placements()?;
    expect_eq(placements.len(), 1, "changed page keeps one placement")?;
    expect_eq(
        placements[0].rows,
        u16::from(page3.rows()),
        "changed page placement rows",
    )?;
    if !terminal.image_present(42)? {
        return Err("changed page image missing".to_string());
    }

    let mut cleanup = Vec::new();
    preview
        .write_kitty_cleanup(&mut cleanup, &[key])
        .map_err(|error| format!("{error:?}"))?;
    terminal.vt_write(&cleanup);
    expect_eq(terminal.placements()?.len(), 0, "cleanup placements")?;
    if terminal.image_present(42)? {
        return Err("cleanup left image data".to_string());
    }
    println!(
        "typst-oracle: PASS pages=2 placement=80x{} changed=1 cleanup=empty responses={}",
        page.rows(),
        terminal.response_count()
    );
    Ok(())
}

fn expect_eq<T: PartialEq + std::fmt::Debug>(
    actual: T,
    expected: T,
    label: &str,
) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!("{label}: expected {expected:?}, got {actual:?}"))
    }
}
