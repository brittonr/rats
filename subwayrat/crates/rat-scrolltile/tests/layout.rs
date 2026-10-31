const VIEWPORT_WIDTH_CELLS: u16 = 80;
const VIEWPORT_HEIGHT_CELLS: u16 = 24;
const TALL_VIEWPORT_HEIGHT_CELLS: u16 = 50;
const STACK_VIEWPORT_HEIGHT_CELLS: u16 = 20;
const NARROW_VIEWPORT_WIDTH_CELLS: u16 = 40;
const ZERO_GAP_CELLS: u16 = 0;
const ONE_GAP_CELLS: u16 = 1;
const COLUMN_TEN_CELLS: u16 = 10;
const COLUMN_FIFTEEN_CELLS: u16 = 15;
const COLUMN_TWENTY_CELLS: u16 = 20;
const COLUMN_THIRTY_CELLS: u16 = 30;
const FIRST_COLUMN_X_CELLS: u16 = 0;
const SECOND_FIXED_COLUMN_X_CELLS: u16 = 21;
const SECOND_VERTICAL_COLUMN_Y_CELLS: u16 = 11;
const FIRST_STACK_Y_CELLS: u16 = 0;
const SECOND_STACK_Y_CELLS: u16 = 10;
const STACK_WINDOW_HEIGHT_CELLS: u16 = 10;
const MANUAL_SCROLL_CELLS: u16 = 50;
const MANUAL_COLUMN_COUNT: usize = 5;
const COLUMN_COUNT_FOR_FOCUS: usize = 10;
const FOCUS_COLUMN_INDEX: usize = 5;
const RECT_COLUMN_COUNT: usize = 4;
const RECT_STACK_COUNT: usize = 3;
const LAYOUT_REPEAT_COUNT: usize = 32;

#[test]
fn layout_empty_strip() {
    let strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let result =
        rat_scrolltile::compute_layout(&strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);

    assert_eq!(result.strip_extent, 0);
    assert!(result.window_rects.is_empty());
    assert!(result.visible.is_empty());
}

#[test]
fn layout_single_column_single_window() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig {
        column_gap: ZERO_GAP_CELLS,
        window_gap: ZERO_GAP_CELLS,
        ..Default::default()
    });
    let window_id = strip.insert_window(
        0,
        0,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    );
    strip.focus_set(window_id);

    let result =
        rat_scrolltile::compute_layout(&strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    let rect = result.window_rects[&window_id];

    assert_eq!(rect.x, 0);
    assert_eq!(rect.y, 0);
    assert_eq!(rect.width, VIEWPORT_WIDTH_CELLS);
    assert_eq!(rect.height, VIEWPORT_HEIGHT_CELLS);
}

#[test]
fn layout_two_fixed_columns() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig {
        column_gap: ONE_GAP_CELLS,
        window_gap: ZERO_GAP_CELLS,
        ..Default::default()
    });
    let first_id = strip.insert_window(
        0,
        0,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    );
    strip.resize_column(
        0,
        rat_scrolltile::SizeConstraint::Fixed(COLUMN_TWENTY_CELLS),
    );
    let second_id = strip.insert_window(
        1,
        0,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    );
    strip.resize_column(
        1,
        rat_scrolltile::SizeConstraint::Fixed(COLUMN_THIRTY_CELLS),
    );

    let result =
        rat_scrolltile::compute_layout(&strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    let first_rect = result.window_rects[&first_id];
    let second_rect = result.window_rects[&second_id];

    assert_eq!(first_rect.x, FIRST_COLUMN_X_CELLS);
    assert_eq!(first_rect.width, COLUMN_TWENTY_CELLS);
    assert_eq!(second_rect.x, SECOND_FIXED_COLUMN_X_CELLS);
    assert_eq!(second_rect.width, COLUMN_THIRTY_CELLS);
}

#[test]
fn layout_stacked_windows_in_column() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig {
        column_gap: ZERO_GAP_CELLS,
        window_gap: ZERO_GAP_CELLS,
        ..Default::default()
    });
    let first_id = strip.insert_window(
        0,
        0,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::Proportion(1.0),
    );
    let second_id = strip.insert_window(
        0,
        1,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::Proportion(1.0),
    );

    let result =
        rat_scrolltile::compute_layout(&strip, VIEWPORT_WIDTH_CELLS, STACK_VIEWPORT_HEIGHT_CELLS);
    let first_rect = result.window_rects[&first_id];
    let second_rect = result.window_rects[&second_id];

    assert_eq!(first_rect.y, FIRST_STACK_Y_CELLS);
    assert_eq!(first_rect.height, STACK_WINDOW_HEIGHT_CELLS);
    assert_eq!(second_rect.y, SECOND_STACK_Y_CELLS);
    assert_eq!(second_rect.height, STACK_WINDOW_HEIGHT_CELLS);
    assert_eq!(first_rect.width, second_rect.width);
}

#[test]
fn layout_vertical_strip() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig {
        axis: rat_scrolltile::Axis::Vertical,
        column_gap: ONE_GAP_CELLS,
        window_gap: ZERO_GAP_CELLS,
    });
    let first_id = strip.insert_window(
        0,
        0,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    );
    strip.resize_column(0, rat_scrolltile::SizeConstraint::Fixed(COLUMN_TEN_CELLS));
    let second_id = strip.insert_window(
        1,
        0,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    );
    strip.resize_column(
        1,
        rat_scrolltile::SizeConstraint::Fixed(COLUMN_FIFTEEN_CELLS),
    );

    let result =
        rat_scrolltile::compute_layout(&strip, VIEWPORT_WIDTH_CELLS, TALL_VIEWPORT_HEIGHT_CELLS);
    let first_rect = result.window_rects[&first_id];
    let second_rect = result.window_rects[&second_id];

    assert_eq!(first_rect.y, 0);
    assert_eq!(first_rect.height, COLUMN_TEN_CELLS);
    assert_eq!(second_rect.y, SECOND_VERTICAL_COLUMN_Y_CELLS);
    assert_eq!(second_rect.height, COLUMN_FIFTEEN_CELLS);
    assert_eq!(first_rect.x, 0);
    assert_eq!(first_rect.width, VIEWPORT_WIDTH_CELLS);
}

#[test]
fn viewport_all_visible() {
    let mut strip = zero_gap_strip();
    let window_id = strip.insert_window(
        0,
        0,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    );
    strip.resize_column(
        0,
        rat_scrolltile::SizeConstraint::Fixed(COLUMN_THIRTY_CELLS),
    );
    strip.focus_set(window_id);

    let result =
        rat_scrolltile::compute_layout(&strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);

    assert_eq!(result.visible.len(), 1);
    assert!(result.visible[0].fully_visible);
}

#[test]
fn viewport_offscreen_window() {
    let mut strip = zero_gap_strip();
    let first_id = insert_fixed_column(&mut strip, 0, COLUMN_THIRTY_CELLS);
    insert_fixed_column(&mut strip, 1, COLUMN_THIRTY_CELLS);
    let third_id = insert_fixed_column(&mut strip, 2, COLUMN_THIRTY_CELLS);

    strip.focus_set(first_id);
    let result =
        rat_scrolltile::compute_layout(&strip, NARROW_VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    let third_visible = result.visible.iter().find(|visible| visible.id == third_id);

    assert!(third_visible.is_none());
}

#[test]
fn viewport_focus_centers_window() {
    let mut strip = zero_gap_strip();
    let mut focused_id = None;
    for column_index in 0..COLUMN_COUNT_FOR_FOCUS {
        let window_id = insert_fixed_column(&mut strip, column_index, COLUMN_TWENTY_CELLS);
        if column_index == FOCUS_COLUMN_INDEX {
            focused_id = Some(window_id);
        }
    }
    let focused_id = focused_id.expect("fixture should create focused column");
    strip.focus_set(focused_id);

    let result =
        rat_scrolltile::compute_layout(&strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);

    assert!(result.scroll_offset > 0);
    assert!(
        result
            .visible
            .iter()
            .any(|visible| visible.id == focused_id)
    );
}

#[test]
fn viewport_manual_override() {
    let mut strip = zero_gap_strip();
    let first_id = insert_fixed_column(&mut strip, 0, COLUMN_TWENTY_CELLS);
    for column_index in 1..MANUAL_COLUMN_COUNT {
        insert_fixed_column(&mut strip, column_index, COLUMN_TWENTY_CELLS);
    }
    strip.focus_set(first_id);
    strip.set_scroll_offset(MANUAL_SCROLL_CELLS);

    let manual_result =
        rat_scrolltile::compute_layout(&strip, NARROW_VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    strip.enable_focus_tracking();
    let tracked_result =
        rat_scrolltile::compute_layout(&strip, NARROW_VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);

    assert_eq!(manual_result.scroll_offset, MANUAL_SCROLL_CELLS);
    assert!(tracked_result.scroll_offset < MANUAL_SCROLL_CELLS);
}

#[test]
fn rects_never_overlap() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig {
        column_gap: ONE_GAP_CELLS,
        window_gap: ONE_GAP_CELLS,
        ..Default::default()
    });
    for column_index in 0..RECT_COLUMN_COUNT {
        for window_index in 0..RECT_STACK_COUNT {
            strip.insert_window(
                column_index,
                window_index,
                rat_scrolltile::SizeConstraint::default(),
                rat_scrolltile::SizeConstraint::Proportion(1.0),
            );
        }
        strip.resize_column(
            column_index,
            rat_scrolltile::SizeConstraint::Proportion(1.0),
        );
    }

    let result =
        rat_scrolltile::compute_layout(&strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    let rects: Vec<_> = result.window_rects.values().collect();

    assert!(!rects.is_empty());
    for (rect_index, left_rect) in rects.iter().enumerate() {
        for right_rect in rects.iter().skip(rect_index.saturating_add(1)) {
            let is_x_overlapping = left_rect.x < right_rect.x.saturating_add(right_rect.width)
                && right_rect.x < left_rect.x.saturating_add(left_rect.width);
            let is_y_overlapping = left_rect.y < right_rect.y.saturating_add(right_rect.height)
                && right_rect.y < left_rect.y.saturating_add(left_rect.height);
            assert!(
                !(is_x_overlapping && is_y_overlapping),
                "Rects overlap: {:?} and {:?}",
                left_rect,
                right_rect
            );
        }
    }
}

#[test]
fn visible_windows_in_one_column_are_ordered_top_to_bottom() {
    let mut strip = zero_gap_strip();
    let stacked_ids: Vec<_> = (0..RECT_STACK_COUNT)
        .map(|stack_position| {
            strip.insert_window(
                0,
                stack_position,
                rat_scrolltile::SizeConstraint::default(),
                rat_scrolltile::SizeConstraint::Proportion(1.0),
            )
        })
        .collect();

    // Every layout pass builds its own hash map, so an unordered tie shows up
    // as a different order on some pass.
    for _pass in 0..LAYOUT_REPEAT_COUNT {
        let result =
            rat_scrolltile::compute_layout(&strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
        let visible_ids: Vec<_> = result.visible.iter().map(|window| window.id).collect();
        assert_eq!(visible_ids, stacked_ids);
    }
}

fn zero_gap_strip() -> rat_scrolltile::Strip {
    rat_scrolltile::Strip::new(rat_scrolltile::StripConfig {
        column_gap: ZERO_GAP_CELLS,
        window_gap: ZERO_GAP_CELLS,
        ..Default::default()
    })
}

fn insert_fixed_column(
    strip: &mut rat_scrolltile::Strip,
    column_index: usize,
    width_cells: u16,
) -> rat_scrolltile::WindowId {
    let window_id = strip.insert_window(
        column_index,
        0,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    );
    strip.resize_column(
        column_index,
        rat_scrolltile::SizeConstraint::Fixed(width_cells),
    );
    window_id
}

#[test]
fn focus_on_an_already_visible_window_keeps_the_offset() {
    // viewport-scroll: "focus is on a window at x=20 with width 30, viewport at offset 10 with
    // width 80 -> the offset remains 10".
    let mut strip = zero_gap_strip();
    insert_fixed_column(&mut strip, 0, COLUMN_TWENTY_CELLS);
    let second = insert_fixed_column(&mut strip, 1, COLUMN_TWENTY_CELLS);
    strip.set_scroll_offset(10);
    strip.focus_set(second);

    // Laid out twice: the offset the first layout applies is the one the second keeps.
    let first = strip.layout(VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    let second_layout = strip.layout(VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);

    assert_eq!(first.scroll_offset, 10);
    assert_eq!(second_layout.scroll_offset, 10);
}

#[test]
fn focus_on_an_invisible_window_still_centers_it() {
    let mut strip = zero_gap_strip();
    for column_index in 0..COLUMN_COUNT_FOR_FOCUS {
        insert_fixed_column(&mut strip, column_index, COLUMN_TWENTY_CELLS);
    }
    let far = insert_fixed_column(&mut strip, COLUMN_COUNT_FOR_FOCUS, COLUMN_TWENTY_CELLS);
    strip.focus_set(far);

    let result = strip.layout(VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);

    // Column 10 spans x=200..220; centring in an 80-wide viewport gives 210 - 40 = 170, clamped
    // by the 220-wide strip to 140.
    assert_eq!(result.scroll_offset, 140);
}
