//! Inline scrollback renderer.
//!
//! Manages a ratatui `Buffer`, performs frame diffing, and emits
//! ANSI escape sequences for terminal output. Content grows into
//! scrollback via newline emission.

use crate::builder::InlineView;
use crate::widget::InlineWidget;
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratcore::inline::{self, NodeKey, ViewTree};
use std::io::Write;

type CommitCallback = Box<dyn FnMut(&NodeKey)>;

/// Inline renderer that writes styled content into terminal scrollback.
pub struct InlineRenderer {
    /// Current frame buffer.
    current: Buffer,
    /// Previous frame buffer (for diffing).
    previous: Buffer,
    /// Terminal width.
    width: u16,
    /// Number of terminal rows we've claimed via newlines.
    claimed_rows: u16,
    /// The reconciled view tree from the last rebuild.
    tree: ViewTree,
    /// The widgets corresponding to each node in the tree.
    widgets: Vec<Box<dyn InlineWidget>>,
    /// Callback fired when nodes scroll off the viewport.
    on_commit: Option<CommitCallback>,
}

impl InlineRenderer {
    /// Create a new renderer at the given terminal width.
    pub fn new(width: u16) -> Self {
        let empty = Buffer::empty(Rect::new(0, 0, width, 0));
        Self {
            current: empty.clone(),
            previous: empty,
            width,
            claimed_rows: 0,
            tree: ViewTree::new(),
            widgets: Vec::new(),
            on_commit: None,
        }
    }

    /// Set the callback for when nodes scroll off the viewport.
    pub fn on_commit<F: FnMut(&NodeKey) + 'static>(&mut self, f: F) {
        self.on_commit = Some(Box::new(f));
    }

    /// Rebuild the view tree. Reconciles against the previous tree
    /// to preserve widget state, then measures and renders.
    pub fn rebuild(&mut self, view: InlineView) {
        let (new_tree, new_widgets) = view.build();

        // Reconcile to preserve state.
        let old_nodes = std::mem::take(&mut self.tree).nodes;
        let result = inline::reconcile(old_nodes, new_tree.nodes);

        self.tree = ViewTree {
            nodes: result.nodes,
        };
        self.widgets = new_widgets;
    }

    /// Check for terminal width changes and update if needed.
    pub fn update_width(&mut self) {
        if let Ok((w, _)) = crossterm::terminal::size() {
            self.set_width(w);
        }
    }

    /// Set the terminal width, as `update_width` does after reading it. A change makes the
    /// next frame a full redraw into a new region below the old output (which the terminal
    /// re-wrapped); a zero width or an unchanged one is ignored.
    pub fn set_width(&mut self, width: u16) {
        if width == 0 || width == self.width {
            return;
        }
        self.width = width;
        // `render` turns `current` into the next frame's `previous`, so that is the buffer
        // to forget: resetting `previous` alone was overwritten by the old `current` and
        // the "full redraw" compared against the old frame, repainting only new columns.
        let empty = Buffer::empty(Rect::new(0, 0, width, 0));
        self.current = empty.clone();
        self.previous = empty;
        self.claimed_rows = 0;
    }

    /// Measure total content height, saturating at the `u16` terminal-geometry limit.
    fn measure_height(&self) -> u16 {
        self.widgets
            .iter()
            .map(|w| w.height(self.width))
            .fold(0u16, u16::saturating_add)
    }

    /// Render the current frame into the buffer and return the ANSI
    /// diff output. Call `update_width` before this if you want
    /// resize tracking.
    pub fn render(&mut self) -> Vec<u8> {
        let total_height = self.measure_height();
        // With nothing to draw and nothing on screen there is nothing to do; with rows
        // still claimed, the frame must erase them.
        if total_height == 0 && self.claimed_rows == 0 {
            return Vec::new();
        }

        // Allocate new buffer.
        let area = Rect::new(0, 0, self.width, total_height);
        let mut buf = Buffer::empty(area);

        // Render each widget into its vertical slice.
        let mut y = 0u16;
        for widget in &self.widgets {
            let h = widget.height(self.width);
            if h == 0 {
                continue;
            }
            let widget_area = Rect::new(0, y, self.width, h);
            widget.render(widget_area, &mut buf);
            y = y.saturating_add(h);
        }

        // Swap buffers.
        self.previous = std::mem::replace(&mut self.current, buf);

        // Compute diff.
        let mut output = Vec::new();
        self.write_diff(&mut output, total_height);
        output
    }

    /// Write the ANSI diff between previous and current buffers.
    fn write_diff(&mut self, output: &mut Vec<u8>, total_height: u16) {
        // Between frames the cursor is parked on the row just below the region, so it sits
        // `claimed_rows` rows below the region's top. Growth: emit newlines to claim new rows,
        // which moves the parked cursor down with them.
        let new_rows = total_height.saturating_sub(self.claimed_rows);
        for _ in 0..new_rows {
            output.extend_from_slice(b"\n");
        }
        // Rows between the region's top and the cursor right now.
        let cursor_row = self.claimed_rows.max(total_height);
        // Rows the previous frame used that this one does not: they must be erased.
        let shrunk = total_height < self.claimed_rows;
        self.claimed_rows = total_height;

        // Check if there are any changes.
        if !shrunk && !self.has_changes(total_height) {
            return;
        }

        // DEC synchronized output start.
        output.extend_from_slice(b"\x1b[?2026h");

        // Move cursor to the top of our render region.
        // We're below it after emitting newlines, so move up.
        if cursor_row > 0 {
            write!(output, "\x1b[{cursor_row}A").ok();
        }
        output.extend_from_slice(b"\r"); // column 0

        // Emit only changed cells. Every move is relative to the region: `ESC[r;cH` addresses
        // the *screen*, so rows below the first landed at the top of the terminal whenever the
        // region did not start there.
        let mut at_row = 0u16; // region row the cursor is on
        let mut next_col = 0u16; // column the cursor is at after the last write

        for row in 0..total_height {
            let mut col = 0u16;
            while col < self.width {
                let current_cell = self.current.cell(ratatui::layout::Position::new(col, row));
                let prev_cell = if row < self.previous.area.height {
                    self.previous.cell(ratatui::layout::Position::new(col, row))
                } else {
                    None
                };

                let changed = match (current_cell, prev_cell) {
                    (Some(c), Some(p)) => c != p,
                    (Some(_), None) => true,
                    _ => {
                        col += 1;
                        continue;
                    }
                };

                let cell = current_cell.unwrap();
                // A character wider than one cell covers the following cells: the buffer keeps
                // a blank there, but writing it would land after the character on the terminal
                // and shift the rest of the row (ratatui's own diff skips those cells too).
                let cell_width = display_width(cell);

                if !changed {
                    col = col.saturating_add(cell_width);
                    continue;
                }

                // Position the cursor if it is not already where this cell goes.
                if row != at_row {
                    write!(output, "\x1b[{}B", row - at_row).ok();
                    at_row = row;
                    write!(output, "\x1b[{}G", col + 1).ok();
                } else if col != next_col {
                    write!(output, "\x1b[{}G", col + 1).ok();
                }

                // Emit style + content.
                write_styled_cell(output, cell);

                next_col = col.saturating_add(cell_width);
                col = next_col;
            }
        }

        // Park on the row just below the region, where the next frame's growth starts.
        if total_height > at_row {
            write!(output, "\x1b[{}B", total_height - at_row).ok();
        }
        output.extend_from_slice(b"\r");
        if shrunk {
            // Erase from the parked row to the end of the screen: the rows the region
            // no longer uses.
            output.extend_from_slice(b"\x1b[J");
        }

        // DEC synchronized output end.
        output.extend_from_slice(b"\x1b[?2026l");
    }

    /// Check if any cells differ between current and previous buffers.
    fn has_changes(&self, total_height: u16) -> bool {
        for row in 0..total_height {
            for col in 0..self.width {
                let current = self.current.cell(ratatui::layout::Position::new(col, row));
                let prev = if row < self.previous.area.height {
                    self.previous.cell(ratatui::layout::Position::new(col, row))
                } else {
                    None
                };
                match (current, prev) {
                    (Some(c), Some(p)) if c != p => return true,
                    (Some(_), None) => return true,
                    _ => {}
                }
            }
        }
        false
    }

    /// Drop nodes fully above the viewport, whether or not a callback is set.
    /// Notify the optional callback about keyed nodes before removing them.
    pub fn process_commits(&mut self, viewport_height: u16) {
        let heights: Vec<u16> = self.widgets.iter().map(|w| w.height(self.width)).collect();

        let scroll_offset = self.claimed_rows.saturating_sub(viewport_height);
        let viewport = inline::CommitViewport {
            viewport_height,
            scroll_offset,
        };
        let committed = inline::compute_commits(&heights, viewport);

        if committed.is_empty() {
            return;
        }

        // Fire callbacks for committed nodes.
        if let Some(ref mut callback) = self.on_commit {
            for &idx in &committed {
                let index = committed_index_to_usize(idx);
                if let Some(ref key) = self.tree.nodes[index].key {
                    callback(key);
                }
            }
        }

        // Remove committed nodes (in reverse to preserve indices).
        for &idx in committed.iter().rev() {
            let index = committed_index_to_usize(idx);
            self.tree.nodes.remove(index);
            self.widgets.remove(index);
        }

        // The committed rows now belong to the terminal's history. Drop them from the live
        // region: the region starts below them, so fewer rows are claimed and the last frame
        // loses its top rows. Without this the next frame addressed the region from its old
        // top, repainted over the history, and compared rows against the wrong old rows.
        let committed_rows = committed
            .iter()
            .map(|&idx| heights[committed_index_to_usize(idx)])
            .fold(0u16, u16::saturating_add)
            .min(self.current.area.height);
        self.claimed_rows = self.claimed_rows.saturating_sub(committed_rows);
        let cells = usize::from(committed_rows) * usize::from(self.current.area.width);
        self.current.content.drain(..cells);
        self.current.area.height -= committed_rows;
    }

    /// Current terminal width.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Number of nodes in the current view tree.
    pub fn node_count(&self) -> usize {
        self.tree.nodes.len()
    }
}

fn committed_index_to_usize(index: u64) -> usize {
    usize::try_from(index).expect("committed node index must fit usize")
}

/// Terminal columns a cell's symbol occupies (at least one, so every cell is stepped over).
fn display_width(cell: &Cell) -> u16 {
    let width = unicode_width::UnicodeWidthStr::width(cell.symbol()).max(1);
    u16::try_from(width).unwrap_or(u16::MAX)
}

/// Write a styled cell's content as ANSI escape sequences.
fn write_styled_cell(output: &mut Vec<u8>, cell: &Cell) {
    use ratatui::style::Color;

    let style = cell.style();

    // Reset.
    output.extend_from_slice(b"\x1b[0m");

    // Foreground.
    match style.fg {
        Some(Color::Rgb(r, g, b)) => {
            write!(output, "\x1b[38;2;{r};{g};{b}m").ok();
        }
        Some(Color::Indexed(n)) => {
            write!(output, "\x1b[38;5;{n}m").ok();
        }
        Some(color) => {
            let code = ansi_fg_code(color);
            if code > 0 {
                write!(output, "\x1b[{code}m").ok();
            }
        }
        None => {}
    }

    // Background.
    match style.bg {
        Some(Color::Rgb(r, g, b)) => {
            write!(output, "\x1b[48;2;{r};{g};{b}m").ok();
        }
        Some(Color::Indexed(n)) => {
            write!(output, "\x1b[48;5;{n}m").ok();
        }
        Some(color) => {
            let code = ansi_bg_code(color);
            if code > 0 {
                write!(output, "\x1b[{code}m").ok();
            }
        }
        None => {}
    }

    // Modifiers.
    let mods = style.add_modifier;
    for (modifier, sequence) in MODIFIER_SEQUENCES {
        if mods.contains(modifier) {
            output.extend_from_slice(sequence);
        }
    }

    // Content.
    write!(output, "{}", cell.symbol()).ok();
}

/// SGR sequence for each text modifier ratatui can paint, in code order. Strikethrough
/// (`~~x~~`) and reverse video (selections) were previously dropped.
const MODIFIER_SEQUENCES: [(ratatui::style::Modifier, &[u8]); 9] = [
    (ratatui::style::Modifier::BOLD, b"\x1b[1m"),
    (ratatui::style::Modifier::DIM, b"\x1b[2m"),
    (ratatui::style::Modifier::ITALIC, b"\x1b[3m"),
    (ratatui::style::Modifier::UNDERLINED, b"\x1b[4m"),
    (ratatui::style::Modifier::SLOW_BLINK, b"\x1b[5m"),
    (ratatui::style::Modifier::RAPID_BLINK, b"\x1b[6m"),
    (ratatui::style::Modifier::REVERSED, b"\x1b[7m"),
    (ratatui::style::Modifier::HIDDEN, b"\x1b[8m"),
    (ratatui::style::Modifier::CROSSED_OUT, b"\x1b[9m"),
];

fn ansi_fg_code(color: ratatui::style::Color) -> u8 {
    use ratatui::style::Color;
    match color {
        Color::Black => 30,
        Color::Red => 31,
        Color::Green => 32,
        Color::Yellow => 33,
        Color::Blue => 34,
        Color::Magenta => 35,
        Color::Cyan => 36,
        Color::White | Color::Gray => 37,
        Color::DarkGray => 90,
        Color::LightRed => 91,
        Color::LightGreen => 92,
        Color::LightYellow => 93,
        Color::LightBlue => 94,
        Color::LightMagenta => 95,
        Color::LightCyan => 96,
        _ => 0,
    }
}

fn ansi_bg_code(color: ratatui::style::Color) -> u8 {
    use ratatui::style::Color;
    match color {
        Color::Black => 40,
        Color::Red => 41,
        Color::Green => 42,
        Color::Yellow => 43,
        Color::Blue => 44,
        Color::Magenta => 45,
        Color::Cyan => 46,
        Color::White | Color::Gray => 47,
        Color::DarkGray => 100,
        Color::LightRed => 101,
        Color::LightGreen => 102,
        Color::LightYellow => 103,
        Color::LightBlue => 104,
        Color::LightMagenta => 105,
        Color::LightCyan => 106,
        _ => 0,
    }
}
