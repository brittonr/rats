//! Deterministic terminal-state oracle used by the PTY and Kitty conformance
//! harnesses.
//!
//! This is a reference interpreter, not a Ghostty/libghostty claim. It parses
//! the subset of VT/ANSI and Kitty graphics used by the tested surfaces and
//! reconstructs cells, scrollback, image records, placements, and responses.

use std::collections::BTreeMap;
use unicode_width::UnicodeWidthChar;

/// Exact dependency the maintainers intend for the libghostty-backed oracle.
pub const GHOSTTY_VT_DEPENDENCY: &str = "libghostty-vt = \"0.2.2\" (crates.io; MSRV 1.90; default build vendors libghostty and requires Zig)";

const MAX_SCROLLBACK_ROWS: usize = 4096;
const MAX_RESPONSES: usize = 256;
const MAX_ERRORS: usize = 64;
const DEFAULT_TAB_WIDTH: u16 = 8;

/// A terminal-state oracle shared by the PTY and Kitty harnesses.
pub trait TerminalStateOracle {
    /// Feeds captured terminal bytes.
    fn feed(&mut self, bytes: &[u8]);
    /// Resizes the interpreted terminal grid.
    fn resize(&mut self, columns: u16, rows: u16) -> Result<(), String>;
    /// Returns the interpreted state at this checkpoint.
    fn snapshot(&self) -> TerminalSnapshot;
    /// Captures the visible cells and scrollback with a staleness fingerprint.
    fn read_back(&self) -> CellReadback {
        CellReadback::capture(self.profile(), self.snapshot())
    }
    /// Whether `read_back` no longer matches the current visible state.
    fn read_back_is_stale(&self, read_back: &CellReadback) -> bool {
        read_back.stale_against(self.profile(), &self.snapshot())
    }
    /// Names the interpretation profile.
    fn profile(&self) -> &'static str;
}

/// The libghostty-backed oracle could not be constructed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GhosttyVtUnavailable {
    /// Exact dependency that would supply the oracle.
    pub dependency: &'static str,
    /// Why it is not available in this build.
    pub reason: String,
}

/// Constructs the libghostty-vt oracle when that dependency is provisioned.
///
/// The default build must not compile Zig or libghostty implicitly. Without
/// the opt-in `ghostty-vt` feature this seam fails closed instead of
/// substituting the reference interpreter under a Ghostty name. With the
/// feature enabled it returns the pinned `libghostty-vt 0.2.2` adapter.
pub fn ghostty_vt_oracle() -> Result<Box<dyn TerminalStateOracle>, GhosttyVtUnavailable> {
    #[cfg(feature = "ghostty-vt")]
    {
        crate::ghostty::GhosttyTerminalOracle::new()
            .map(|oracle| Box::new(oracle) as Box<dyn TerminalStateOracle>)
    }
    #[cfg(not(feature = "ghostty-vt"))]
    {
        Err(GhosttyVtUnavailable {
            dependency: GHOSTTY_VT_DEPENDENCY,
            reason: "the opt-in ghostty-vt feature is disabled; rebuild the tools manifest with --features ghostty-vt (pinned libghostty-vt 0.2.2, Zig 0.15.2, dev-only)".to_string(),
        })
    }
}

/// Colour interpreted from SGR, OSC, or a Kitty placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorSpec {
    /// Terminal default.
    #[default]
    Default,
    /// ANSI palette index 0..=15.
    Ansi(u8),
    /// Extended palette index.
    Indexed(u8),
    /// 24-bit RGB.
    Rgb(u8, u8, u8),
}

/// One displayed cell after interpreting the byte stream.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SnapshotCell {
    /// Base character plus combining marks.
    pub text: String,
    /// Display width in cells.
    pub width: u8,
    /// Foreground colour.
    pub fg: ColorSpec,
    /// Background colour.
    pub bg: ColorSpec,
    /// Bold attribute.
    pub bold: bool,
    /// Underline attribute.
    pub underline: bool,
    /// Reverse-video attribute.
    pub reverse: bool,
    /// OSC 8 hyperlink target, when set.
    pub link: Option<String>,
}

/// One transmitted Kitty image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRecord {
    /// Image id (`i`), zero for anonymous images.
    pub id: u32,
    /// Decoded pixel format code. The reference backend reports the source
    /// `f=` code; the libghostty backend reports its decoded format as 24
    /// (RGB), 32 (RGBA), or 100 (PNG).
    pub format: u32,
    /// Source width in pixels (`s`).
    pub pixel_width: u32,
    /// Source height in pixels (`v`).
    pub pixel_height: u32,
    /// Decoded payload length.
    pub payload_bytes: usize,
    /// Number of APC chunks that formed this image. The libghostty backend
    /// does not expose chunk accounting and reports zero.
    pub chunks: u32,
    /// Whether the transmit requested response suppression. The libghostty
    /// backend does not expose the `q=` value and reports zero.
    pub quiet: u8,
}

/// One Kitty placement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementRecord {
    /// Image id (`i`).
    pub image: u32,
    /// Placement id (`p`).
    pub placement: u32,
    /// Top-left cell column.
    pub x: u16,
    /// Top-left cell row.
    pub y: u16,
    /// Placement columns (`c`).
    pub columns: u16,
    /// Placement rows (`r`).
    pub rows: u16,
    /// Z index (`z`).
    pub z: i32,
    /// Whether this is a Unicode-placeholder virtual placement (`U=1`).
    pub unicode_placeholder: bool,
}

/// Interpreted state at a checkpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSnapshot {
    /// Active grid width.
    pub columns: u16,
    /// Active grid height.
    pub rows: u16,
    /// Cursor column.
    pub cursor_column: u16,
    /// Cursor row.
    pub cursor_row: u16,
    /// Whether the alternate screen is active.
    pub alternate_screen: bool,
    /// Visible cells.
    pub cells: Vec<Vec<SnapshotCell>>,
    /// Rows scrolled into history.
    pub scrollback: Vec<String>,
    /// Transmitted images.
    pub images: Vec<ImageRecord>,
    /// Placements.
    pub placements: Vec<PlacementRecord>,
    /// Terminal responses emitted by the interpreted stream.
    pub responses: Vec<Vec<u8>>,
    /// Malformed or rejected protocol events.
    pub errors: Vec<String>,
}

impl TerminalSnapshot {
    /// Returns the visible screen as text lines, trailing blanks trimmed.
    #[must_use]
    pub fn text_lines(&self) -> Vec<String> {
        self.cells.iter().map(|row| cells_text(row)).collect()
    }

    /// Returns the visible screen with newline separators.
    #[must_use]
    pub fn screen_text(&self) -> String {
        self.text_lines().join("\n")
    }

    /// Counts non-overlapping occurrences of `needle` in the visible screen.
    #[must_use]
    pub fn count(&self, needle: &str) -> usize {
        if needle.is_empty() {
            return 0;
        }
        self.screen_text().matches(needle).count()
    }

    /// Returns the cell at a zero-based coordinate.
    #[must_use]
    pub fn cell(&self, column: u16, row: u16) -> Option<&SnapshotCell> {
        self.cells
            .get(usize::from(row))
            .and_then(|cells| cells.get(usize::from(column)))
    }

    /// Returns placements for one image.
    #[must_use]
    pub fn placements_for(&self, image: u32) -> Vec<&PlacementRecord> {
        self.placements
            .iter()
            .filter(|placement| placement.image == image)
            .collect()
    }
}

/// Bounded read-back of the visible cells and scrollback at one checkpoint.
///
/// The [`fingerprint`](Self::fingerprint) covers the dimensions, cursor,
/// alternate-screen flag, every visible cell, the scrollback rows, and the
/// image/placement counts. A read-back captured before a resize, redraw,
/// stream update, or image lifecycle change is therefore stale against the
/// current terminal, which is the check #27's scenarios need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellReadback {
    /// Interpretation profile that produced the read-back.
    pub profile: &'static str,
    /// Active grid width.
    pub columns: u16,
    /// Active grid height.
    pub rows: u16,
    /// Cursor column.
    pub cursor_column: u16,
    /// Cursor row.
    pub cursor_row: u16,
    /// Whether the alternate screen was active.
    pub alternate_screen: bool,
    /// Visible screen as trailing-trimmed text lines.
    pub lines: Vec<String>,
    /// Rows scrolled into history, trailing-trimmed.
    pub scrollback: Vec<String>,
    /// Visible image count at capture time.
    pub image_count: usize,
    /// Visible placement count at capture time.
    pub placement_count: usize,
    /// Stable fingerprint of the captured state.
    pub fingerprint: u64,
}

impl CellReadback {
    /// Captures a snapshot under `profile`.
    #[must_use]
    pub fn capture(profile: &'static str, snapshot: TerminalSnapshot) -> Self {
        let lines = snapshot.cells.iter().map(|row| cells_text(row)).collect();
        let fingerprint = viewport_fingerprint(&snapshot);
        Self {
            profile,
            columns: snapshot.columns,
            rows: snapshot.rows,
            cursor_column: snapshot.cursor_column,
            cursor_row: snapshot.cursor_row,
            alternate_screen: snapshot.alternate_screen,
            lines,
            scrollback: snapshot.scrollback,
            image_count: snapshot.images.len(),
            placement_count: snapshot.placements.len(),
            fingerprint,
        }
    }

    /// Whether this read-back no longer matches `snapshot` under `profile`.
    #[must_use]
    pub fn stale_against(&self, profile: &'static str, snapshot: &TerminalSnapshot) -> bool {
        self.profile != profile || self.fingerprint != viewport_fingerprint(snapshot)
    }
}

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fingerprint_bytes(hash: &mut u64, bytes: &[u8]) {
    for byte in bytes {
        *hash ^= u64::from(*byte);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
}

fn fingerprint_u32(hash: &mut u64, value: u32) {
    fingerprint_bytes(hash, &value.to_le_bytes());
}

fn viewport_fingerprint(snapshot: &TerminalSnapshot) -> u64 {
    let mut hash = FNV_OFFSET_BASIS;
    for dimension in [
        snapshot.columns,
        snapshot.rows,
        snapshot.cursor_column,
        snapshot.cursor_row,
    ] {
        fingerprint_bytes(&mut hash, &dimension.to_le_bytes());
    }
    fingerprint_bytes(&mut hash, &[u8::from(snapshot.alternate_screen)]);
    fingerprint_u32(
        &mut hash,
        u32::try_from(snapshot.cells.len()).unwrap_or(u32::MAX),
    );
    for row in &snapshot.cells {
        fingerprint_u32(&mut hash, u32::try_from(row.len()).unwrap_or(u32::MAX));
        for cell in row {
            fingerprint_bytes(&mut hash, cell.text.as_bytes());
            fingerprint_bytes(&mut hash, &[cell.width]);
            fingerprint_bytes(&mut hash, &color_bytes(cell.fg));
            fingerprint_bytes(&mut hash, &color_bytes(cell.bg));
            fingerprint_bytes(
                &mut hash,
                &[
                    u8::from(cell.bold),
                    u8::from(cell.underline),
                    u8::from(cell.reverse),
                ],
            );
            if let Some(link) = &cell.link {
                fingerprint_bytes(&mut hash, link.as_bytes());
            }
            fingerprint_bytes(&mut hash, &[0xff]);
        }
    }
    fingerprint_u32(
        &mut hash,
        u32::try_from(snapshot.scrollback.len()).unwrap_or(u32::MAX),
    );
    for line in &snapshot.scrollback {
        fingerprint_bytes(&mut hash, line.as_bytes());
        fingerprint_bytes(&mut hash, &[0xfe]);
    }
    fingerprint_u32(
        &mut hash,
        u32::try_from(snapshot.images.len()).unwrap_or(u32::MAX),
    );
    fingerprint_u32(
        &mut hash,
        u32::try_from(snapshot.placements.len()).unwrap_or(u32::MAX),
    );
    hash
}

fn color_bytes(color: ColorSpec) -> [u8; 5] {
    match color {
        ColorSpec::Default => [0, 0, 0, 0, 0],
        ColorSpec::Ansi(index) => [1, index, 0, 0, 0],
        ColorSpec::Indexed(index) => [2, index, 0, 0, 0],
        ColorSpec::Rgb(red, green, blue) => [3, red, green, blue, 0],
    }
}

fn internal_row_text(row: &[Cell]) -> String {
    let mut text = String::new();
    for cell in row {
        if cell.width == 0 && cell.text.is_empty() {
            continue;
        }
        if cell.text.is_empty() {
            text.push(' ');
        } else {
            text.push_str(&cell.text);
        }
    }
    text.trim_end().to_string()
}

fn cells_text(row: &[SnapshotCell]) -> String {
    let mut text = String::new();
    for cell in row {
        if cell.width == 0 && cell.text.is_empty() {
            continue;
        }
        if cell.text.is_empty() {
            text.push(' ');
        } else {
            text.push_str(&cell.text);
        }
    }
    text.trim_end().to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StyleState {
    fg: ColorSpec,
    bg: ColorSpec,
    bold: bool,
    underline: bool,
    reverse: bool,
}

impl Default for StyleState {
    fn default() -> Self {
        Self {
            fg: ColorSpec::Default,
            bg: ColorSpec::Default,
            bold: false,
            underline: false,
            reverse: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Cell {
    text: String,
    width: u8,
    style: StyleState,
    link: Option<String>,
}

impl Cell {
    fn blank() -> Self {
        Self {
            text: String::new(),
            width: 1,
            style: StyleState::default(),
            link: None,
        }
    }
}

#[derive(Debug, Clone)]
enum ParserState {
    Ground,
    Escape,
    Csi { private: bool, params: Vec<u8> },
    Osc { data: Vec<u8>, esc: bool },
    Apc { data: Vec<u8>, esc: bool },
    Dcs { esc: bool },
    Charset,
}

#[derive(Debug, Clone)]
struct PendingKitty {
    control: Vec<(String, String)>,
    payload: String,
    chunks: u32,
}

/// Reference VT interpreter.
#[derive(Debug, Clone)]
pub struct ReferenceTerminal {
    columns: u16,
    rows: u16,
    grid: Vec<Vec<Cell>>,
    primary: Option<(u16, u16, Vec<Vec<Cell>>)>,
    alternate_screen: bool,
    cursor_column: u16,
    cursor_row: u16,
    saved_cursor: Option<(u16, u16)>,
    style: StyleState,
    scroll_top: u16,
    scroll_bottom: u16,
    scrollback: Vec<String>,
    images: BTreeMap<u32, ImageRecord>,
    placements: BTreeMap<(u32, u32), PlacementRecord>,
    responses: Vec<Vec<u8>>,
    errors: Vec<String>,
    parser: ParserState,
    utf8: Vec<u8>,
    kitty: Option<PendingKitty>,
    current_link: Option<String>,
}

impl ReferenceTerminal {
    /// Creates a blank reference terminal with the supplied dimensions.
    #[must_use]
    pub fn new(columns: u16, rows: u16) -> Self {
        let columns = columns.max(1);
        let rows = rows.max(1);
        Self {
            columns,
            rows,
            grid: blank_grid(columns, rows),
            primary: None,
            alternate_screen: false,
            cursor_column: 0,
            cursor_row: 0,
            saved_cursor: None,
            style: StyleState::default(),
            scroll_top: 0,
            scroll_bottom: rows.saturating_sub(1),
            scrollback: Vec::new(),
            images: BTreeMap::new(),
            placements: BTreeMap::new(),
            responses: Vec::new(),
            errors: Vec::new(),
            parser: ParserState::Ground,
            utf8: Vec::new(),
            kitty: None,
            current_link: None,
        }
    }

    /// Resizes the interpreted grid, preserving the top-left content.
    pub fn resize(&mut self, columns: u16, rows: u16) {
        let columns = columns.max(1);
        let rows = rows.max(1);
        for row in &mut self.grid {
            row.resize(usize::from(columns), Cell::blank());
        }
        self.grid
            .resize(usize::from(rows), vec![Cell::blank(); usize::from(columns)]);
        self.columns = columns;
        self.rows = rows;
        self.cursor_column = self.cursor_column.min(columns.saturating_sub(1));
        self.cursor_row = self.cursor_row.min(rows.saturating_sub(1));
        self.scroll_top = 0;
        self.scroll_bottom = rows.saturating_sub(1);
    }

    /// Returns the number of transmitted images.
    #[must_use]
    pub fn image_count(&self) -> usize {
        self.images.len()
    }

    /// Returns the number of live placements.
    #[must_use]
    pub fn placement_count(&self) -> usize {
        self.placements.len()
    }

    /// Returns all response bytes as one vector.
    #[must_use]
    pub fn responses(&self) -> &[Vec<u8>] {
        &self.responses
    }

    fn push_error(&mut self, message: impl Into<String>) {
        if self.errors.len() < MAX_ERRORS {
            self.errors.push(message.into());
        }
    }

    fn push_response(&mut self, response: String) {
        if self.responses.len() < MAX_RESPONSES {
            self.responses.push(response.into_bytes());
        }
    }

    fn blank_row(&self) -> Vec<Cell> {
        vec![Cell::blank(); usize::from(self.columns)]
    }

    fn line_feed(&mut self) {
        if self.cursor_row == self.scroll_bottom {
            self.scroll_up(1);
        } else if self.cursor_row + 1 < self.rows {
            self.cursor_row += 1;
        }
    }

    fn reverse_index(&mut self) {
        if self.cursor_row == self.scroll_top {
            self.scroll_down(1);
        } else {
            self.cursor_row = self.cursor_row.saturating_sub(1);
        }
    }

    fn scroll_up(&mut self, count: u16) {
        debug_assert!(count > 0);
        for _ in 0..count {
            let removed = self.grid.remove(usize::from(self.scroll_top));
            if self.scroll_top == 0 && self.scroll_bottom + 1 == self.rows && !self.alternate_screen
            {
                self.scrollback.push(internal_row_text(&removed));
                if self.scrollback.len() > MAX_SCROLLBACK_ROWS {
                    self.scrollback.remove(0);
                }
            }
            let blank = self.blank_row();
            self.grid.insert(usize::from(self.scroll_bottom), blank);
        }
    }

    fn scroll_down(&mut self, count: u16) {
        for _ in 0..count {
            let blank = self.blank_row();
            self.grid.remove(usize::from(self.scroll_bottom));
            self.grid.insert(usize::from(self.scroll_top), blank);
        }
    }

    fn enter_alternate_screen(&mut self) {
        if self.alternate_screen {
            return;
        }
        let primary = std::mem::replace(&mut self.grid, blank_grid(self.columns, self.rows));
        self.primary = Some((self.columns, self.rows, primary));
        self.alternate_screen = true;
        self.cursor_column = 0;
        self.cursor_row = 0;
        self.scroll_top = 0;
        self.scroll_bottom = self.rows.saturating_sub(1);
    }

    fn leave_alternate_screen(&mut self) {
        if !self.alternate_screen {
            return;
        }
        if let Some((columns, rows, primary)) = self.primary.take() {
            self.grid = primary;
            self.columns = columns;
            self.rows = rows;
        } else {
            self.grid = blank_grid(self.columns, self.rows);
        }
        self.alternate_screen = false;
        self.scroll_top = 0;
        self.scroll_bottom = self.rows.saturating_sub(1);
        self.cursor_column = 0;
        self.cursor_row = 0;
    }

    fn print_char(&mut self, character: char) {
        if character == '\u{10EEEE}' {
            self.print_cell(character, 1);
            return;
        }
        let width = UnicodeWidthChar::width(character).unwrap_or(0);
        if width == 0 {
            let column = self.cursor_column.saturating_sub(1);
            if let Some(cell) = self
                .grid
                .get_mut(usize::from(self.cursor_row))
                .and_then(|row| row.get_mut(usize::from(column)))
            {
                cell.text.push(character);
            }
            return;
        }
        self.print_cell(character, u8::try_from(width).unwrap_or(1));
    }

    fn print_cell(&mut self, character: char, width: u8) {
        let width_cells = u16::from(width);
        if u32::from(self.cursor_column) + u32::from(width_cells) > u32::from(self.columns) {
            self.cursor_column = 0;
            self.line_feed();
        }
        let row = usize::from(self.cursor_row);
        let column = usize::from(self.cursor_column);
        if let Some(cells) = self.grid.get_mut(row) {
            let style = self.style;
            let link = self.current_link.clone();
            if let Some(cell) = cells.get_mut(column) {
                cell.text.clear();
                cell.text.push(character);
                cell.width = width;
                cell.style = style;
                cell.link = link.clone();
            }
            for offset in 1..usize::from(width_cells) {
                if let Some(cell) = cells.get_mut(column + offset) {
                    cell.text.clear();
                    cell.width = 0;
                    cell.style = style;
                    cell.link = link.clone();
                }
            }
        }
        self.cursor_column = self
            .cursor_column
            .saturating_add(width_cells)
            .min(self.columns);
    }

    fn carriage_return(&mut self) {
        self.cursor_column = 0;
    }

    fn tab(&mut self) {
        let next = (self.cursor_column / DEFAULT_TAB_WIDTH + 1) * DEFAULT_TAB_WIDTH;
        self.cursor_column = next.min(self.columns.saturating_sub(1));
    }

    fn backspace(&mut self) {
        self.cursor_column = self.cursor_column.saturating_sub(1);
    }

    fn erase_row(&mut self, row: u16, from: u16, to: u16) {
        if let Some(cells) = self.grid.get_mut(usize::from(row)) {
            for column in usize::from(from)..usize::from(to).min(cells.len()) {
                cells[column] = Cell::blank();
            }
        }
    }

    fn erase_display(&mut self, mode: u16) {
        match mode {
            0 => {
                self.erase_row(self.cursor_row, self.cursor_column, self.columns);
                for row in self.cursor_row.saturating_add(1)..self.rows {
                    self.erase_row(row, 0, self.columns);
                }
            }
            1 => {
                for row in 0..self.cursor_row {
                    self.erase_row(row, 0, self.columns);
                }
                self.erase_row(self.cursor_row, 0, self.cursor_column.saturating_add(1));
            }
            2 => {
                for row in 0..self.rows {
                    self.erase_row(row, 0, self.columns);
                }
            }
            3 => self.scrollback.clear(),
            _ => self.push_error(format!("unsupported erase-display mode {mode}")),
        }
    }

    fn erase_line(&mut self, mode: u16) {
        match mode {
            0 => self.erase_row(self.cursor_row, self.cursor_column, self.columns),
            1 => self.erase_row(self.cursor_row, 0, self.cursor_column.saturating_add(1)),
            2 => self.erase_row(self.cursor_row, 0, self.columns),
            _ => self.push_error(format!("unsupported erase-line mode {mode}")),
        }
    }

    fn apply_sgr_semicolon(&mut self, params: &str) {
        let values: Vec<u16> = params
            .split(';')
            .filter(|value| !value.is_empty())
            .filter_map(|value| value.parse::<u16>().ok())
            .collect();
        let mut index = 0;
        while index < values.len() {
            let value = values[index];
            match value {
                0 => self.style = StyleState::default(),
                1 => self.style.bold = true,
                4 => self.style.underline = true,
                7 => self.style.reverse = true,
                22 => self.style.bold = false,
                24 => self.style.underline = false,
                27 => self.style.reverse = false,
                30..=37 => self.style.fg = ColorSpec::Ansi(u8::try_from(value - 30).unwrap_or(0)),
                39 => self.style.fg = ColorSpec::Default,
                40..=47 => self.style.bg = ColorSpec::Ansi(u8::try_from(value - 40).unwrap_or(0)),
                49 => self.style.bg = ColorSpec::Default,
                90..=97 => {
                    self.style.fg = ColorSpec::Ansi(u8::try_from(value - 90 + 8).unwrap_or(8))
                }
                100..=107 => {
                    self.style.bg = ColorSpec::Ansi(u8::try_from(value - 100 + 8).unwrap_or(8));
                }
                38 | 48 => {
                    let target_is_fg = value == 38;
                    let mode = values.get(index + 1).copied().unwrap_or(0);
                    let color = match mode {
                        5 => {
                            let color = ColorSpec::Indexed(
                                u8::try_from(values.get(index + 2).copied().unwrap_or(0))
                                    .unwrap_or(0),
                            );
                            index = index.saturating_add(2);
                            color
                        }
                        2 => {
                            let color = ColorSpec::Rgb(
                                u8::try_from(values.get(index + 2).copied().unwrap_or(0))
                                    .unwrap_or(0),
                                u8::try_from(values.get(index + 3).copied().unwrap_or(0))
                                    .unwrap_or(0),
                                u8::try_from(values.get(index + 4).copied().unwrap_or(0))
                                    .unwrap_or(0),
                            );
                            index = index.saturating_add(4);
                            color
                        }
                        _ => ColorSpec::Default,
                    };
                    if target_is_fg {
                        self.style.fg = color;
                    } else {
                        self.style.bg = color;
                    }
                }
                _ => {}
            }
            index = index.saturating_add(1);
        }
    }

    fn handle_csi(&mut self, private: bool, params: &str, final_byte: u8) {
        let values: Vec<u16> = params
            .split(';')
            .filter(|value| !value.is_empty())
            .filter_map(|value| value.parse::<u16>().ok())
            .collect();
        let first = values.first().copied().unwrap_or(0);
        match final_byte {
            b'm' => self.apply_sgr_semicolon(params),
            b'H' | b'f' => {
                let row = values.first().copied().unwrap_or(1).max(1) - 1;
                let column = values.get(1).copied().unwrap_or(1).max(1) - 1;
                self.cursor_row = row.min(self.rows.saturating_sub(1));
                self.cursor_column = column.min(self.columns.saturating_sub(1));
            }
            b'A' => self.cursor_row = self.cursor_row.saturating_sub(first.max(1)),
            b'B' => {
                self.cursor_row = self
                    .cursor_row
                    .saturating_add(first.max(1))
                    .min(self.rows.saturating_sub(1));
            }
            b'C' => {
                self.cursor_column = self
                    .cursor_column
                    .saturating_add(first.max(1))
                    .min(self.columns.saturating_sub(1));
            }
            b'D' => self.cursor_column = self.cursor_column.saturating_sub(first.max(1)),
            b'G' => {
                self.cursor_column = (first.max(1) - 1).min(self.columns.saturating_sub(1));
            }
            b'd' => {
                self.cursor_row = (first.max(1) - 1).min(self.rows.saturating_sub(1));
            }
            b'E' => {
                self.cursor_column = 0;
                self.cursor_row = self
                    .cursor_row
                    .saturating_add(first.max(1))
                    .min(self.rows.saturating_sub(1));
            }
            b'F' => {
                self.cursor_column = 0;
                self.cursor_row = self.cursor_row.saturating_sub(first.max(1));
            }
            b'J' => self.erase_display(first),
            b'K' => self.erase_line(first),
            b'h' | b'l' => {
                let enable = final_byte == b'h';
                if private && matches!(first, 47 | 1047 | 1049) {
                    if enable {
                        self.enter_alternate_screen();
                    } else {
                        self.leave_alternate_screen();
                    }
                }
            }
            b'r' => {
                let top = values.first().copied().unwrap_or(1).max(1) - 1;
                let bottom = values
                    .get(1)
                    .copied()
                    .unwrap_or(self.rows)
                    .max(1)
                    .min(self.rows);
                if top < bottom {
                    self.scroll_top = top;
                    self.scroll_bottom = bottom - 1;
                }
                self.cursor_column = 0;
                self.cursor_row = 0;
            }
            b'S' => self.scroll_up(first.max(1)),
            b'T' => self.scroll_down(first.max(1)),
            b'L' => {
                for _ in 0..first.max(1) {
                    self.grid
                        .insert(usize::from(self.cursor_row), self.blank_row());
                    self.grid.remove(usize::from(self.scroll_bottom + 1));
                }
            }
            b'M' => {
                for _ in 0..first.max(1) {
                    self.grid.remove(usize::from(self.cursor_row));
                    self.grid
                        .insert(usize::from(self.scroll_bottom), self.blank_row());
                }
            }
            b'P' => {
                let count = usize::from(first.max(1));
                if let Some(cells) = self.grid.get_mut(usize::from(self.cursor_row)) {
                    let start = usize::from(self.cursor_column);
                    let end = (start + count).min(cells.len());
                    cells.drain(start..end);
                    cells.resize(usize::from(self.columns), Cell::blank());
                }
            }
            b'@' => {
                let count = usize::from(first.max(1));
                if let Some(cells) = self.grid.get_mut(usize::from(self.cursor_row)) {
                    let start = usize::from(self.cursor_column).min(cells.len());
                    for _ in 0..count {
                        cells.insert(start, Cell::blank());
                    }
                    cells.truncate(usize::from(self.columns));
                }
            }
            b'X' => {
                let count = usize::from(first.max(1));
                let end = self
                    .cursor_column
                    .saturating_add(u16::try_from(count).unwrap_or(0));
                self.erase_row(self.cursor_row, self.cursor_column, end);
            }
            b's' => self.saved_cursor = Some((self.cursor_column, self.cursor_row)),
            b'u' => {
                if let Some((column, row)) = self.saved_cursor {
                    self.cursor_column = column.min(self.columns.saturating_sub(1));
                    self.cursor_row = row.min(self.rows.saturating_sub(1));
                }
            }
            _ => {}
        }
    }

    fn handle_osc(&mut self, data: &[u8]) {
        let text = String::from_utf8_lossy(data);
        if let Some(rest) = text.strip_prefix("8;") {
            let mut parts = rest.splitn(3, ';');
            let _params = parts.next();
            let _id = parts.next();
            let uri = parts.next().unwrap_or("");
            self.current_link = if uri.is_empty() {
                None
            } else {
                Some(uri.to_string())
            };
        }
    }

    fn handle_apc(&mut self, data: &[u8]) {
        let Some(rest) = data.strip_prefix(b"G") else {
            return;
        };
        let split = rest.iter().position(|byte| *byte == b';');
        let (control, payload) = match split {
            Some(index) => (&rest[..index], &rest[index + 1..]),
            None => (rest, &b""[..]),
        };
        let control = String::from_utf8_lossy(control).into_owned();
        let payload = String::from_utf8_lossy(payload).into_owned();
        self.handle_kitty_command(&control, &payload);
    }

    fn parse_kitty_control(&mut self, control: &str) -> Option<Vec<(String, String)>> {
        let mut values = Vec::new();
        for part in control.split(',') {
            if part.is_empty() {
                continue;
            }
            let Some((key, value)) = part.split_once('=') else {
                self.push_error(format!("malformed Kitty control fragment: {part}"));
                return None;
            };
            if key.len() != 1 {
                self.push_error(format!("malformed Kitty control key: {key}"));
                return None;
            }
            values.push((key.to_string(), value.to_string()));
        }
        Some(values)
    }

    fn control_value(control: &[(String, String)], key: &str) -> Option<String> {
        control
            .iter()
            .rev()
            .find(|(candidate, _)| candidate == key)
            .map(|(_, value)| value.clone())
    }

    fn control_u32(control: &[(String, String)], key: &str) -> Option<u32> {
        Self::control_value(control, key).and_then(|value| value.parse().ok())
    }

    fn kitty_quiet(&mut self, control: &[(String, String)], ok: bool, error: &str) {
        let quiet = Self::control_u32(control, "q").unwrap_or(0);
        let suppress = if ok { quiet >= 1 } else { quiet >= 2 };
        if suppress {
            return;
        }
        let image = Self::control_u32(control, "i").unwrap_or(0);
        let placement = Self::control_u32(control, "p").unwrap_or(0);
        let body = if ok {
            "OK".to_string()
        } else {
            error.to_string()
        };
        self.push_response(format!("\x1b_Gi={image},p={placement};{body}\x1b\\"));
    }

    fn handle_kitty_command(&mut self, control_text: &str, payload: &str) {
        let Some(control) = self.parse_kitty_control(control_text) else {
            self.push_response("\x1b_G;EINVAL\x1b\\".to_string());
            return;
        };
        let action = Self::control_value(&control, "a");
        if action.is_none() {
            if let Some(pending) = self.kitty.as_mut() {
                pending.payload.push_str(payload);
                pending.chunks = pending.chunks.saturating_add(1);
                let more = Self::control_u32(&control, "m").unwrap_or(0);
                if more == 0 {
                    let finished = self.kitty.take().expect("pending kitty exists");
                    self.finish_kitty(finished);
                }
                return;
            }
            self.push_error("Kitty continuation without a pending command");
            self.kitty_quiet(&control, false, "EINVAL");
            return;
        }
        let action = action.unwrap_or_default();
        match action.as_str() {
            "t" | "T" => {
                let pending = PendingKitty {
                    control,
                    payload: payload.to_string(),
                    chunks: 1,
                };
                let more = Self::control_u32(&pending.control, "m").unwrap_or(0);
                if more == 0 {
                    self.finish_kitty(pending);
                } else {
                    self.kitty = Some(pending);
                }
            }
            "p" => {
                let image = Self::control_u32(&control, "i").unwrap_or(0);
                let placement = Self::control_u32(&control, "p").unwrap_or(0);
                if !self.images.contains_key(&image) {
                    self.push_error(format!("Kitty place for unknown image {image}"));
                    self.kitty_quiet(&control, false, "ENOENT");
                    return;
                }
                self.insert_placement(&control, image, placement);
                self.kitty_quiet(&control, true, "");
            }
            "d" => {
                self.handle_kitty_delete(&control);
            }
            "q" => {
                self.kitty_quiet(&control, true, "");
            }
            other => {
                self.push_error(format!("unsupported Kitty action {other}"));
                self.kitty_quiet(&control, false, "EINVAL");
            }
        }
    }

    fn finish_kitty(&mut self, pending: PendingKitty) {
        let decoded = match base64_decode(&pending.payload) {
            Ok(bytes) => bytes,
            Err(()) => {
                self.push_error("invalid Kitty base64 payload");
                self.kitty_quiet(&pending.control, false, "EINVAL");
                return;
            }
        };
        let image = Self::control_u32(&pending.control, "i").unwrap_or(0);
        let placement = Self::control_u32(&pending.control, "p").unwrap_or(0);
        let record = ImageRecord {
            id: image,
            format: Self::control_u32(&pending.control, "f").unwrap_or(32),
            pixel_width: Self::control_u32(&pending.control, "s").unwrap_or(0),
            pixel_height: Self::control_u32(&pending.control, "v").unwrap_or(0),
            payload_bytes: decoded.len(),
            chunks: pending.chunks,
            quiet: u8::try_from(Self::control_u32(&pending.control, "q").unwrap_or(0)).unwrap_or(0),
        };
        self.images.insert(image, record);
        let action = Self::control_value(&pending.control, "a").unwrap_or_default();
        if action == "T" {
            self.insert_placement(&pending.control, image, placement);
        }
        self.kitty_quiet(&pending.control, true, "");
    }

    fn insert_placement(&mut self, control: &[(String, String)], image: u32, placement: u32) {
        let columns = u16::try_from(Self::control_u32(control, "c").unwrap_or(0)).unwrap_or(1);
        let rows = u16::try_from(Self::control_u32(control, "r").unwrap_or(0)).unwrap_or(1);
        let unicode_placeholder = Self::control_u32(control, "U").unwrap_or(0) == 1;
        let record = PlacementRecord {
            image,
            placement,
            x: self.cursor_column,
            y: self.cursor_row,
            columns: columns.max(1),
            rows: rows.max(1),
            z: Self::control_value(control, "z")
                .and_then(|value| value.parse().ok())
                .unwrap_or(0),
            unicode_placeholder,
        };
        self.placements.insert((image, placement), record);
        if !unicode_placeholder {
            self.cursor_column = self
                .cursor_column
                .saturating_add(columns.max(1))
                .min(self.columns.saturating_sub(1));
            self.cursor_row = self
                .cursor_row
                .saturating_add(rows.max(1))
                .min(self.rows.saturating_sub(1));
        }
    }

    fn handle_kitty_delete(&mut self, control: &[(String, String)]) {
        let target = Self::control_value(control, "d").unwrap_or_default();
        let image = Self::control_u32(control, "i");
        let placement = Self::control_u32(control, "p");
        match target.as_str() {
            "a" => self.placements.clear(),
            "A" => {
                self.placements.clear();
                self.images.clear();
            }
            "i" | "I" => {
                let Some(image) = image else {
                    self.push_error("Kitty delete missing image id");
                    self.kitty_quiet(control, false, "EINVAL");
                    return;
                };
                if let Some(placement) = placement {
                    self.placements.remove(&(image, placement));
                } else {
                    self.placements
                        .retain(|(candidate, _), _| *candidate != image);
                }
                if target == "I" && placement.is_none() {
                    self.images.remove(&image);
                }
            }
            other => {
                self.push_error(format!("unsupported Kitty delete target {other}"));
                self.kitty_quiet(control, false, "EINVAL");
                return;
            }
        }
        self.kitty_quiet(control, true, "");
    }

    fn feed_byte(&mut self, byte: u8) {
        loop {
            let state = std::mem::replace(&mut self.parser, ParserState::Ground);
            match state {
                ParserState::Ground => match byte {
                    0x1b => {
                        self.parser = ParserState::Escape;
                        return;
                    }
                    0x07 => return,
                    0x08 => {
                        self.backspace();
                        return;
                    }
                    0x09 => {
                        self.tab();
                        return;
                    }
                    0x0a..=0x0b => {
                        self.line_feed();
                        return;
                    }
                    0x0d => {
                        self.carriage_return();
                        return;
                    }
                    0x00..=0x1f | 0x7f => return,
                    _ => {
                        self.utf8.push(byte);
                        self.consume_utf8();
                        return;
                    }
                },
                ParserState::Escape => {
                    self.parser = match byte {
                        b'[' => ParserState::Csi {
                            private: false,
                            params: Vec::new(),
                        },
                        b']' => ParserState::Osc {
                            data: Vec::new(),
                            esc: false,
                        },
                        b'_' => ParserState::Apc {
                            data: Vec::new(),
                            esc: false,
                        },
                        b'P' => ParserState::Dcs { esc: false },
                        b'(' | b')' | b'*' | b'+' => ParserState::Charset,
                        b'7' => {
                            self.saved_cursor = Some((self.cursor_column, self.cursor_row));
                            ParserState::Ground
                        }
                        b'8' => {
                            if let Some((column, row)) = self.saved_cursor {
                                self.cursor_column = column.min(self.columns.saturating_sub(1));
                                self.cursor_row = row.min(self.rows.saturating_sub(1));
                            }
                            ParserState::Ground
                        }
                        b'D' => {
                            self.line_feed();
                            ParserState::Ground
                        }
                        b'M' => {
                            self.reverse_index();
                            ParserState::Ground
                        }
                        b'E' => {
                            self.cursor_column = 0;
                            self.line_feed();
                            ParserState::Ground
                        }
                        b'c' => {
                            let columns = self.columns;
                            let rows = self.rows;
                            *self = Self::new(columns, rows);
                            ParserState::Ground
                        }
                        _ => ParserState::Ground,
                    };
                    return;
                }
                ParserState::Csi {
                    mut private,
                    mut params,
                } => {
                    match byte {
                        b'?' if params.is_empty() => private = true,
                        0x20..=0x3f => params.push(byte),
                        0x40..=0x7e => {
                            let text = String::from_utf8_lossy(&params).into_owned();
                            self.parser = ParserState::Ground;
                            self.handle_csi(private, &text, byte);
                            return;
                        }
                        0x1b => {
                            self.parser = ParserState::Escape;
                            return;
                        }
                        _ => {}
                    }
                    self.parser = ParserState::Csi { private, params };
                    return;
                }
                ParserState::Osc { mut data, mut esc } => {
                    if esc {
                        if byte == b'\\' {
                            self.parser = ParserState::Ground;
                            self.handle_osc(&data);
                            return;
                        }
                        data.push(b'\\');
                        esc = false;
                    }
                    match byte {
                        0x07 => {
                            self.parser = ParserState::Ground;
                            self.handle_osc(&data);
                            return;
                        }
                        0x1b => esc = true,
                        _ => data.push(byte),
                    }
                    self.parser = ParserState::Osc { data, esc };
                    return;
                }
                ParserState::Apc { mut data, mut esc } => {
                    if esc {
                        if byte == b'\\' {
                            self.parser = ParserState::Ground;
                            self.handle_apc(&data);
                            return;
                        }
                        data.push(b'\\');
                        esc = false;
                    }
                    match byte {
                        0x1b => esc = true,
                        _ => data.push(byte),
                    }
                    self.parser = ParserState::Apc { data, esc };
                    return;
                }
                ParserState::Dcs { mut esc } => {
                    if esc {
                        if byte == b'\\' {
                            self.parser = ParserState::Ground;
                            return;
                        }
                        esc = false;
                    }
                    if byte == 0x1b {
                        esc = true;
                    }
                    self.parser = ParserState::Dcs { esc };
                    return;
                }
                ParserState::Charset => {
                    self.parser = ParserState::Ground;
                    return;
                }
            }
        }
    }

    fn consume_utf8(&mut self) {
        loop {
            let Some(character) = decode_utf8_prefix(&self.utf8) else {
                if self.utf8.len() >= 4 {
                    self.utf8.clear();
                }
                return;
            };
            let consumed = character.len_utf8();
            self.utf8.drain(..consumed);
            self.print_char(character);
        }
    }

    /// Feeds captured bytes into the interpreter.
    pub fn feed(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.feed_byte(*byte);
        }
    }

    /// Takes the interpreted state at this checkpoint.
    #[must_use]
    pub fn snapshot(&self) -> TerminalSnapshot {
        let cells = self
            .grid
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| SnapshotCell {
                        text: cell.text.clone(),
                        width: cell.width,
                        fg: cell.style.fg,
                        bg: cell.style.bg,
                        bold: cell.style.bold,
                        underline: cell.style.underline,
                        reverse: cell.style.reverse,
                        link: cell.link.clone(),
                    })
                    .collect()
            })
            .collect();
        TerminalSnapshot {
            columns: self.columns,
            rows: self.rows,
            cursor_column: self.cursor_column,
            cursor_row: self.cursor_row,
            alternate_screen: self.alternate_screen,
            cells,
            scrollback: self.scrollback.clone(),
            images: self.images.values().cloned().collect(),
            placements: self.placements.values().cloned().collect(),
            responses: self.responses.clone(),
            errors: self.errors.clone(),
        }
    }
}

impl TerminalStateOracle for ReferenceTerminal {
    fn feed(&mut self, bytes: &[u8]) {
        Self::feed(self, bytes);
    }

    fn resize(&mut self, columns: u16, rows: u16) -> Result<(), String> {
        Self::resize(self, columns, rows);
        Ok(())
    }

    fn snapshot(&self) -> TerminalSnapshot {
        Self::snapshot(self)
    }

    fn profile(&self) -> &'static str {
        "rats-reference-vt-oracle-v1"
    }
}

fn blank_grid(columns: u16, rows: u16) -> Vec<Vec<Cell>> {
    vec![vec![Cell::blank(); usize::from(columns)]; usize::from(rows)]
}

fn decode_utf8_prefix(bytes: &[u8]) -> Option<char> {
    let first = *bytes.first()?;
    let length = match first {
        0x00..=0x7f => 1,
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => {
            return None;
        }
    };
    if bytes.len() < length {
        return None;
    }
    std::str::from_utf8(&bytes[..length])
        .ok()
        .and_then(|text| text.chars().next())
}

fn base64_decode(text: &str) -> Result<Vec<u8>, ()> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .map_err(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terminal() -> ReferenceTerminal {
        ReferenceTerminal::new(20, 5)
    }

    #[test]
    fn ordered_records_and_redraw_are_visible_once() {
        let mut terminal = terminal();
        terminal.feed(b"alpha\r\nbravo\r\ncharlie");
        let snapshot = terminal.snapshot();
        assert_eq!(snapshot.text_lines()[0], "alpha");
        assert_eq!(snapshot.text_lines()[1], "bravo");
        assert_eq!(snapshot.text_lines()[2], "charlie");
        terminal.feed(b"\x1b[H");
        terminal.feed(b"alpha\r\nbravo\r\ncharlie");
        let snapshot = terminal.snapshot();
        assert_eq!(snapshot.count("alpha"), 1);
        assert_eq!(snapshot.count("bravo"), 1);
        assert_eq!(snapshot.count("charlie"), 1);
    }

    #[test]
    fn deleted_reordered_and_duplicated_content_are_detected() {
        let mut deleted = terminal();
        deleted.feed(b"alpha\r\nbravo");
        assert_eq!(deleted.snapshot().count("charlie"), 0);

        let mut reordered = terminal();
        reordered.feed(b"bravo\r\nalpha");
        let lines = reordered.snapshot().text_lines();
        assert_eq!(lines[0], "bravo");
        assert_ne!(lines[0], "alpha");

        let mut duplicated = terminal();
        duplicated.feed(b"alpha\r\nbravo\r\nalpha");
        assert_eq!(duplicated.snapshot().count("alpha"), 2);
    }

    #[test]
    fn wide_and_combining_characters_occupy_real_cells() {
        let mut terminal = terminal();
        terminal.feed("你好".as_bytes());
        terminal.feed("e\u{0301}".as_bytes());
        let snapshot = terminal.snapshot();
        assert_eq!(snapshot.cell(0, 0).expect("wide cell").width, 2);
        assert_eq!(snapshot.cell(0, 0).expect("wide cell").text, "你");
        assert_eq!(snapshot.cell(2, 0).expect("wide cell").width, 2);
        assert_eq!(snapshot.cell(2, 0).expect("wide cell").text, "好");
        assert_eq!(
            snapshot.cell(4, 0).expect("combining cell").text,
            "e\u{0301}"
        );
    }

    #[test]
    fn resize_preserves_content_and_exposes_stale_viewports() {
        let mut terminal = terminal();
        terminal.feed(b"viewport=20x5");
        terminal.resize(40, 10);
        let snapshot = terminal.snapshot();
        assert_eq!(snapshot.columns, 40);
        assert_eq!(snapshot.rows, 10);
        assert_eq!(snapshot.text_lines()[0], "viewport=20x5");
        // A resize that never redraws leaves stale content; the expected new
        // viewport string is absent.
        assert_eq!(snapshot.count("viewport=40x10"), 0);
    }

    #[test]
    fn cell_readback_flags_resize_redraw_and_stream_changes() {
        let mut terminal = terminal();
        terminal.feed(b"alpha");
        let before = terminal.read_back();
        assert_eq!(before.lines[0], "alpha");
        assert!(!terminal.read_back_is_stale(&before));

        TerminalStateOracle::resize(&mut terminal, 40, 10).expect("resize");
        assert!(terminal.read_back_is_stale(&before));
        let resized = terminal.read_back();
        assert_eq!(resized.columns, 40);
        assert_eq!(resized.rows, 10);
        assert_eq!(resized.lines[0], "alpha");
        assert!(!terminal.read_back_is_stale(&resized));

        terminal.feed(b"\x1b[2;1Hbravo");
        assert!(terminal.read_back_is_stale(&resized));
        let streamed = terminal.read_back();
        assert_eq!(streamed.lines[1], "bravo");
        assert!(!terminal.read_back_is_stale(&streamed));
    }

    #[test]
    fn kitty_chunks_placements_and_quiet_responses_are_interpreted() {
        let mut terminal = terminal();
        terminal.feed(b"\x1b_Ga=T,q=2,i=42,p=7,f=100,c=4,r=2,m=1;QUJD\x1b\\");
        terminal.feed(b"\x1b_Gm=0;REVG\x1b\\");
        let snapshot = terminal.snapshot();
        assert_eq!(snapshot.images.len(), 1);
        assert_eq!(snapshot.images[0].payload_bytes, 6);
        assert_eq!(snapshot.images[0].chunks, 2);
        assert_eq!(snapshot.placements.len(), 1);
        assert_eq!(snapshot.placements[0].columns, 4);
        assert_eq!(snapshot.placements[0].rows, 2);
        assert!(snapshot.responses.is_empty());

        terminal.feed(b"\x1b_Ga=d,d=i,i=42,p=7\x1b\\");
        assert!(terminal.snapshot().placements.is_empty());
        assert_eq!(terminal.snapshot().images.len(), 1);
        terminal.feed(b"\x1b_Ga=d,d=I,i=42\x1b\\");
        assert!(terminal.snapshot().images.is_empty());
    }

    #[test]
    fn default_quiet_level_replies_and_q2_suppresses() {
        let mut terminal = terminal();
        terminal.feed(b"\x1b_Ga=T,i=1,p=1,f=100,c=1,r=1;QUJD\x1b\\");
        assert_eq!(terminal.responses().len(), 1);
        terminal.feed(b"\x1b_Ga=T,q=2,i=2,p=2,f=100,c=1,r=1;QUJD\x1b\\");
        assert_eq!(terminal.responses().len(), 1);
    }

    #[test]
    fn malformed_kitty_control_is_rejected_without_fake_image_state() {
        let mut terminal = terminal();
        terminal.feed(b"\x1b_Ggarbage\x1b\\");
        let snapshot = terminal.snapshot();
        assert!(snapshot.images.is_empty());
        assert!(!snapshot.errors.is_empty());
    }

    #[test]
    fn unicode_placeholder_cells_keep_the_image_id_in_the_foreground() {
        let mut terminal = terminal();
        terminal.feed(b"\x1b_Ga=T,q=2,i=42,p=7,f=100,c=2,r=1,U=1;QUJD\x1b\\");
        terminal.feed(
            "\x1b[38;2;42;0;0m\u{10EEEE}\u{0305}\u{0305}\u{10EEEE}\u{0305}\u{030D}".as_bytes(),
        );
        let snapshot = terminal.snapshot();
        assert_eq!(snapshot.placements.len(), 1);
        assert!(snapshot.placements[0].unicode_placeholder);
        assert_eq!(
            snapshot.cell(0, 0).expect("placeholder").text,
            "\u{10EEEE}\u{0305}\u{0305}"
        );
        assert_eq!(
            snapshot.cell(0, 0).expect("placeholder").fg,
            ColorSpec::Rgb(42, 0, 0)
        );
    }

    #[cfg(not(feature = "ghostty-vt"))]
    #[test]
    fn ghostty_seam_names_the_exact_unavailable_dependency() {
        let error = match ghostty_vt_oracle() {
            Ok(_) => panic!("libghostty is not provisioned"),
            Err(error) => error,
        };
        assert!(error.dependency.contains("libghostty-vt"));
        assert!(error.dependency.contains("0.2.2"));
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_seam_returns_the_pinned_real_backend() {
        let oracle = ghostty_vt_oracle().expect("pinned libghostty-vt backend");
        assert_eq!(oracle.profile(), crate::ghostty::PROFILE);
        assert!(oracle.snapshot().errors.is_empty());
    }
}
