#![cfg(not(feature = "compiler"))]

use ratatui::layout::Size;
use ratatui::widgets::Paragraph;

#[test]
fn export_api_works_without_the_compiler_feature() {
    let document = rat_typst::render_to_typst(Size::new(24, 4), |frame| {
        frame.render_widget(Paragraph::new("feature off export"), frame.area());
    })
    .expect("export remains available with no compiler feature");

    assert!(document.contains("#raw(\"f\")"));
    assert!(!document.is_empty());
}
