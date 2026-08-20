//! Grapheme-safety regression tests for `rat-chrome` terminal text handling.
//!
//! Every assertion checks that public chrome layout output keeps whole
//! extended grapheme clusters from the source text. The failing baseline for
//! these tests was recorded before the shared terminal-text module existed.

use unicode_segmentation::UnicodeSegmentation as _;

const ORIGIN: u16 = 0;
const SINGLE_ROW_HEIGHT: u16 = 1;
const NARROW_LABEL_WIDTH: u16 = 3;
const NARROW_TOOLTIP_WIDTH: u16 = 3;
const VIEWPORT_WIDTH: u16 = 20;
const VIEWPORT_HEIGHT: u16 = 6;

/// Two ZWJ emoji families. Each family is one extended grapheme cluster.
const ZWJ_FAMILIES: &str = "👨‍👩‍👧👨‍👩‍👧";

/// Two regional-indicator flags. Each flag is one extended grapheme cluster.
const FLAGS: &str = "🇺🇸🇯🇵";

/// Base letter plus combining acute accents and one flag sequence.
const COMBINING_AND_FLAG: &str = "e\u{0301}x🇺🇸";

/// Fisted hand plus skin-tone modifier, repeated. Each pair is one cluster.
const SKIN_TONE_PAIRS: &str = "👍🏽👍🏽";

/// Heart plus variation selector 16, repeated. Each pair is one cluster.
const VARIATION_SELECTOR_PAIRS: &str = "❤️❤️❤️";

/// True when every grapheme of `rendered` is a complete grapheme of `source`
/// (or the chrome ellipsis).
fn keeps_source_graphemes(source: &str, rendered: &str) -> bool {
    rendered
        .graphemes(true)
        .all(|grapheme| grapheme == "…" || source.graphemes(true).any(|s| s == grapheme))
}

#[test]
fn title_bar_truncation_keeps_zwj_families_whole() {
    let model = rat_chrome::TitleBarModel::new(ZWJ_FAMILIES);
    let area = ratatui::layout::Rect::new(ORIGIN, ORIGIN, NARROW_LABEL_WIDTH, SINGLE_ROW_HEIGHT);

    let layout = rat_chrome::compute_title_bar_layout(area, &model);

    assert!(
        keeps_source_graphemes(ZWJ_FAMILIES, &layout.rendered_label),
        "rendered label {:?} splits a source grapheme",
        layout.rendered_label
    );
    assert!(
        unicode_width::UnicodeWidthStr::width(layout.rendered_label.as_str())
            <= usize::from(NARROW_LABEL_WIDTH),
        "rendered label {:?} exceeds the requested cell width",
        layout.rendered_label
    );
}

#[test]
fn title_bar_truncation_keeps_skin_tone_and_variation_selectors_whole() {
    for source in [SKIN_TONE_PAIRS, VARIATION_SELECTOR_PAIRS] {
        let model = rat_chrome::TitleBarModel::new(source);
        let area =
            ratatui::layout::Rect::new(ORIGIN, ORIGIN, NARROW_LABEL_WIDTH, SINGLE_ROW_HEIGHT);

        let layout = rat_chrome::compute_title_bar_layout(area, &model);

        assert!(
            keeps_source_graphemes(source, &layout.rendered_label),
            "rendered label {:?} splits a source grapheme of {:?}",
            layout.rendered_label,
            source
        );
        assert!(
            unicode_width::UnicodeWidthStr::width(layout.rendered_label.as_str())
                <= usize::from(NARROW_LABEL_WIDTH),
            "rendered label {:?} exceeds the requested cell width",
            layout.rendered_label
        );
    }
}

#[test]
fn tooltip_wrapping_keeps_flags_and_combining_marks_whole() {
    let tooltip = rat_chrome::Tooltip::new(FLAGS)
        .with_max_width(NARROW_TOOLTIP_WIDTH)
        .with_border(rat_chrome::TooltipBorder::None);
    let viewport = ratatui::layout::Rect::new(ORIGIN, ORIGIN, VIEWPORT_WIDTH, VIEWPORT_HEIGHT);

    let layout = rat_chrome::compute_tooltip_layout(viewport, &tooltip);

    for line in &layout.lines {
        assert!(
            keeps_source_graphemes(FLAGS, line),
            "wrapped line {:?} splits a source grapheme",
            line
        );
        assert!(
            unicode_width::UnicodeWidthStr::width(line.as_str())
                <= usize::from(NARROW_TOOLTIP_WIDTH),
            "wrapped line {:?} exceeds the requested cell width",
            line
        );
    }
    // A flag never merges with the next flag on one row.
    assert!(layout.lines.windows(2).all(|pair| pair[0] != pair[1]));
}

#[test]
fn tooltip_wrapping_keeps_skin_tone_pairs_whole() {
    let tooltip = rat_chrome::Tooltip::new(SKIN_TONE_PAIRS)
        .with_max_width(NARROW_TOOLTIP_WIDTH)
        .with_border(rat_chrome::TooltipBorder::None);
    let viewport = ratatui::layout::Rect::new(ORIGIN, ORIGIN, VIEWPORT_WIDTH, VIEWPORT_HEIGHT);

    let layout = rat_chrome::compute_tooltip_layout(viewport, &tooltip);

    for line in &layout.lines {
        assert!(
            keeps_source_graphemes(SKIN_TONE_PAIRS, line),
            "wrapped line {:?} splits a source grapheme",
            line
        );
    }
}

#[test]
fn tooltip_wrapping_prefix_of_combining_and_flag_text_stays_whole() {
    let wide_source = format!("{COMBINING_AND_FLAG} {COMBINING_AND_FLAG}");
    let tooltip = rat_chrome::Tooltip::new(wide_source.as_str())
        .with_max_width(NARROW_TOOLTIP_WIDTH)
        .with_border(rat_chrome::TooltipBorder::None);
    let viewport = ratatui::layout::Rect::new(ORIGIN, ORIGIN, VIEWPORT_WIDTH, VIEWPORT_HEIGHT);

    let layout = rat_chrome::compute_tooltip_layout(viewport, &tooltip);

    for line in &layout.lines {
        assert!(
            keeps_source_graphemes(&wide_source, line.trim()),
            "wrapped line {:?} splits a source grapheme",
            line
        );
    }
}
