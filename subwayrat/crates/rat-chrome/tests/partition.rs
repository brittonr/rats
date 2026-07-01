const AREA_X: u16 = 0;
const AREA_Y: u16 = 0;
const HORIZONTAL_WIDTH: u16 = 101;
const HORIZONTAL_HEIGHT: u16 = 10;
const VERTICAL_WIDTH: u16 = 10;
const VERTICAL_HEIGHT: u16 = 101;
const HALF_REGION_SIZE: u16 = 50;
const FROM_START_SIZE: u16 = 30;
const FROM_END_SIZE: u16 = 20;
const FROM_END_FIRST_SIZE: u16 = 80;
const MIN_FIRST: u16 = 10;
const MIN_SECOND: u16 = 10;
const TOO_SMALL_FIRST: u16 = 1;
const TOO_LARGE_FIRST: u16 = 95;
const CONFLICT_WIDTH: u16 = 11;
const CONFLICT_MIN: u16 = 8;
const CONFLICT_SECOND_SIZE: u16 = 2;
const MOVE_TOTAL_LEN: u16 = 11;
const MOVE_START: u16 = 5;
const MOVE_DELTA_LARGE: i16 = 99;
const MOVE_DELTA_NEGATIVE_LARGE: i16 = -99;
const MOVE_MIN: u16 = 2;
const MOVE_MAX: u16 = 8;
const DIVIDER_X: u16 = HALF_REGION_SIZE;
const DIVIDER_Y: u16 = HALF_REGION_SIZE;
const CLAMPED_LARGE_FIRST_SIZE: u16 = 90;
const EVEN_RATIO: f64 = 0.5;
const HORIZONTAL_DIVIDER: &str = "│";

#[test]
fn ratio_computation_allocates_available_space() {
    let model = rat_chrome::SplitPaneModel::new(rat_chrome::DividerPos::Ratio(EVEN_RATIO));
    let regions = rat_chrome::compute_split_regions(horizontal_area(), &model);

    assert_eq!(regions.first.width, HALF_REGION_SIZE);
    assert_eq!(regions.divider.x, DIVIDER_X);
    assert_eq!(regions.second.width, HALF_REGION_SIZE);
}

#[test]
fn fixed_from_start_and_from_end_positions_are_supported() {
    let from_start =
        rat_chrome::SplitPaneModel::new(rat_chrome::DividerPos::FromStart(FROM_START_SIZE));
    let from_end = rat_chrome::SplitPaneModel::new(rat_chrome::DividerPos::FromEnd(FROM_END_SIZE));

    assert_eq!(
        rat_chrome::compute_split_regions(horizontal_area(), &from_start)
            .first
            .width,
        FROM_START_SIZE
    );
    assert_eq!(
        rat_chrome::compute_split_regions(horizontal_area(), &from_end)
            .first
            .width,
        FROM_END_FIRST_SIZE
    );
}

#[test]
fn min_sizes_clamp_divider_position() {
    let too_small =
        rat_chrome::SplitPaneModel::new(rat_chrome::DividerPos::FromStart(TOO_SMALL_FIRST))
            .with_min_sizes(MIN_FIRST, MIN_SECOND);
    let too_large =
        rat_chrome::SplitPaneModel::new(rat_chrome::DividerPos::FromStart(TOO_LARGE_FIRST))
            .with_min_sizes(MIN_FIRST, MIN_SECOND);

    assert_eq!(
        rat_chrome::compute_split_regions(horizontal_area(), &too_small)
            .first
            .width,
        MIN_FIRST
    );
    assert_eq!(
        rat_chrome::compute_split_regions(horizontal_area(), &too_large)
            .first
            .width,
        CLAMPED_LARGE_FIRST_SIZE
    );
}

#[test]
fn conflicting_minimums_prioritize_first_minimum_when_possible() {
    let area = ratatui::layout::Rect::new(AREA_X, AREA_Y, CONFLICT_WIDTH, HORIZONTAL_HEIGHT);
    let model = rat_chrome::SplitPaneModel::new(rat_chrome::DividerPos::FromStart(TOO_SMALL_FIRST))
        .with_min_sizes(CONFLICT_MIN, CONFLICT_MIN);

    let regions = rat_chrome::compute_split_regions(area, &model);

    assert_eq!(regions.first.width, CONFLICT_MIN);
    assert_eq!(regions.second.width, CONFLICT_SECOND_SIZE);
}

#[test]
fn move_divider_clamps_to_min_sizes() {
    let mut model = rat_chrome::SplitPaneModel::new(rat_chrome::DividerPos::FromStart(MOVE_START))
        .with_min_sizes(MOVE_MIN, MOVE_MIN);

    assert_eq!(
        model.move_divider(MOVE_DELTA_LARGE, MOVE_TOTAL_LEN),
        MOVE_MAX
    );
    assert_eq!(
        model.move_divider(MOVE_DELTA_NEGATIVE_LARGE, MOVE_TOTAL_LEN),
        MOVE_MIN
    );
}

#[test]
fn vertical_orientation_computes_top_and_bottom_regions() {
    let model = rat_chrome::SplitPaneModel::new(rat_chrome::DividerPos::Ratio(EVEN_RATIO))
        .with_orientation(rat_chrome::SplitOrientation::Vertical);

    let regions = rat_chrome::compute_split_regions(vertical_area(), &model);

    assert_eq!(regions.first.height, HALF_REGION_SIZE);
    assert_eq!(regions.divider.y, DIVIDER_Y);
    assert_eq!(regions.second.height, HALF_REGION_SIZE);
}

#[test]
fn render_draws_divider_character() {
    let model = rat_chrome::SplitPaneModel::new(rat_chrome::DividerPos::Ratio(EVEN_RATIO));
    let style = rat_chrome::SplitPaneStyle::default_for_orientation(
        rat_chrome::SplitOrientation::Horizontal,
    );

    let buffer = render_to_buffer(horizontal_area(), &model, &style);

    assert_eq!(buffer[(DIVIDER_X, AREA_Y)].symbol(), HORIZONTAL_DIVIDER);
}

#[test]
fn zero_sized_area_returns_empty_regions() {
    let area = ratatui::layout::Rect::new(AREA_X, AREA_Y, 0, HORIZONTAL_HEIGHT);
    let model = rat_chrome::SplitPaneModel::default();

    assert_eq!(
        rat_chrome::compute_split_regions(area, &model),
        rat_chrome::SplitRegions::default()
    );
}

fn horizontal_area() -> ratatui::layout::Rect {
    ratatui::layout::Rect::new(AREA_X, AREA_Y, HORIZONTAL_WIDTH, HORIZONTAL_HEIGHT)
}

fn vertical_area() -> ratatui::layout::Rect {
    ratatui::layout::Rect::new(AREA_X, AREA_Y, VERTICAL_WIDTH, VERTICAL_HEIGHT)
}

fn render_to_buffer(
    area: ratatui::layout::Rect,
    model: &rat_chrome::SplitPaneModel,
    style: &rat_chrome::SplitPaneStyle,
) -> ratatui::buffer::Buffer {
    let backend = ratatui::backend::TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            rat_chrome::render_split_pane(frame, area, model, style);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}
