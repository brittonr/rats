//! Interactive showcase of all subwayrat TUI widgets.
//!
//! Navigate between tabs with Ctrl+Left/Right or click them.
//! Cycle focus within a tab with Tab/Shift+Tab.
//! Press Ctrl+q to quit.

use std::fs;
use std::io;
use std::path::PathBuf;

use rat_typst::{TypstExportOptions, render_to_typst_with};

mod app;
mod application;
mod arlan_vault;
mod chrome_tab;
mod cli;
mod effects;
mod export;
mod extras;
mod interaction_surface;
mod splat;
mod tab_shell;
mod tabs;
mod terminal;
mod terminal_ide;
mod tiler;
#[cfg(feature = "typst")]
mod typst_panel;

#[cfg(test)]
mod tests;

pub(crate) use app::{App, TAB_BAR_TARGET_ID};
pub(crate) use tabs::draw;
#[cfg(feature = "typst")]
pub(crate) use tabs::emit_typst_preview;
pub(crate) use tiler::init_tiler;

const SHOWCASE_EXPORT_WIDTH: u16 = 120;
const SHOWCASE_EXPORT_HEIGHT: u16 = 36;

/// Reads the terminal shell's reduced-motion observation.
///
/// Terminal hosts expose no standard reduced-motion API, so the launching
/// shell supplies the fact through `RATS_REDUCED_MOTION`. The runtime delivers
/// it once through the declared motion-preference subscription; no draw reads it.
pub(crate) fn observed_motion_preference() -> ratcore::animation_parity::AnimationMotionPreference {
    let value = std::env::var("RATS_REDUCED_MOTION").unwrap_or_default();
    if matches!(
        value.to_ascii_lowercase().as_str(),
        "1" | "true" | "reduce" | "reduced"
    ) {
        ratcore::animation_parity::AnimationMotionPreference::ReducedMotion
    } else {
        ratcore::animation_parity::AnimationMotionPreference::FullMotion
    }
}

fn export_showcase_typst(output_path: PathBuf) -> io::Result<()> {
    let mut app = App::new();
    init_tiler(&mut app);
    let registry = export::Registry::from_tabs();
    debug_assert_eq!(
        registry.contributors().len(),
        tab_shell::export_contributors().len()
    );
    registry.assert_default_routes();
    let typst = render_to_typst_with(
        ratatui::layout::Size::new(SHOWCASE_EXPORT_WIDTH, SHOWCASE_EXPORT_HEIGHT),
        &TypstExportOptions::default(),
        |frame| {
            let _candidate = draw(frame, &mut app);
        },
    )
    .map_err(io::Error::other)?;
    fs::write(output_path, typst)
}

fn main() -> io::Result<()> {
    let was_handled = cli::maybe_handle_startup(
        std::env::args_os().skip(1),
        export_showcase_typst,
        arlan_vault::write_terminal_receipt,
        splat::run_interactive,
        splat::write_terminal_receipt,
    )?;
    if was_handled {
        return Ok(());
    }
    terminal::run_interactive()
}
