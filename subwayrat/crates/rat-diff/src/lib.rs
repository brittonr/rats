//! In-process diff viewer over caller-supplied content using `similar`.
//!
//! File identity, reads, encoding, permission, and freshness remain owned by
//! the application adapter.

use similar::ChangeTag;
use similar::TextDiff;

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::style::Modifier;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::text::Span;
use ratatui::widgets::Paragraph;
use ratatui::widgets::Wrap;

use rat_widgets::ScrollAnchor;

// ── Diff line classification ────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffLineKind {
    /// File header (synthetic `--- a/` / `+++ b/` lines)
    FileHeader,
    /// Hunk header (`@@ … @@`)
    HunkHeader,
    /// Added line
    Added,
    /// Removed line
    Removed,
    /// Context (unchanged) line
    Context,
    /// Informational (e.g. "new file", "file deleted")
    Info,
}

#[derive(Debug, Clone)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub text: String,
}

// ── Supplied content boundary ───────────────────────────────────────────────

pub const MAX_DIFF_LABEL_BYTES: usize = 1_024;
pub const MAX_DIFF_CONTENT_BYTES: usize = 16_777_216;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffOriginalContent<'a> {
    Absent,
    Present(&'a str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffCurrentContent<'a> {
    Present(&'a str),
    Missing,
    Deleted,
    Denied,
    DecodeFailed,
    ReadFailed,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffContentSnapshot<'a> {
    pub generation: u64,
    pub label: &'a str,
    pub original: DiffOriginalContent<'a>,
    pub current: DiffCurrentContent<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffDiagnostic {
    InvalidLabel,
    CapacityExceeded,
    Missing,
    Denied,
    DecodeFailed,
    ReadFailed,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffViewKind {
    Unchanged,
    New,
    Modified,
    Deleted,
}

// ── Diff view state ─────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct DiffView {
    /// The file path this diff is for (display-ready, relative)
    pub file_path: String,
    /// Parsed diff lines
    pub lines: Vec<DiffLine>,
    /// What the viewport follows; drawing resolves it without changing state.
    pub scroll_anchor: ScrollAnchor,
    /// Row offset [`ScrollAnchor::Offset`] holds the viewport at.
    pub scroll_offset: usize,
    /// Stats: lines added
    pub additions: usize,
    /// Stats: lines removed
    pub deletions: usize,
    /// Whether the diff is empty (no changes)
    pub empty: bool,
    /// Explicit supplied-content classification.
    pub kind: DiffViewKind,
}

impl DiffView {
    /// Projects one generation-bound content snapshot without reading a file.
    pub fn from_snapshot(
        expected_generation: u64,
        snapshot: DiffContentSnapshot<'_>,
    ) -> Result<Self, DiffDiagnostic> {
        validate_snapshot(expected_generation, snapshot)?;
        match (snapshot.original, snapshot.current) {
            (DiffOriginalContent::Present(old), DiffCurrentContent::Present(new)) => {
                Ok(Self::diff_texts(snapshot.label, old, new))
            }
            (DiffOriginalContent::Absent, DiffCurrentContent::Present(new)) => {
                Ok(Self::new_file(snapshot.label, new))
            }
            (DiffOriginalContent::Present(old), DiffCurrentContent::Deleted) => {
                Ok(Self::deleted_file(snapshot.label, old))
            }
            (DiffOriginalContent::Absent, DiffCurrentContent::Deleted) => {
                Ok(Self::empty_diff(snapshot.label))
            }
            (_, DiffCurrentContent::Missing) => Err(DiffDiagnostic::Missing),
            (_, DiffCurrentContent::Denied) => Err(DiffDiagnostic::Denied),
            (_, DiffCurrentContent::DecodeFailed) => Err(DiffDiagnostic::DecodeFailed),
            (_, DiffCurrentContent::ReadFailed) => Err(DiffDiagnostic::ReadFailed),
            (_, DiffCurrentContent::Stale) => Err(DiffDiagnostic::Stale),
        }
    }

    /// Diff two supplied strings using `similar`, producing classified lines.
    pub fn from_contents(file_label: &str, old: &str, new: &str) -> Result<Self, DiffDiagnostic> {
        let snapshot = DiffContentSnapshot {
            generation: 0,
            label: file_label,
            original: DiffOriginalContent::Present(old),
            current: DiffCurrentContent::Present(new),
        };
        Self::from_snapshot(0, snapshot)
    }

    fn diff_texts(file_path: &str, old: &str, new: &str) -> Self {
        if old == new {
            return Self::empty_diff(file_path);
        }

        let diff = TextDiff::from_lines(old, new);
        let mut lines = Vec::new();
        let mut additions = 0usize;
        let mut deletions = 0usize;

        // Synthetic file header
        lines.push(DiffLine {
            kind: DiffLineKind::FileHeader,
            text: format!("--- a/{file_path}"),
        });
        lines.push(DiffLine {
            kind: DiffLineKind::FileHeader,
            text: format!("+++ b/{file_path}"),
        });

        for group in diff.grouped_ops(3) {
            // Hunk header
            let (Some(first), Some(last)) = (group.first(), group.last()) else {
                continue;
            };
            let old_len = last.old_range().end - first.old_range().start;
            let new_len = last.new_range().end - first.new_range().start;
            // A non-empty range starts at its first (1-based) line; an empty one
            // starts at the line before it, so the start is 0 for an empty file.
            let old_start = first.old_range().start + usize::from(old_len > 0);
            let new_start = first.new_range().start + usize::from(new_len > 0);
            lines.push(DiffLine {
                kind: DiffLineKind::HunkHeader,
                text: format!("@@ -{old_start},{old_len} +{new_start},{new_len} @@"),
            });

            for op in &group {
                for change in diff.iter_changes(op) {
                    let (kind, prefix) = match change.tag() {
                        ChangeTag::Equal => (DiffLineKind::Context, ' '),
                        ChangeTag::Insert => {
                            additions += 1;
                            (DiffLineKind::Added, '+')
                        }
                        ChangeTag::Delete => {
                            deletions += 1;
                            (DiffLineKind::Removed, '-')
                        }
                    };
                    let value = change.as_str().unwrap_or("");
                    let text = format!("{prefix}{}", value.trim_end_matches(['\n', '\r']));
                    lines.push(DiffLine { kind, text });
                }
            }
        }

        Self {
            file_path: file_path.to_string(),
            lines,
            scroll_anchor: ScrollAnchor::Offset,
            scroll_offset: 0,
            additions,
            deletions,
            empty: false,
            kind: DiffViewKind::Modified,
        }
    }

    /// Entire file is new (no original snapshot).
    fn new_file(file_path: &str, content: &str) -> Self {
        let mut lines = vec![
            DiffLine {
                kind: DiffLineKind::Info,
                text: "new file".to_string(),
            },
            DiffLine {
                kind: DiffLineKind::FileHeader,
                text: format!("+++ b/{file_path}"),
            },
        ];
        let content_lines: Vec<&str> = content.lines().collect();
        let additions = content_lines.len();
        // An empty file has no hunk: `+1,0` would name a line that does not exist.
        if additions > 0 {
            lines.push(DiffLine {
                kind: DiffLineKind::HunkHeader,
                text: format!("@@ -0,0 +1,{additions} @@"),
            });
        }
        for l in &content_lines {
            lines.push(DiffLine {
                kind: DiffLineKind::Added,
                text: format!("+{l}"),
            });
        }
        Self {
            file_path: file_path.to_string(),
            lines,
            scroll_anchor: ScrollAnchor::Offset,
            scroll_offset: 0,
            additions,
            deletions: 0,
            empty: false,
            kind: DiffViewKind::New,
        }
    }

    /// File existed at snapshot time but has since been deleted.
    fn deleted_file(file_path: &str, content: &str) -> Self {
        let mut lines = vec![
            DiffLine {
                kind: DiffLineKind::Info,
                text: "deleted file".to_string(),
            },
            DiffLine {
                kind: DiffLineKind::FileHeader,
                text: format!("--- a/{file_path}"),
            },
        ];
        let content_lines: Vec<&str> = content.lines().collect();
        let deletions = content_lines.len();
        if deletions > 0 {
            lines.push(DiffLine {
                kind: DiffLineKind::HunkHeader,
                text: format!("@@ -1,{deletions} +0,0 @@"),
            });
        }
        for l in &content_lines {
            lines.push(DiffLine {
                kind: DiffLineKind::Removed,
                text: format!("-{l}"),
            });
        }
        Self {
            file_path: file_path.to_string(),
            lines,
            scroll_anchor: ScrollAnchor::Offset,
            scroll_offset: 0,
            additions: 0,
            deletions,
            empty: false,
            kind: DiffViewKind::Deleted,
        }
    }

    fn empty_diff(file_path: &str) -> Self {
        Self {
            file_path: file_path.to_string(),
            lines: Vec::new(),
            scroll_anchor: ScrollAnchor::Offset,
            scroll_offset: 0,
            additions: 0,
            deletions: 0,
            empty: true,
            kind: DiffViewKind::Unchanged,
        }
    }

    /// Title for the diff view header.
    pub fn title(&self) -> String {
        if self.empty {
            format!(" {} — no changes ", self.file_path)
        } else {
            format!(
                " {} — +{} −{} ",
                self.file_path, self.additions, self.deletions
            )
        }
    }

    /// Scrolls up `rows` from the current offset, anchoring there.
    pub fn scroll_up(&mut self, rows: usize) {
        self.scroll_anchor = ScrollAnchor::Offset;
        self.scroll_offset = self.scroll_offset.saturating_sub(rows);
    }

    /// Scrolls down `rows` from the current offset, anchoring there.
    pub fn scroll_down(&mut self, rows: usize) {
        self.scroll_anchor = ScrollAnchor::Offset;
        self.scroll_offset = self.scroll_offset.saturating_add(rows);
    }

    /// Anchors the viewport at the first row.
    pub fn scroll_to_top(&mut self) {
        self.scroll_anchor = ScrollAnchor::Offset;
        self.scroll_offset = 0;
    }

    /// Anchors the viewport at the last row, whatever height it is drawn at.
    pub fn scroll_to_bottom(&mut self) {
        self.scroll_anchor = ScrollAnchor::Bottom;
    }

    /// Render the diff content into `area`.
    ///
    /// `context_fg` is the foreground color for unchanged context lines.
    pub fn draw(&self, frame: &mut Frame, area: Rect, context_fg: Color) {
        if area.height == 0 || area.width == 0 {
            return;
        }

        if self.empty {
            let msg = Paragraph::new(Line::from(Span::styled(
                "No changes from original snapshot.",
                Style::default().fg(Color::DarkGray),
            )));
            frame.render_widget(msg, area);
            return;
        }

        let mut rendered: Vec<Line> = self
            .lines
            .iter()
            .map(|dl| {
                let style = match dl.kind {
                    DiffLineKind::FileHeader => Style::default()
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD),
                    DiffLineKind::HunkHeader => {
                        Style::default().fg(Color::Cyan).add_modifier(Modifier::DIM)
                    }
                    DiffLineKind::Added => Style::default().fg(Color::Green),
                    DiffLineKind::Removed => Style::default().fg(Color::Red),
                    DiffLineKind::Context => Style::default().fg(context_fg),
                    DiffLineKind::Info => Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::ITALIC),
                };
                Line::from(Span::styled(&dl.text, style))
            })
            .collect();

        // The paragraph scrolls wrapped rows, so the scroll limit has to count those: a
        // plain line count stops short of the end of any line that wraps.
        let heights: Vec<usize> = rendered
            .iter()
            .map(|line| wrapped_rows(line, area.width))
            .collect();
        let total_rows: usize = heights.iter().sum();
        let max_scroll = total_rows.saturating_sub(usize::from(area.height));
        // The model keeps the anchor; this draw resolves its own window and
        // leaves the stored offset alone.
        let scroll = match self.scroll_anchor {
            ScrollAnchor::Bottom => max_scroll,
            // A diff has no selection, so `Selection` behaves like `Offset`.
            ScrollAnchor::Selection | ScrollAnchor::Offset => self.scroll_offset.min(max_scroll),
        };

        // The paragraph's own offset is a `u16` too, so a diff taller than that is drawn from
        // the first logical line that reaches the viewport.
        let mut first_line = 0;
        let mut rows_above = 0;
        while first_line < heights.len() && rows_above + heights[first_line] <= scroll {
            rows_above += heights[first_line];
            first_line += 1;
        }
        let rows_hidden_in_first_line = u16::try_from(scroll - rows_above).unwrap_or(u16::MAX);

        let para = Paragraph::new(rendered.split_off(first_line))
            .scroll((rows_hidden_in_first_line, 0))
            .wrap(DIFF_WRAP);
        frame.render_widget(para, area);
    }
}

const DIFF_WRAP: Wrap = Wrap { trim: false };

/// Rows `line` occupies when drawn with [`DIFF_WRAP`] in `width` columns.
fn wrapped_rows(line: &Line<'_>, width: u16) -> usize {
    if line.width() <= usize::from(width) {
        return 1;
    }
    Paragraph::new(line.clone())
        .wrap(DIFF_WRAP)
        .line_count(width)
        .max(1)
}

fn validate_snapshot(
    expected_generation: u64,
    snapshot: DiffContentSnapshot<'_>,
) -> Result<(), DiffDiagnostic> {
    if snapshot.generation != expected_generation || snapshot.current == DiffCurrentContent::Stale {
        return Err(DiffDiagnostic::Stale);
    }
    if snapshot.label.is_empty() || snapshot.label.len() > MAX_DIFF_LABEL_BYTES {
        return Err(DiffDiagnostic::InvalidLabel);
    }
    let original_bytes = match snapshot.original {
        DiffOriginalContent::Absent => 0,
        DiffOriginalContent::Present(content) => content.len(),
    };
    let current_bytes = match snapshot.current {
        DiffCurrentContent::Present(content) => content.len(),
        _ => 0,
    };
    if original_bytes.saturating_add(current_bytes) > MAX_DIFF_CONTENT_BYTES {
        return Err(DiffDiagnostic::CapacityExceeded);
    }
    Ok(())
}

// ── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diff_identical() {
        let view = DiffView::from_contents("empty", "", "").unwrap();
        assert!(view.empty);
        assert_eq!(view.kind, DiffViewKind::Unchanged);
    }

    fn hunk_header(view: &DiffView) -> &str {
        view.lines
            .iter()
            .find(|line| line.kind == DiffLineKind::HunkHeader)
            .map(|line| line.text.as_str())
            .expect("a hunk header")
    }

    #[test]
    fn hunk_header_uses_the_preceding_line_for_an_empty_range() {
        // Unified diff: an empty range starts at the line before it (0 when the
        // file is empty), a non-empty one at its first line.
        let added = DiffView::from_contents("f", "", "x\n").unwrap();
        let removed = DiffView::from_contents("f", "x\n", "").unwrap();

        assert_eq!(hunk_header(&added), "@@ -0,0 +1,1 @@");
        assert_eq!(hunk_header(&removed), "@@ -1,1 +0,0 @@");
    }

    #[test]
    fn an_empty_new_or_deleted_file_has_no_hunk() {
        let snapshot = |original, current| DiffContentSnapshot {
            generation: 0,
            label: "f",
            original,
            current,
        };
        let created = snapshot(DiffOriginalContent::Absent, DiffCurrentContent::Present(""));
        let deleted = snapshot(
            DiffOriginalContent::Present(""),
            DiffCurrentContent::Deleted,
        );

        for snapshot in [created, deleted] {
            let view = DiffView::from_snapshot(0, snapshot).unwrap();
            // `+1,0` / `-1,0` would name a line that does not exist; git prints no hunk at all.
            assert!(
                view.lines
                    .iter()
                    .all(|line| line.kind != DiffLineKind::HunkHeader),
                "{:?}",
                view.lines
            );
        }
        let one_line = snapshot(
            DiffOriginalContent::Absent,
            DiffCurrentContent::Present("x\n"),
        );
        assert_eq!(
            hunk_header(&DiffView::from_snapshot(0, one_line).unwrap()),
            "@@ -0,0 +1,1 @@"
        );
    }

    #[test]
    fn crlf_line_endings_are_not_part_of_the_line_text() {
        let view = DiffView::from_contents("f", "a\r\nb\r\n", "a\r\nc\r\n").unwrap();

        let texts: Vec<&str> = view.lines.iter().map(|line| line.text.as_str()).collect();
        assert!(texts.contains(&"-b"), "{texts:?}");
        assert!(texts.contains(&"+c"), "{texts:?}");
    }

    #[test]
    fn test_diff_texts_additions() {
        let old = "line1\nline2\n";
        let new = "line1\ninserted\nline2\n";
        let view = DiffView::diff_texts("test.rs", old, new);
        assert_eq!(view.additions, 1);
        assert_eq!(view.deletions, 0);
        assert!(!view.empty);
        assert!(
            view.lines
                .iter()
                .any(|l| l.kind == DiffLineKind::HunkHeader)
        );
        assert!(
            view.lines
                .iter()
                .any(|l| l.kind == DiffLineKind::Added && l.text.contains("inserted"))
        );
    }

    #[test]
    fn test_diff_texts_deletions() {
        let old = "aaa\nbbb\nccc\n";
        let new = "aaa\nccc\n";
        let view = DiffView::diff_texts("test.rs", old, new);
        assert_eq!(view.additions, 0);
        assert_eq!(view.deletions, 1);
        assert!(
            view.lines
                .iter()
                .any(|l| l.kind == DiffLineKind::Removed && l.text.contains("bbb"))
        );
    }

    #[test]
    fn test_diff_texts_modifications() {
        let old = "hello\nworld\n";
        let new = "hello\nearth\n";
        let view = DiffView::diff_texts("test.rs", old, new);
        assert_eq!(view.additions, 1);
        assert_eq!(view.deletions, 1);
    }

    #[test]
    fn test_new_file() {
        let view = DiffView::new_file("new.rs", "fn main() {}\n");
        assert_eq!(view.additions, 1);
        assert_eq!(view.deletions, 0);
        assert!(!view.empty);
        assert!(
            view.lines
                .iter()
                .any(|l| l.kind == DiffLineKind::Info && l.text.contains("new file"))
        );
        assert!(
            view.lines
                .iter()
                .any(|l| l.kind == DiffLineKind::Added && l.text.contains("fn main"))
        );
    }

    #[test]
    fn test_deleted_file() {
        let view = DiffView::deleted_file("old.rs", "goodbye\n");
        assert_eq!(view.additions, 0);
        assert_eq!(view.deletions, 1);
        assert!(
            view.lines
                .iter()
                .any(|l| l.kind == DiffLineKind::Info && l.text.contains("deleted"))
        );
    }

    #[test]
    fn test_empty_diff() {
        let view = DiffView::empty_diff("nope.rs");
        assert!(view.empty);
        assert_eq!(view.lines.len(), 0);
    }

    #[test]
    fn test_scroll_operations() {
        let mut view = DiffView::diff_texts("f.rs", "a\n", "b\n");
        assert_eq!(view.scroll_offset, 0);
        assert_eq!(view.scroll_anchor, ScrollAnchor::Offset);
        view.scroll_down(5);
        assert_eq!(
            (view.scroll_offset, view.scroll_anchor),
            (5, ScrollAnchor::Offset)
        );
        view.scroll_up(2);
        assert_eq!(
            (view.scroll_offset, view.scroll_anchor),
            (3, ScrollAnchor::Offset)
        );
        view.scroll_to_top();
        assert_eq!(
            (view.scroll_offset, view.scroll_anchor),
            (0, ScrollAnchor::Offset)
        );
        view.scroll_to_bottom();
        assert_eq!(view.scroll_anchor, ScrollAnchor::Bottom);
        assert_eq!(
            view.scroll_offset, 0,
            "bottom anchoring must not need a sentinel offset"
        );
    }

    #[test]
    fn drawing_never_clamps_the_stored_offset() {
        let mut view = DiffView::diff_texts("f.rs", "a\n", "b\nc\n");
        view.scroll_offset = 1_000;

        let _ = draw_rows(&view, 20, 2);

        assert_eq!(
            view.scroll_offset, 1_000,
            "the draw clamped the stored offset"
        );
    }

    #[test]
    fn a_bottom_anchor_stays_at_the_bottom_across_two_heights() {
        let mut view = DiffView::from_contents("f", "a\n", "b\nc\nd\ne\n").unwrap();
        view.scroll_to_bottom();

        let short = draw_rows(&view, 20, 2);
        assert_eq!(view.scroll_anchor, ScrollAnchor::Bottom);
        assert!(short[1].starts_with("+e"), "short: {short:?}");

        let tall = draw_rows(&view, 20, 4);
        assert_eq!(view.scroll_anchor, ScrollAnchor::Bottom);
        assert!(tall[3].starts_with("+e"), "tall: {tall:?}");
    }

    /// Draws `view` into a `width` x `height` terminal and returns its rows as text.
    fn draw_rows(view: &DiffView, width: u16, height: u16) -> Vec<String> {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| view.draw(frame, frame.area(), Color::Gray))
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    #[test]
    fn scrolling_to_the_bottom_reaches_the_end_of_wrapped_lines() {
        // The added line wraps: "+" and 50 'b' make 51 cells, six rows at width 10.
        let mut view =
            DiffView::from_contents("f", "a\n", &format!("{}\n", "b".repeat(50))).unwrap();
        view.scroll_to_bottom();

        let rows = draw_rows(&view, 10, 2);

        assert_eq!(rows, ["bbbbbbbbbb", "b         "]);
    }

    #[test]
    fn scrolling_to_the_bottom_reaches_the_end_of_a_diff_taller_than_the_scroll_range() {
        // More lines than a u16 scroll offset can count: the old row count wrapped.
        let new = (0..70_000)
            .map(|index| format!("line{index}\n"))
            .collect::<String>();
        let mut view = DiffView::from_contents("big", "", &new).unwrap();
        view.scroll_to_bottom();

        let rows = draw_rows(&view, 20, 2);

        assert!(rows[1].starts_with("+line69999"), "{rows:?}");
    }

    #[test]
    fn test_title_changes() {
        let view = DiffView::diff_texts("f.rs", "a\n", "b\nc\n");
        assert!(view.title().contains("+"));
        assert!(view.title().contains("−"));
    }

    #[test]
    fn test_title_no_changes() {
        let view = DiffView::empty_diff("f.rs");
        assert!(view.title().contains("no changes"));
    }

    #[test]
    fn supplied_missing_deleted_new_and_modified_facts_remain_distinct() {
        let missing = DiffContentSnapshot {
            generation: 4,
            label: "resource-7",
            original: DiffOriginalContent::Absent,
            current: DiffCurrentContent::Missing,
        };
        let deleted = DiffContentSnapshot {
            current: DiffCurrentContent::Deleted,
            original: DiffOriginalContent::Present("old\n"),
            ..missing
        };
        let new = DiffContentSnapshot {
            current: DiffCurrentContent::Present("new\n"),
            original: DiffOriginalContent::Absent,
            ..missing
        };
        let modified = DiffContentSnapshot {
            current: DiffCurrentContent::Present("new\n"),
            original: DiffOriginalContent::Present("old\n"),
            ..missing
        };

        assert_eq!(
            DiffView::from_snapshot(4, missing).unwrap_err(),
            DiffDiagnostic::Missing
        );
        assert_eq!(
            DiffView::from_snapshot(4, deleted).unwrap().kind,
            DiffViewKind::Deleted
        );
        assert_eq!(
            DiffView::from_snapshot(4, new).unwrap().kind,
            DiffViewKind::New
        );
        assert_eq!(
            DiffView::from_snapshot(4, modified).unwrap().kind,
            DiffViewKind::Modified
        );
    }

    #[test]
    fn denied_decode_read_stale_and_capacity_fail_without_a_partial_view() {
        let base = DiffContentSnapshot {
            generation: 9,
            label: "same-display-label",
            original: DiffOriginalContent::Present("accepted"),
            current: DiffCurrentContent::Denied,
        };
        for (current, expected) in [
            (DiffCurrentContent::Denied, DiffDiagnostic::Denied),
            (
                DiffCurrentContent::DecodeFailed,
                DiffDiagnostic::DecodeFailed,
            ),
            (DiffCurrentContent::ReadFailed, DiffDiagnostic::ReadFailed),
            (DiffCurrentContent::Stale, DiffDiagnostic::Stale),
        ] {
            assert_eq!(
                DiffView::from_snapshot(9, DiffContentSnapshot { current, ..base }).unwrap_err(),
                expected
            );
        }
        assert_eq!(
            DiffView::from_snapshot(8, base).unwrap_err(),
            DiffDiagnostic::Stale
        );
        let oversized = "x".repeat(MAX_DIFF_CONTENT_BYTES + 1);
        let pressure = DiffContentSnapshot {
            current: DiffCurrentContent::Present(&oversized),
            original: DiffOriginalContent::Absent,
            ..base
        };
        assert_eq!(
            DiffView::from_snapshot(9, pressure).unwrap_err(),
            DiffDiagnostic::CapacityExceeded
        );
    }

    #[test]
    fn test_file_header_lines() {
        let view = DiffView::diff_texts("src/main.rs", "old\n", "new\n");
        let headers: Vec<_> = view
            .lines
            .iter()
            .filter(|l| l.kind == DiffLineKind::FileHeader)
            .collect();
        assert_eq!(headers.len(), 2);
        assert!(headers[0].text.starts_with("--- a/"));
        assert!(headers[1].text.starts_with("+++ b/"));
    }

    #[test]
    fn test_multiline_diff_context() {
        let old = "a\nb\nc\nd\ne\nf\ng\nh\n";
        let new = "a\nb\nc\nX\ne\nf\ng\nh\n";
        let view = DiffView::diff_texts("ctx.rs", old, new);
        let context_count = view
            .lines
            .iter()
            .filter(|l| l.kind == DiffLineKind::Context)
            .count();
        assert!(context_count > 0);
        assert_eq!(view.additions, 1);
        assert_eq!(view.deletions, 1);
    }
}
