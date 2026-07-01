const ORIGIN: u16 = 0;
const ROW: u16 = 0;
const TITLE_BAR_HEIGHT: u16 = 1;
const NARROW_WIDTH: u16 = 4;
const STANDARD_WIDTH: u16 = 20;
const RENDER_WIDTH: u16 = 12;
const LAST_RENDER_COLUMN: u16 = 11;
const FIRST_INDICATOR: usize = 0;
const SECOND_INDICATOR: usize = 1;
const THIRD_INDICATOR: usize = 2;
const EXPECTED_CENTERED_LABEL_X: u16 = 6;
const EXPECTED_FIRST_INDICATOR_X: u16 = 15;

#[test]
fn focus_movement_clamps_at_indicator_boundaries() {
    let mut model = rat_chrome::TitleBarModel::new("App").with_indicators(["−", "□", "×"]);

    assert_eq!(model.move_right(), Some(FIRST_INDICATOR));
    assert_eq!(model.move_right(), Some(SECOND_INDICATOR));
    assert_eq!(model.move_right(), Some(THIRD_INDICATOR));
    assert_eq!(model.move_right(), Some(THIRD_INDICATOR));
    assert_eq!(model.move_left(), Some(SECOND_INDICATOR));

    model.clear_focus();
    assert_eq!(model.focused_indicator, None);
    assert_eq!(model.move_left(), Some(THIRD_INDICATOR));
}

#[test]
fn focus_on_empty_indicator_list_stays_empty() {
    let mut model = rat_chrome::TitleBarModel::new("App");

    assert_eq!(model.move_right(), None);
    assert_eq!(model.move_left(), None);
    assert_eq!(model.focus_indicator(THIRD_INDICATOR), None);
    assert_eq!(model.focused_indicator, None);
}

#[test]
fn label_truncates_to_available_width() {
    let area = ratatui::layout::Rect::new(ORIGIN, ROW, NARROW_WIDTH, TITLE_BAR_HEIGHT);
    let model = rat_chrome::TitleBarModel::new("abcdef");

    let layout = rat_chrome::compute_title_bar_layout(area, &model);

    assert_eq!(layout.rendered_label, "abc…");
    assert_eq!(
        layout.label,
        ratatui::layout::Rect::new(ORIGIN, ROW, NARROW_WIDTH, TITLE_BAR_HEIGHT)
    );
}

#[test]
fn center_alignment_reserves_right_aligned_indicators() {
    let area = ratatui::layout::Rect::new(ORIGIN, ROW, STANDARD_WIDTH, TITLE_BAR_HEIGHT);
    let model = rat_chrome::TitleBarModel::new("Hi")
        .with_alignment(rat_chrome::TitleAlignment::Center)
        .with_indicators(["−", "□", "×"]);

    let layout = rat_chrome::compute_title_bar_layout(area, &model);

    assert_eq!(layout.rendered_label, "Hi");
    assert_eq!(layout.label.x, EXPECTED_CENTERED_LABEL_X);
    assert_eq!(layout.indicators.len(), 3);
    assert_eq!(
        layout.indicators[FIRST_INDICATOR].rect.x,
        EXPECTED_FIRST_INDICATOR_X
    );
}

#[test]
fn focused_indicator_uses_focused_style_when_rendered() {
    let model = rat_chrome::TitleBarModel::new("App")
        .with_indicators(["×"])
        .with_focused_indicator(FIRST_INDICATOR);
    let style = rat_chrome::TitleBarStyle::default()
        .with_focused_indicator(ratatui::style::Style::new().fg(ratatui::style::Color::Red));

    let buffer = render_to_buffer(RENDER_WIDTH, &model, &style);

    assert_eq!(buffer[(LAST_RENDER_COLUMN, ROW)].symbol(), "×");
    assert_eq!(
        buffer[(LAST_RENDER_COLUMN, ROW)].fg,
        ratatui::style::Color::Red
    );
}

#[test]
fn module_path_renderer_matches_root_renderer() {
    let model = rat_chrome::TitleBarModel::new("App").with_indicators(["×"]);
    let style = rat_chrome::TitleBarStyle::default();

    let layout = render_to_buffer_with_module_path(RENDER_WIDTH, &model, &style);

    assert_eq!(layout.rendered_label, "App");
    assert_eq!(layout.indicators.len(), 1);
}

#[test]
fn zero_sized_area_returns_empty_layout() {
    let area = ratatui::layout::Rect::new(ORIGIN, ROW, ORIGIN, TITLE_BAR_HEIGHT);
    let model = rat_chrome::TitleBarModel::new("App").with_indicators(["×"]);

    let layout = rat_chrome::compute_title_bar_layout(area, &model);

    assert_eq!(layout.rendered_label, "");
    assert_eq!(layout.label.width, 0);
    assert!(layout.indicators.is_empty());
}

fn render_to_buffer(
    width: u16,
    model: &rat_chrome::TitleBarModel,
    style: &rat_chrome::TitleBarStyle,
) -> ratatui::buffer::Buffer {
    let backend = ratatui::backend::TestBackend::new(width, TITLE_BAR_HEIGHT);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            rat_chrome::render_title_bar(frame, area, model, style);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

fn render_to_buffer_with_module_path(
    width: u16,
    model: &rat_chrome::TitleBarModel,
    style: &rat_chrome::TitleBarStyle,
) -> rat_chrome::TitleBarLayout {
    let backend = ratatui::backend::TestBackend::new(width, TITLE_BAR_HEIGHT);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let mut layout = None;
    terminal
        .draw(|frame| {
            let area = frame.area();
            layout = Some(rat_chrome::title_bar::render_title_bar(
                frame, area, model, style,
            ));
        })
        .unwrap();
    layout.unwrap()
}
