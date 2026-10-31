//! Integration tests for rat-inline.

use rat_inline::{InlineMarkdown, InlineRenderer, InlineText, InlineView, NodeKey};
use std::sync::{Arc, Mutex};

/// Test: render two identical frames, second produces empty diff.
#[test]
fn identical_frames_produce_empty_diff() {
    let mut renderer = InlineRenderer::new(40);

    let view1 = InlineView::new().text("Hello, world!").text("Second line.");
    renderer.rebuild(view1);
    let output1 = renderer.render();
    assert!(!output1.is_empty(), "first render should produce output");

    // Rebuild with identical content.
    let view2 = InlineView::new().text("Hello, world!").text("Second line.");
    renderer.rebuild(view2);
    let output2 = renderer.render();
    assert!(
        output2.is_empty(),
        "identical frame should produce no diff output"
    );
}

/// Test: markdown + text in a view tree, render produces output.
#[test]
fn markdown_and_text_render() {
    let mut renderer = InlineRenderer::new(60);

    let view = InlineView::new()
        .push(InlineMarkdown::new("# Title\n\nSome **bold** text."))
        .text("Plain footer.");
    renderer.rebuild(view);
    let output = renderer.render();
    assert!(!output.is_empty());

    // Verify DEC sync wrapping.
    assert!(
        output.starts_with(b"\n"),
        "should start with newlines for growth"
    );
    let output_str = String::from_utf8_lossy(&output);
    assert!(
        output_str.contains("\x1b[?2026h"),
        "should contain DEC sync start"
    );
    assert!(
        output_str.contains("\x1b[?2026l"),
        "should contain DEC sync end"
    );
}

/// Test: keyed nodes preserve identity across rebuilds.
#[test]
fn keyed_nodes_reconcile_across_rebuilds() {
    let mut renderer = InlineRenderer::new(40);

    // Frame 1: two keyed messages.
    let view1 = InlineView::new()
        .keyed("msg-a", InlineText::new("Message A"))
        .keyed("msg-b", InlineText::new("Message B"));
    renderer.rebuild(view1);
    let _output1 = renderer.render();
    assert_eq!(renderer.node_count(), 2);

    // Frame 2: reversed order, same keys.
    let view2 = InlineView::new()
        .keyed("msg-b", InlineText::new("Message B"))
        .keyed("msg-a", InlineText::new("Message A"));
    renderer.rebuild(view2);
    let _output2 = renderer.render();
    assert_eq!(renderer.node_count(), 2);
}

/// Test: commit callback fires when content exceeds viewport.
#[test]
fn commit_callback_fires_on_overflow() {
    let mut renderer = InlineRenderer::new(40);

    let committed_keys: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let keys_clone = committed_keys.clone();
    renderer.on_commit(move |key: &NodeKey| {
        keys_clone.lock().unwrap().push(key.0.clone());
    });

    // Build a view with many keyed nodes (each 1 line).
    let view = InlineView::new().each(0..20, |v, i| {
        v.keyed(format!("line-{i}"), InlineText::new(format!("Line {i}")))
    });
    renderer.rebuild(view);
    let _output = renderer.render();

    // Simulate a small viewport — process commits as if terminal is 5 rows.
    renderer.process_commits(5);

    let keys = committed_keys.lock().unwrap();
    // With 20 lines and viewport 5, the first 15 should be committed.
    assert!(!keys.is_empty(), "should have committed some nodes");
    // First committed key should be "line-0".
    assert_eq!(keys[0], "line-0");
}

#[test]
fn scrolled_off_unkeyed_nodes_are_released_without_a_callback() {
    let mut renderer = InlineRenderer::new(40);
    let view = InlineView::new().each(0..20, |view, index| view.text(format!("Line {index}")));
    renderer.rebuild(view);
    renderer.render();

    renderer.process_commits(5);
    assert_eq!(renderer.node_count(), 5);
    renderer.process_commits(5);
    assert_eq!(renderer.node_count(), 5);
}

/// Test: changing content produces minimal diff (only changed cells).
#[test]
fn changed_content_produces_partial_diff() {
    let mut renderer = InlineRenderer::new(40);

    let view1 = InlineView::new().text("AAAA");
    renderer.rebuild(view1);
    let output1 = renderer.render();

    let view2 = InlineView::new().text("AABA");
    renderer.rebuild(view2);
    let output2 = renderer.render();

    // Second output should be smaller than first (only the changed cell).
    assert!(
        output2.len() < output1.len(),
        "diff output ({}) should be smaller than full render ({})",
        output2.len(),
        output1.len()
    );
}

/// Test: every text modifier ratatui can paint reaches the terminal as its SGR code.
#[test]
fn every_text_modifier_is_written_as_its_sgr_code() {
    use ratatui::style::{Modifier, Style};

    for (modifier, code) in [
        (Modifier::BOLD, "\x1b[1m"),
        (Modifier::DIM, "\x1b[2m"),
        (Modifier::ITALIC, "\x1b[3m"),
        (Modifier::UNDERLINED, "\x1b[4m"),
        (Modifier::SLOW_BLINK, "\x1b[5m"),
        (Modifier::RAPID_BLINK, "\x1b[6m"),
        (Modifier::REVERSED, "\x1b[7m"),
        (Modifier::HIDDEN, "\x1b[8m"),
        (Modifier::CROSSED_OUT, "\x1b[9m"),
    ] {
        let mut renderer = InlineRenderer::new(10);
        renderer.rebuild(
            InlineView::new().push(InlineText::new("x").style(Style::new().add_modifier(modifier))),
        );
        let output = String::from_utf8(renderer.render()).expect("renderer output is UTF-8");

        assert!(
            output.contains(&format!("{code}x")),
            "{modifier:?} was not written before its cell: {output:?}"
        );
    }
}

/// A widget of a fixed height that paints one marker cell at its top.
struct Tall(u16);

impl rat_inline::InlineWidget for Tall {
    fn height(&self, _width: u16) -> u16 {
        self.0
    }

    fn render(&self, area: ratatui::layout::Rect, buf: &mut ratatui::buffer::Buffer) {
        buf[(area.x, area.y)].set_symbol("#");
    }
}

/// Test: content past the `u16` row limit saturates instead of overflowing the row arithmetic.
#[test]
fn content_taller_than_the_u16_row_limit_saturates_instead_of_panicking() {
    let mut renderer = InlineRenderer::new(1);
    renderer.rebuild(InlineView::new().push(Tall(40_000)).push(Tall(40_000)));

    let output = renderer.render();

    assert!(!output.is_empty());
}
