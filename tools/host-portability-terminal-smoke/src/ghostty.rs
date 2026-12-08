//! Opt-in `libghostty-vt` 0.2.2 terminal-state oracle.
//!
//! This module is compiled only with the `ghostty-vt` feature. The feature
//! pins the registry crate and its sys crate exactly; building it runs the
//! sys crate's vendored Ghostty clone and Zig build. It is never part of the
//! default tools build or the root workspace.
//!
//! The adapter reports only state exposed by the pinned crate's public API.
//! In particular, the crate exposes decoded Kitty image formats and decoded
//! payload lengths, not the source `f=` code, APC chunk count, or `q=` quiet
//! level. Those [`ImageRecord`] fields are reported as zero, and the
//! provisioning receipt records the limitation.

use crate::oracle::{
    ColorSpec, GHOSTTY_VT_DEPENDENCY, GhosttyVtUnavailable, ImageRecord, PlacementRecord,
    SnapshotCell, TerminalSnapshot, TerminalStateOracle,
};
use libghostty_vt::Error;
use libghostty_vt::alloc::{Allocator, Bytes};
use libghostty_vt::kitty::graphics::{
    self, DecodePng, DecodedImage, ImageFormat, PlacementIterator,
};
use libghostty_vt::render::{CellIterator, RenderState, RowIterator};
use libghostty_vt::screen::{CellWide, GridRef, Screen};
use libghostty_vt::style::{StyleColor, Underline};
use libghostty_vt::terminal::{Options, Point, PointCoordinate, Terminal};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// Pinned crates.io version of the safe wrapper.
pub const LIBGHOSTTY_VT_VERSION: &str = "0.2.2";
/// crates.io archive SHA-256 recorded in `Cargo.lock` and the receipt.
pub const LIBGHOSTTY_VT_SHA256: &str =
    "16c7287a8dc35c3436224b39358af81ab9ea54bafa0f7ea2e068bd2a47bdcb2d";
/// Pinned crates.io version of the FFI sys crate.
pub const LIBGHOSTTY_VT_SYS_VERSION: &str = "0.2.2";
/// crates.io archive SHA-256 recorded in `Cargo.lock` and the receipt.
pub const LIBGHOSTTY_VT_SYS_SHA256: &str =
    "df233d9b287cded4bbebba3463c6df7a8bdb516c0341ed984e870ef5594c2e6f";
/// Ghostty commit pinned by `libghostty-vt-sys 0.2.2`'s build script.
pub const GHOSTTY_COMMIT: &str = "a887df42c56f6de86c0fe6da9c4eeca37931e083";
/// Zig release required by Ghostty at [`GHOSTTY_COMMIT`].
pub const ZIG_VERSION: &str = "0.15.2";
/// Zig tarball SHA-256 recorded by the provisioning receipt.
pub const ZIG_TARBALL_SHA256: &str =
    "02aa270f183da276e5b5920b1dac44a63f1a49e55050ebde3aecc9eb82f93239";
/// Optimization mode the receipt pins for the vendored build.
pub const OPTIMIZE_MODE: &str = "ReleaseFast";
/// CPU model the receipt pins for the vendored build.
pub const CPU_MODEL: &str = "baseline";
/// Installed `include/ghostty/vt.h` SHA-256. Unlike the static archive, the
/// generated header is byte-identical across build roots and Zig bootstrap
/// revisions.
pub const GHOSTTY_VT_HEADER_SHA256: &str =
    "f7c34703a6fb354dca229cc5749b811b8d87a383c02b47b4584952d6c9501cbe";
/// Profile name reported by the real oracle.
pub const PROFILE: &str = "libghostty-vt-0.2.2";

type Term = Terminal<'static, 'static>;

/// Decodes Kitty PNG payloads with the harness `png` dependency.
///
/// `libghostty-vt 0.2.2`'s `RustPngDecoder` has no public constructor, so the
/// safe public `DecodePng` hook is implemented here. This is harness code; no
/// library source is copied.
pub struct PngDecoder;

impl DecodePng for PngDecoder {
    fn decode_png<'alloc>(
        &mut self,
        alloc: &'alloc Allocator<'_>,
        data: &[u8],
    ) -> Option<DecodedImage<'alloc>> {
        use std::io::Cursor;

        let mut decoder = png::Decoder::new(Cursor::new(data));
        decoder.set_transformations(png::Transformations::ALPHA | png::Transformations::STRIP_16);
        let mut frame = decoder.read_info().ok()?;
        let mut buf = vec![0_u8; frame.output_buffer_size()?];
        let info = frame.next_frame(&mut buf).ok()?;
        let mut bytes = Bytes::new_with_alloc(alloc, info.buffer_size()).ok()?;
        bytes.copy_from_slice(&buf[..info.buffer_size()]);
        frame.finish().ok()?;
        Some(DecodedImage {
            width: info.width,
            height: info.height,
            data: bytes,
        })
    }
}

/// A terminal owned by the pinned libghostty-vt build.
pub struct GhosttyTerminal {
    terminal: Term,
    responses: Rc<RefCell<Vec<Vec<u8>>>>,
}

impl GhosttyTerminal {
    /// Creates a terminal and installs the harness PNG decoder.
    pub fn new(columns: u16, rows: u16) -> Result<Self, String> {
        let columns = columns.max(1);
        let rows = rows.max(1);
        graphics::set_png_decoder(Some(Box::new(PngDecoder)))
            .map_err(|error| format!("install PNG decoder: {error}"))?;
        let mut terminal = Terminal::new(Options {
            cols: columns,
            rows,
            max_scrollback: 4096,
        })
        .map_err(|error| format!("create terminal: {error}"))?;
        terminal
            .resize(columns, rows, 8, 16)
            .map_err(|error| format!("resize terminal: {error}"))?;
        terminal
            .set_kitty_image_storage_limit(64 * 1024 * 1024)
            .map_err(|error| format!("set image storage limit: {error}"))?;
        let responses: Rc<RefCell<Vec<Vec<u8>>>> = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&responses);
        terminal
            .on_pty_write(move |_, data| sink.borrow_mut().push(data.to_vec()))
            .map_err(|error| format!("install PTY write sink: {error}"))?;
        Ok(Self {
            terminal,
            responses,
        })
    }

    /// Feeds terminal bytes through the pinned library's VT parser.
    pub fn vt_write(&mut self, bytes: &[u8]) {
        self.terminal.vt_write(bytes);
    }

    /// Resizes the interpreted terminal and its 8x16 pixel cell geometry.
    pub fn resize(&mut self, columns: u16, rows: u16) -> Result<(), String> {
        let columns = columns.max(1);
        let rows = rows.max(1);
        self.terminal
            .resize(columns, rows, 8, 16)
            .map_err(|error| format!("resize terminal: {error}"))
    }

    /// Borrows the underlying terminal for direct API assertions.
    #[must_use]
    pub fn terminal(&self) -> &Term {
        &self.terminal
    }

    /// Mutably borrows the underlying terminal.
    pub fn terminal_mut(&mut self) -> &mut Term {
        &mut self.terminal
    }

    /// Number of response chunks captured from `on_pty_write`.
    #[must_use]
    pub fn response_count(&self) -> usize {
        self.responses.borrow().len()
    }

    /// All response chunks captured from `on_pty_write`.
    #[must_use]
    pub fn responses(&self) -> Vec<Vec<u8>> {
        self.responses.borrow().clone()
    }

    /// Whether the pinned library still holds image data for `id`.
    pub fn image_present(&self, id: u32) -> Result<bool, String> {
        let graphics = self
            .terminal
            .kitty_graphics()
            .map_err(|error| format!("kitty graphics: {error}"))?;
        Ok(graphics.image(id).is_some())
    }

    /// Reads the current placements through the pinned public API.
    pub fn placements(&self) -> Result<Vec<PlacementRecord>, String> {
        let graphics = self
            .terminal
            .kitty_graphics()
            .map_err(|error| format!("kitty graphics: {error}"))?;
        let mut iterator =
            PlacementIterator::new().map_err(|error| format!("placement iterator: {error}"))?;
        let mut placements = iterator
            .update(&graphics)
            .map_err(|error| format!("placement update: {error}"))?;
        let mut out = Vec::new();
        while let Some(placement) = placements.next() {
            let image_id = placement
                .image_id()
                .map_err(|error| format!("placement image id: {error}"))?;
            let (x, y) = match graphics.image(image_id) {
                Some(image) => match placement.viewport_pos(&image, &self.terminal) {
                    Ok(Some(position)) => (position.col.max(0) as u16, position.row.max(0) as u16),
                    _ => (0, 0),
                },
                None => (0, 0),
            };
            out.push(PlacementRecord {
                image: image_id,
                placement: placement
                    .placement_id()
                    .map_err(|error| format!("placement id: {error}"))?,
                x,
                y,
                columns: u16::try_from(
                    placement
                        .columns()
                        .map_err(|error| format!("placement columns: {error}"))?,
                )
                .unwrap_or(u16::MAX),
                rows: u16::try_from(
                    placement
                        .rows()
                        .map_err(|error| format!("placement rows: {error}"))?,
                )
                .unwrap_or(u16::MAX),
                z: placement
                    .z()
                    .map_err(|error| format!("placement z: {error}"))?,
                unicode_placeholder: placement
                    .is_virtual()
                    .map_err(|error| format!("placement virtual flag: {error}"))?,
            });
        }
        Ok(out)
    }

    /// Builds a [`TerminalSnapshot`], recording API failures instead of
    /// panicking or substituting the reference interpreter.
    #[must_use]
    pub fn snapshot(&self) -> TerminalSnapshot {
        match self.try_snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => TerminalSnapshot {
                columns: self.terminal.cols().unwrap_or(0),
                rows: self.terminal.rows().unwrap_or(0),
                cursor_column: self.terminal.cursor_x().unwrap_or(0),
                cursor_row: self.terminal.cursor_y().unwrap_or(0),
                alternate_screen: false,
                cells: Vec::new(),
                scrollback: Vec::new(),
                images: Vec::new(),
                placements: Vec::new(),
                responses: self.responses(),
                errors: vec![error],
            },
        }
    }

    fn try_snapshot(&self) -> Result<TerminalSnapshot, String> {
        let columns = self
            .terminal
            .cols()
            .map_err(|error| format!("columns: {error}"))?;
        let rows = self
            .terminal
            .rows()
            .map_err(|error| format!("rows: {error}"))?;
        let cursor_column = self
            .terminal
            .cursor_x()
            .map_err(|error| format!("cursor x: {error}"))?;
        let cursor_row = self
            .terminal
            .cursor_y()
            .map_err(|error| format!("cursor y: {error}"))?;
        let alternate_screen = matches!(
            self.terminal
                .active_screen()
                .map_err(|error| format!("active screen: {error}"))?,
            Screen::Alternate
        );

        let mut state = RenderState::new().map_err(|error| format!("render state: {error}"))?;
        let mut cells = Vec::with_capacity(usize::from(rows));
        {
            let snapshot = state
                .update(&self.terminal)
                .map_err(|error| format!("render snapshot: {error}"))?;
            let mut row_iterator =
                RowIterator::new().map_err(|error| format!("row iterator: {error}"))?;
            let mut row_iteration = row_iterator
                .update(&snapshot)
                .map_err(|error| format!("row update: {error}"))?;
            let mut row_index = 0_u32;
            while let Some(row) = row_iteration.next() {
                let raw_row = row.raw_row().map_err(|error| format!("row raw: {error}"))?;
                let has_hyperlink = raw_row
                    .has_hyperlink()
                    .map_err(|error| format!("row hyperlink flag: {error}"))?;
                let mut cell_iterator =
                    CellIterator::new().map_err(|error| format!("cell iterator: {error}"))?;
                let mut cell_iteration = cell_iterator
                    .update(row)
                    .map_err(|error| format!("cell update: {error}"))?;
                let mut row_cells = Vec::with_capacity(usize::from(columns));
                let mut column_index = 0_u16;
                while let Some(cell) = cell_iteration.next() {
                    let mut text = String::new();
                    cell.graphemes_utf8(&mut text)
                        .map_err(|error| format!("cell graphemes: {error}"))?;
                    let raw = cell
                        .raw_cell()
                        .map_err(|error| format!("cell raw: {error}"))?;
                    let wide = raw.wide().map_err(|error| format!("cell wide: {error}"))?;
                    let style = cell
                        .style()
                        .map_err(|error| format!("cell style: {error}"))?;
                    let width = match wide {
                        CellWide::Wide => 2,
                        CellWide::SpacerTail | CellWide::SpacerHead => 0,
                        CellWide::Narrow => 1,
                    };
                    let link = if has_hyperlink {
                        self.cell_link(column_index, row_index)?
                    } else {
                        None
                    };
                    row_cells.push(SnapshotCell {
                        text,
                        width,
                        fg: color_spec(style.fg_color),
                        bg: color_spec(style.bg_color),
                        bold: style.bold,
                        underline: !matches!(style.underline, Underline::None),
                        reverse: style.inverse,
                        link,
                    });
                    column_index = column_index.saturating_add(1);
                }
                cells.push(row_cells);
                row_index = row_index.saturating_add(1);
            }
        }

        let mut scrollback = Vec::new();
        let scrollback_rows = self
            .terminal
            .scrollback_rows()
            .map_err(|error| format!("scrollback rows: {error}"))?;
        for y in 0..scrollback_rows {
            let mut line = String::new();
            for x in 0..columns {
                let grid = self
                    .terminal
                    .grid_ref(Point::History(PointCoordinate {
                        x,
                        y: u32::try_from(y).map_err(|_| "history row overflow".to_string())?,
                    }))
                    .map_err(|error| format!("history cell {x},{y}: {error}"))?;
                for character in read_graphemes(&grid)
                    .map_err(|error| format!("history graphemes {x},{y}: {error}"))?
                {
                    line.push(character);
                }
            }
            scrollback.push(line.trim_end().to_string());
        }

        let (images, placements) = self.kitty_state()?;
        Ok(TerminalSnapshot {
            columns,
            rows,
            cursor_column,
            cursor_row,
            alternate_screen,
            cells,
            scrollback,
            images,
            placements,
            responses: self.responses(),
            errors: Vec::new(),
        })
    }

    fn cell_link(&self, column: u16, row: u32) -> Result<Option<String>, String> {
        let grid = self
            .terminal
            .grid_ref(Point::Viewport(PointCoordinate { x: column, y: row }))
            .map_err(|error| format!("viewport cell {column},{row}: {error}"))?;
        read_hyperlink(&grid).map_err(|error| format!("hyperlink {column},{row}: {error}"))
    }

    fn kitty_state(&self) -> Result<(Vec<ImageRecord>, Vec<PlacementRecord>), String> {
        let graphics = self
            .terminal
            .kitty_graphics()
            .map_err(|error| format!("kitty graphics: {error}"))?;
        let mut iterator =
            PlacementIterator::new().map_err(|error| format!("placement iterator: {error}"))?;
        let mut placement_iter = iterator
            .update(&graphics)
            .map_err(|error| format!("placement update: {error}"))?;
        let mut placements = Vec::new();
        let mut images = Vec::new();
        while let Some(placement) = placement_iter.next() {
            let image_id = placement
                .image_id()
                .map_err(|error| format!("placement image id: {error}"))?;
            let (x, y) = match graphics.image(image_id) {
                Some(image) => match placement.viewport_pos(&image, &self.terminal) {
                    Ok(Some(position)) => (position.col.max(0) as u16, position.row.max(0) as u16),
                    _ => (0, 0),
                },
                None => (0, 0),
            };
            placements.push(PlacementRecord {
                image: image_id,
                placement: placement
                    .placement_id()
                    .map_err(|error| format!("placement id: {error}"))?,
                x,
                y,
                columns: u16::try_from(
                    placement
                        .columns()
                        .map_err(|error| format!("placement columns: {error}"))?,
                )
                .unwrap_or(u16::MAX),
                rows: u16::try_from(
                    placement
                        .rows()
                        .map_err(|error| format!("placement rows: {error}"))?,
                )
                .unwrap_or(u16::MAX),
                z: placement
                    .z()
                    .map_err(|error| format!("placement z: {error}"))?,
                unicode_placeholder: placement
                    .is_virtual()
                    .map_err(|error| format!("placement virtual flag: {error}"))?,
            });
            if let Some(image) = graphics.image(image_id) {
                images.push(ImageRecord {
                    id: image_id,
                    format: format_code(
                        image
                            .format()
                            .map_err(|error| format!("image format: {error}"))?,
                    ),
                    pixel_width: image
                        .width()
                        .map_err(|error| format!("image width: {error}"))?,
                    pixel_height: image
                        .height()
                        .map_err(|error| format!("image height: {error}"))?,
                    payload_bytes: image
                        .data()
                        .map_err(|error| format!("image data: {error}"))?
                        .len(),
                    chunks: 0,
                    quiet: 0,
                });
            }
        }
        Ok((images, placements))
    }
}

impl TerminalStateOracle for GhosttyTerminal {
    fn feed(&mut self, bytes: &[u8]) {
        self.vt_write(bytes);
    }

    fn resize(&mut self, columns: u16, rows: u16) -> Result<(), String> {
        Self::resize(self, columns, rows)
    }

    fn snapshot(&self) -> TerminalSnapshot {
        Self::snapshot(self)
    }

    fn profile(&self) -> &'static str {
        PROFILE
    }
}

fn read_graphemes(grid: &GridRef<'_>) -> Result<Vec<char>, String> {
    let mut buffer = vec!['\0'; 32];
    loop {
        match grid.graphemes(&mut buffer) {
            Ok(length) => {
                buffer.truncate(length);
                return Ok(buffer);
            }
            Err(Error::OutOfSpace { required }) => {
                buffer.resize(required.max(buffer.len() + 1), '\0');
            }
            Err(error) => return Err(format!("{error}")),
        }
    }
}

fn read_hyperlink(grid: &GridRef<'_>) -> Result<Option<String>, String> {
    let mut buffer = vec![0_u8; 512];
    loop {
        match grid.hyperlink_uri(&mut buffer) {
            Ok(0) => return Ok(None),
            Ok(length) => {
                buffer.truncate(length);
                return String::from_utf8(buffer)
                    .map(Some)
                    .map_err(|error| format!("hyperlink UTF-8: {error}"));
            }
            Err(Error::OutOfSpace { required }) => {
                buffer.resize(required.max(buffer.len() + 1), 0);
            }
            Err(error) => return Err(format!("{error}")),
        }
    }
}

fn color_spec(color: StyleColor) -> ColorSpec {
    match color {
        StyleColor::None => ColorSpec::Default,
        StyleColor::Rgb(rgb) => ColorSpec::Rgb(rgb.r, rgb.g, rgb.b),
        StyleColor::Palette(index) => {
            let value = index.0;
            if value < 16 {
                ColorSpec::Ansi(value)
            } else {
                ColorSpec::Indexed(value)
            }
        }
    }
}

fn format_code(format: ImageFormat) -> u32 {
    match format {
        ImageFormat::Rgb => 24,
        ImageFormat::Rgba => 32,
        ImageFormat::Png => 100,
        ImageFormat::GrayAlpha | ImageFormat::Gray => 24,
        _ => 0,
    }
}

/// The opt-in oracle returned by [`crate::oracle::ghostty_vt_oracle`].
pub struct GhosttyTerminalOracle {
    terminal: GhosttyTerminal,
}

impl GhosttyTerminalOracle {
    /// Creates a 100x30 oracle terminal.
    pub fn new() -> Result<Self, GhosttyVtUnavailable> {
        GhosttyTerminal::new(100, 30)
            .map(|terminal| Self { terminal })
            .map_err(|reason| GhosttyVtUnavailable {
                dependency: GHOSTTY_VT_DEPENDENCY,
                reason,
            })
    }

    /// Borrows the underlying terminal wrapper for direct assertions.
    #[must_use]
    pub fn terminal(&self) -> &GhosttyTerminal {
        &self.terminal
    }
}

impl TerminalStateOracle for GhosttyTerminalOracle {
    fn feed(&mut self, bytes: &[u8]) {
        self.terminal.vt_write(bytes);
    }

    fn resize(&mut self, columns: u16, rows: u16) -> Result<(), String> {
        self.terminal.resize(columns, rows)
    }

    fn snapshot(&self) -> TerminalSnapshot {
        self.terminal.snapshot()
    }

    fn profile(&self) -> &'static str {
        PROFILE
    }
}

/// Runtime build facts read from the linked library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildInfo {
    /// Ghostty version string (for example `1.2.1-dev`).
    pub version: String,
    /// Ghostty build metadata, usually the committed revision.
    pub build: String,
    /// Major version.
    pub major: usize,
    /// Minor version.
    pub minor: usize,
    /// Patch version.
    pub patch: usize,
    /// Zig optimization mode of the static library.
    pub optimize: String,
    /// Whether Kitty graphics support was compiled in.
    pub kitty_graphics: bool,
}

/// Reads and validates the runtime build facts against the pinned receipt.
pub fn verify_build_info() -> Result<BuildInfo, String> {
    use libghostty_vt::build_info;

    let info = BuildInfo {
        version: build_info::version_string()
            .map_err(|error| format!("version string: {error}"))?
            .to_string(),
        build: build_info::build_version()
            .map_err(|error| format!("build version: {error}"))?
            .to_string(),
        major: build_info::major_version().map_err(|error| format!("major: {error}"))?,
        minor: build_info::minor_version().map_err(|error| format!("minor: {error}"))?,
        patch: build_info::patch_version().map_err(|error| format!("patch: {error}"))?,
        optimize: format!(
            "{:?}",
            build_info::optimize_mode().map_err(|error| format!("optimize mode: {error}"))?
        ),
        kitty_graphics: build_info::supports_kitty_graphics()
            .map_err(|error| format!("kitty graphics flag: {error}"))?,
    };
    if !info.kitty_graphics {
        return Err("libghostty build has Kitty graphics disabled".to_string());
    }
    if info.optimize != OPTIMIZE_MODE {
        return Err(format!(
            "libghostty optimize mode is {}, receipt pins {}",
            info.optimize, OPTIMIZE_MODE
        ));
    }
    if !info.build.is_empty() && !GHOSTTY_COMMIT.starts_with(&info.build) {
        return Err(format!(
            "libghostty build version {:?} does not match pinned Ghostty commit {}",
            info.build, GHOSTTY_COMMIT
        ));
    }
    Ok(info)
}

/// Verifies the exact crate/sys versions and crates.io archive checksums in a
/// `Cargo.lock`.
pub fn verify_lock_pins(lock: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(lock)
        .map_err(|error| format!("read {}: {error}", lock.display()))?;
    verify_lock_text(&text).map_err(|error| format!("{}: {error}", lock.display()))
}

fn verify_lock_text(text: &str) -> Result<(), String> {
    let mut name = None::<&str>;
    let mut version = None::<&str>;
    let mut checksum = None::<&str>;
    let mut saw_vt = false;
    let mut saw_sys = false;

    let finish = |name: Option<&str>,
                  version: Option<&str>,
                  checksum: Option<&str>,
                  saw_vt: &mut bool,
                  saw_sys: &mut bool|
     -> Result<(), String> {
        match name {
            Some("libghostty-vt") => {
                *saw_vt = true;
                if version != Some(LIBGHOSTTY_VT_VERSION) {
                    return Err(format!(
                        "libghostty-vt version {:?}, expected {}",
                        version, LIBGHOSTTY_VT_VERSION
                    ));
                }
                if checksum != Some(LIBGHOSTTY_VT_SHA256) {
                    return Err(format!(
                        "libghostty-vt checksum {:?}, expected {}",
                        checksum, LIBGHOSTTY_VT_SHA256
                    ));
                }
            }
            Some("libghostty-vt-sys") => {
                *saw_sys = true;
                if version != Some(LIBGHOSTTY_VT_SYS_VERSION) {
                    return Err(format!(
                        "libghostty-vt-sys version {:?}, expected {}",
                        version, LIBGHOSTTY_VT_SYS_VERSION
                    ));
                }
                if checksum != Some(LIBGHOSTTY_VT_SYS_SHA256) {
                    return Err(format!(
                        "libghostty-vt-sys checksum {:?}, expected {}",
                        checksum, LIBGHOSTTY_VT_SYS_SHA256
                    ));
                }
            }
            _ => {}
        }
        Ok(())
    };

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "[[package]]" {
            finish(name, version, checksum, &mut saw_vt, &mut saw_sys)?;
            name = None;
            version = None;
            checksum = None;
            continue;
        }
        if let Some(value) = trimmed.strip_prefix("name = \"") {
            name = value.strip_suffix('"');
        } else if let Some(value) = trimmed.strip_prefix("version = \"") {
            version = value.strip_suffix('"');
        } else if let Some(value) = trimmed.strip_prefix("checksum = \"") {
            checksum = value.strip_suffix('"');
        }
    }
    finish(name, version, checksum, &mut saw_vt, &mut saw_sys)?;
    if !saw_vt {
        return Err("Cargo.lock has no libghostty-vt package".to_string());
    }
    if !saw_sys {
        return Err("Cargo.lock has no libghostty-vt-sys package".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{GHOSTTY_COMMIT, LIBGHOSTTY_VT_SHA256, LIBGHOSTTY_VT_SYS_SHA256, verify_lock_text};

    fn lock(vt: &str, sys: &str) -> String {
        format!(
            "version = 4\n\n[[package]]\nname = \"libghostty-vt\"\nversion = \"0.2.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{vt}\"\n\n[[package]]\nname = \"libghostty-vt-sys\"\nversion = \"0.2.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{sys}\"\n"
        )
    }

    #[test]
    fn pinned_lock_is_accepted() {
        verify_lock_text(&lock(LIBGHOSTTY_VT_SHA256, LIBGHOSTTY_VT_SYS_SHA256))
            .expect("pinned lock");
    }

    #[test]
    fn drifted_checksum_is_rejected() {
        let error = verify_lock_text(&lock("00", LIBGHOSTTY_VT_SYS_SHA256))
            .expect_err("drifted vt checksum");
        assert!(error.contains("libghostty-vt checksum"));
        let error =
            verify_lock_text(&lock(LIBGHOSTTY_VT_SHA256, "00")).expect_err("drifted sys checksum");
        assert!(error.contains("libghostty-vt-sys checksum"));
    }

    #[test]
    fn missing_package_is_rejected() {
        let error = verify_lock_text("[[package]]\nname = \"other\"\nversion = \"1.0.0\"\n")
            .expect_err("missing crates");
        assert!(error.contains("no libghostty-vt package"));
    }

    #[test]
    fn ghostty_commit_is_full_sha1() {
        assert_eq!(GHOSTTY_COMMIT.len(), 40);
        assert!(GHOSTTY_COMMIT.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }

    #[test]
    fn real_backend_maps_text_cursor_and_style() {
        let mut terminal = super::GhosttyTerminal::new(10, 3).expect("terminal");
        terminal.vt_write(b"\x1b[1;31mhello\x1b[0m");
        let snapshot = terminal.snapshot();
        assert!(snapshot.errors.is_empty(), "{:?}", snapshot.errors);
        assert_eq!(snapshot.columns, 10);
        assert_eq!(snapshot.rows, 3);
        assert_eq!(snapshot.cursor_column, 5);
        assert_eq!(snapshot.cursor_row, 0);
        assert!(!snapshot.alternate_screen);
        let cell = snapshot.cell(0, 0).expect("first cell");
        assert_eq!(cell.text, "h");
        assert!(cell.bold);
        assert_eq!(cell.fg, super::ColorSpec::Ansi(1));
        assert_eq!(snapshot.screen_text().lines().next(), Some("hello"));
    }

    #[test]
    fn real_backend_maps_alternate_screen_and_scrollback() {
        let mut terminal = super::GhosttyTerminal::new(8, 2).expect("terminal");
        terminal.vt_write(b"one\r\ntwo\r\nthree\r\nfour");
        let snapshot = terminal.snapshot();
        assert!(snapshot.errors.is_empty(), "{:?}", snapshot.errors);
        assert!(!snapshot.scrollback.is_empty());
        assert!(snapshot.scrollback.iter().any(|line| line.contains("one")));

        terminal.vt_write(b"\x1b[?1049h");
        let snapshot = terminal.snapshot();
        assert!(snapshot.alternate_screen);
        terminal.vt_write(b"\x1b[?1049l");
        assert!(!terminal.snapshot().alternate_screen);
    }

    #[test]
    fn real_backend_build_has_kitty_graphics() {
        let info = super::verify_build_info();
        match info {
            Ok(info) => {
                assert!(info.kitty_graphics);
                assert!(!info.version.is_empty());
            }
            Err(error) => {
                // A developer build that did not request the pinned ReleaseFast
                // optimization still links the library; only the receipt build
                // must satisfy the full build-info pin.
                assert!(error.contains("optimize mode"), "{error}");
            }
        }
    }
}
