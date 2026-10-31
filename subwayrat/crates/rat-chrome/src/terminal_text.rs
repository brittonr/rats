//! Grapheme-safe terminal-cell text measurement, truncation, and wrapping.
//!
//! This module is the single renderer-owned terminal-text helper for
//! `rat-chrome`. Byte positions, Unicode scalar values, grapheme clusters,
//! and terminal display cells are distinct domains; every operation here
//! segments text into extended grapheme clusters first and measures each
//! cluster with the workspace Unicode cell-width policy
//! ([`unicode_width::UnicodeWidthStr::width`] over the whole cluster), the
//! same policy used by `rat-selection` snapshots.
//!
//! Measurement conversions to [`u16`] saturate. Long untrusted labels must
//! not overflow terminal geometry.
//!
//! # Truncation policy
//!
//! Plain truncation returns the longest grapheme prefix whose total cell
//! width fits the requested width. It never returns half of a wide grapheme;
//! when no grapheme fits, the result is empty.
//!
//! Ellipsis truncation is a separate operation: it reserves the one-cell
//! ellipsis first. The documented narrow-width rule is:
//!
//! - a zero-cell budget renders an empty string, and
//! - a budget of at most one cell renders only the ellipsis.
//!
//! # Wrapping policy
//!
//! Bounded wrapping preserves explicit newlines, prefers ASCII-space
//! boundaries after non-space content, and trims the spaces at those
//! boundaries. Leading indentation is not a soft-wrap boundary: using it
//! could create an empty row or overflow the next wide grapheme. An overwide
//! grapheme occupies one output row by itself so wrapping always makes
//! progress and never drops content. A zero-cell width returns exactly one
//! bounded row per explicit input line.

use unicode_segmentation::UnicodeSegmentation as _;
use unicode_width::UnicodeWidthStr;

/// Single-cell horizontal ellipsis used by truncation and breadcrumbs.
pub const ELLIPSIS: &str = "…";

/// Terminal-cell width of [`ELLIPSIS`].
pub const ELLIPSIS_WIDTH: u16 = 1;

/// ASCII space used as the preferred wrap boundary.
const WRAP_BOUNDARY: &str = " ";

/// Terminal-cell display width of `text`, saturated to [`u16`].
pub fn text_width(text: &str) -> u16 {
    UnicodeWidthStr::width(text).min(usize::from(u16::MAX)) as u16
}

/// Longest grapheme prefix of `text` that fits `max_width` cells.
///
/// The result never splits an extended grapheme cluster. When the first
/// grapheme alone exceeds `max_width`, the result is empty.
pub fn truncate_to_width(text: &str, max_width: u16) -> String {
    let budget = usize::from(max_width);
    if UnicodeWidthStr::width(text) <= budget {
        return text.to_string();
    }

    let mut end = 0;
    let mut used: usize = 0;
    for (offset, grapheme) in text.grapheme_indices(true) {
        let width = UnicodeWidthStr::width(grapheme);
        if used.saturating_add(width) > budget {
            break;
        }
        used = used.saturating_add(width);
        end = offset + grapheme.len();
    }
    text[..end].to_string()
}

/// Longest grapheme prefix of `text` plus one trailing ellipsis that fits
/// `max_width` cells.
///
/// See the [module documentation](self) for the narrow-width rule: a
/// zero-cell budget returns an empty string and a budget of at most one cell
/// returns only the ellipsis.
pub fn truncate_to_width_with_ellipsis(text: &str, max_width: u16) -> String {
    let budget = usize::from(max_width);
    if UnicodeWidthStr::width(text) <= budget {
        return text.to_string();
    }
    if budget == 0 {
        return String::new();
    }
    if budget <= usize::from(ELLIPSIS_WIDTH) {
        return ELLIPSIS.to_string();
    }

    let content_budget = u16::try_from(budget - usize::from(ELLIPSIS_WIDTH)).unwrap_or(u16::MAX);
    let mut truncated = truncate_to_width(text, content_budget);
    truncated.push_str(ELLIPSIS);
    truncated
}

/// Wrap `text` into bounded rows of at most `max_width` cells.
///
/// Explicit newlines are preserved as row boundaries. Wrapping prefers
/// ASCII-space boundaries and trims the spaces at those boundaries. An
/// overwide grapheme occupies one row by itself. A zero-cell width returns
/// exactly one row per explicit input line.
pub fn wrap_bounded(text: &str, max_width: u16) -> Vec<String> {
    if max_width == 0 {
        return text.split('\n').map(|_| String::new()).collect();
    }

    let mut rows = Vec::new();
    for raw_line in text.split('\n') {
        wrap_single_line(raw_line, max_width, &mut rows);
    }
    rows
}

fn wrap_single_line(raw_line: &str, max_width: u16, rows: &mut Vec<String>) {
    let budget = usize::from(max_width);
    let rows_before_line = rows.len();
    let mut row: Vec<&str> = Vec::new();
    let mut used: usize = 0;
    let mut boundary_space: Option<usize> = None;
    let mut skip_boundary_spaces = false;

    for grapheme in raw_line.graphemes(true) {
        if skip_boundary_spaces && grapheme == WRAP_BOUNDARY {
            continue;
        }
        skip_boundary_spaces = false;
        let width = UnicodeWidthStr::width(grapheme);
        if !row.is_empty() && used.saturating_add(width) > budget {
            if grapheme == WRAP_BOUNDARY {
                // Drop the entire run of boundary spaces, not just its first.
                let trimmed = trim_boundary_spaces(&row);
                if !trimmed.is_empty() {
                    rows.push(trimmed);
                }
                row.clear();
                used = 0;
                boundary_space = None;
                skip_boundary_spaces = true;
                continue;
            }
            if let Some(space_index) = boundary_space
                .filter(|&index| row[..index].iter().any(|part| *part != WRAP_BOUNDARY))
            {
                // Emit the row before the boundary space; the space is trimmed
                // and the remainder starts the next row.
                rows.push(trim_boundary_spaces(&row[..space_index]));
                row = row[space_index + 1..].to_vec();
                used = row
                    .iter()
                    .map(|part| UnicodeWidthStr::width(*part))
                    .fold(0usize, |total, width| total.saturating_add(width));
                boundary_space = None;
            } else {
                // Hard break at a grapheme boundary. An overwide grapheme is
                // already alone in the row and keeps its own output row.
                rows.push(row.concat());
                row.clear();
                used = 0;
                boundary_space = None;
            }
        }

        if grapheme == WRAP_BOUNDARY {
            boundary_space = Some(row.len());
        }
        row.push(grapheme);
        used = used.saturating_add(width);
    }

    // A dropped terminal boundary space is not another row, but an explicit
    // empty input line still contributes one.
    if !row.is_empty() || rows.len() == rows_before_line {
        rows.push(row.concat());
    }
}

fn trim_boundary_spaces(row: &[&str]) -> String {
    let mut end = row.len();
    while end > 0 && row[end - 1] == WRAP_BOUNDARY {
        end -= 1;
    }
    row[..end].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NARROW: u16 = 3;
    const WIDE: u16 = 4;

    /// One ZWJ emoji family: multiple scalars, one grapheme.
    const FAMILY: &str = "👨‍👩‍👧";

    /// One regional-indicator flag: two scalars, one grapheme, two cells.
    const FLAG: &str = "🇺🇸";

    /// Base letter plus combining acute: two scalars, one grapheme.
    const COMBINING: &str = "e\u{0301}";

    /// Fisted hand plus skin-tone modifier.
    const SKIN_TONE: &str = "👍🏽";

    /// Heart plus variation selector 16.
    const VARIATION_SELECTOR: &str = "❤️";

    #[test]
    fn width_counts_cells_not_scalars_or_bytes() {
        // Bytes, scalars, graphemes, and cells all differ.
        let sample = "漢aé🇺🇸";
        assert_eq!(sample.len(), 14);
        assert_eq!(sample.chars().count(), 5);
        assert_eq!(sample.graphemes(true).count(), 4);
        assert_eq!(text_width(sample), 6);
    }

    #[test]
    fn width_saturates_instead_of_overflowing() {
        let label = "a".repeat(70_000);
        assert_eq!(text_width(&label), u16::MAX);
    }

    #[test]
    fn truncation_returns_input_when_it_fits() {
        assert_eq!(truncate_to_width("abc", NARROW), "abc");
        assert_eq!(truncate_to_width("", NARROW), "");
        assert_eq!(truncate_to_width_with_ellipsis("ab", NARROW), "ab");
    }

    #[test]
    fn truncation_keeps_cjk_graphemes_whole() {
        assert_eq!(truncate_to_width("漢字漢字", NARROW), "漢");
        assert_eq!(truncate_to_width("漢字", WIDE), "漢字");
    }

    #[test]
    fn truncation_keeps_combining_marks_whole() {
        let source = format!("{COMBINING}{COMBINING}{COMBINING}");
        assert_eq!(truncate_to_width(&source, NARROW), COMBINING.repeat(3));
        assert_eq!(truncate_to_width(&source, 1), COMBINING);
    }

    #[test]
    fn truncation_keeps_zwj_families_flags_and_modifiers_whole() {
        for grapheme in [FAMILY, FLAG, SKIN_TONE, VARIATION_SELECTOR] {
            let source = format!("{grapheme}{grapheme}");
            let truncated = truncate_to_width(&source, NARROW);
            for piece in truncated.graphemes(true) {
                assert!(
                    piece == grapheme,
                    "truncation of {source:?} split the grapheme {grapheme:?}"
                );
            }
            assert!(UnicodeWidthStr::width(truncated.as_str()) <= usize::from(NARROW));
        }
    }

    #[test]
    fn truncation_returns_empty_when_no_grapheme_fits() {
        assert_eq!(truncate_to_width("漢", 1), "");
        assert_eq!(truncate_to_width(FAMILY, 1), "");
    }

    #[test]
    fn ellipsis_truncation_follows_the_narrow_width_rule() {
        assert_eq!(truncate_to_width_with_ellipsis("abcdef", 0), "");
        assert_eq!(truncate_to_width_with_ellipsis("abcdef", 1), ELLIPSIS);
        assert_eq!(truncate_to_width_with_ellipsis("abcdef", 2), "a…");
        assert_eq!(truncate_to_width_with_ellipsis("abcdef", NARROW), "ab…");
    }

    #[test]
    fn ellipsis_truncation_keeps_wide_graphemes_whole() {
        assert_eq!(truncate_to_width_with_ellipsis("漢字", NARROW), "漢…");
        // The two-cell budget cannot hold a wide grapheme plus the ellipsis.
        assert_eq!(truncate_to_width_with_ellipsis("漢字", 2), "…");
        assert_eq!(truncate_to_width_with_ellipsis("漢字字", 5), "漢字…");
    }

    #[test]
    fn ellipsis_truncation_never_splits_a_grapheme() {
        let source = format!("{FAMILY}{FAMILY}");
        let truncated = truncate_to_width_with_ellipsis(&source, NARROW);
        assert!(
            truncated == ELLIPSIS || truncated == format!("{FAMILY}{ELLIPSIS}"),
            "unexpected truncation {truncated:?}"
        );
        for piece in truncated.graphemes(true) {
            assert!(
                piece == ELLIPSIS || piece == FAMILY,
                "ellipsis truncation split {source:?}"
            );
        }
    }

    #[test]
    fn wrapping_preserves_explicit_newlines_and_empty_lines() {
        assert_eq!(wrap_bounded("a\n\nb", WIDE), vec!["a", "", "b"]);
        assert_eq!(wrap_bounded("", WIDE), vec![""]);
        assert_eq!(wrap_bounded("\n", WIDE), vec!["", ""]);
    }

    #[test]
    fn wrapping_prefers_space_boundaries_and_trims_them() {
        assert_eq!(wrap_bounded("aa bb", NARROW), vec!["aa", "bb"]);
        assert_eq!(
            wrap_bounded("aaaa bbbb", NARROW),
            vec!["aaa", "a", "bbb", "b"]
        );
        assert_eq!(wrap_bounded("a  b", NARROW), vec!["a", "b"]);
        assert_eq!(wrap_bounded("aa  bb", WIDE), vec!["aa", "bb"]);
    }

    #[test]
    fn wrapping_drops_overflow_boundary_spaces_without_adding_rows() {
        assert_eq!(wrap_bounded("abc ", NARROW), vec!["abc"]);
        assert_eq!(wrap_bounded("abc    ", NARROW), vec!["abc"]);
        assert_eq!(wrap_bounded("abc    def", NARROW), vec!["abc", "def"]);
        assert_eq!(wrap_bounded("abc \n", NARROW), vec!["abc", ""]);
    }

    #[test]
    fn wrapping_leading_spaces_preserves_width_without_empty_rows() {
        for (text, width, expected) in [
            (" abc漢", 4, vec![" abc", "漢"]),
            ("  abc漢", 5, vec!["  abc", "漢"]),
        ] {
            let rows = wrap_bounded(text, width);
            assert_eq!(rows, expected);
            assert!(rows.iter().all(|row| {
                !row.is_empty() && UnicodeWidthStr::width(row.as_str()) <= usize::from(width)
            }));
        }
    }

    #[test]
    fn wrapping_hard_breaks_overlong_words() {
        assert_eq!(wrap_bounded("aaaaaa", NARROW), vec!["aaa", "aaa"]);
        assert_eq!(wrap_bounded("aaaa b", NARROW), vec!["aaa", "a b"]);
    }

    #[test]
    fn wrapping_forgets_the_boundary_space_of_a_flushed_leading_run() {
        // The leading blanks leave as their own row, so the space index recorded for them
        // must not be reused to split the next row: it used to drop `b` here...
        assert_eq!(wrap_bounded("  abc", 2), vec!["  ", "ab", "c"]);
        // ...and to slice past the end of the row here.
        assert_eq!(wrap_bounded("  漢x", 2), vec!["  ", "漢", "x"]);
    }

    #[test]
    fn wrapping_keeps_graphemes_whole() {
        let source = format!("{FLAG}{FLAG}");
        assert_eq!(wrap_bounded(&source, NARROW), vec![FLAG, FLAG]);
        let families = format!("{FAMILY}{FAMILY}");
        let rows = wrap_bounded(&families, NARROW);
        for row in &rows {
            for piece in row.graphemes(true) {
                assert!(piece == FAMILY, "row {row:?} split a family");
            }
        }
    }

    #[test]
    fn wrapping_gives_overwide_graphemes_their_own_row() {
        let rows = wrap_bounded("a漢b", 1);
        assert_eq!(rows, vec!["a", "漢", "b"]);
        let modifier_rows = wrap_bounded(SKIN_TONE, 1);
        assert_eq!(modifier_rows.len(), 1);
        assert!(modifier_rows[0].graphemes(true).all(|g| g == SKIN_TONE));
    }

    #[test]
    fn zero_width_returns_one_row_per_explicit_line() {
        assert_eq!(wrap_bounded("abc", 0), vec![""]);
        assert_eq!(wrap_bounded("abc\ndef", 0), vec!["", ""]);
        assert_eq!(wrap_bounded("", 0), vec![""]);
    }

    #[test]
    fn wrapping_combining_marks_and_variation_selectors_stay_attached() {
        let source = format!("{COMBINING}{COMBINING}{COMBINING}");
        assert_eq!(wrap_bounded(&source, NARROW), vec![source.clone()]);
        let hearts = VARIATION_SELECTOR.repeat(3);
        let rows = wrap_bounded(&hearts, NARROW);
        for row in &rows {
            for piece in row.graphemes(true) {
                assert!(
                    piece == VARIATION_SELECTOR,
                    "row {row:?} split a variation-selector pair"
                );
            }
        }
    }

    #[test]
    fn every_row_stays_within_the_requested_width_except_overwide_graphemes() {
        let source = "mixed 漢字 text with 👨‍👩‍👧 families, 🇺🇸 flags, and e\u{0301} marks";
        for width in [1, 2, 3, 7, 40] {
            for row in wrap_bounded(source, width) {
                let overwide_only = row.graphemes(true).count() == 1;
                if !overwide_only {
                    assert!(
                        UnicodeWidthStr::width(row.as_str()) <= usize::from(width),
                        "row {row:?} exceeds width {width}"
                    );
                }
            }
        }
    }
}
