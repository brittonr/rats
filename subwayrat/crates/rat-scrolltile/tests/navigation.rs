const VIEWPORT_WIDTH_CELLS: u16 = 80;
const VIEWPORT_HEIGHT_CELLS: u16 = 24;
const ZERO_GAP_CELLS: u16 = 0;
const COLUMN_TWENTY_CELLS: u16 = 20;
const SHORT_WINDOW_HEIGHT_CELLS: u16 = 5;
const FIRST_COLUMN_INDEX: usize = 0;
const SECOND_COLUMN_INDEX: usize = 1;
const THIRD_COLUMN_INDEX: usize = 2;
const FIRST_STACK_INDEX: usize = 0;
const SECOND_STACK_INDEX: usize = 1;
const THIRD_STACK_INDEX: usize = 2;

#[test]
fn focus_left_right() {
    let mut strip = zero_gap_strip();
    let first_id = insert_fixed_column(&mut strip, FIRST_COLUMN_INDEX);
    let second_id = insert_fixed_column(&mut strip, SECOND_COLUMN_INDEX);

    strip.focus_set(first_id);
    rat_scrolltile::nav::focus_right(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    assert_eq!(strip.focused(), Some(second_id));

    rat_scrolltile::nav::focus_left(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    assert_eq!(strip.focused(), Some(first_id));

    rat_scrolltile::nav::focus_left(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    assert_eq!(strip.focused(), Some(first_id));
}

#[test]
fn focus_move_without_focus_picks_the_first_window_even_when_column_zero_is_empty() {
    let mut strip = zero_gap_strip();
    // Inserting past the end leaves column 0 empty.
    let window = insert_default_window(&mut strip, SECOND_COLUMN_INDEX, FIRST_STACK_INDEX);
    assert_eq!(strip.focused(), None, "inserting does not focus");

    rat_scrolltile::nav::focus_right(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);

    assert_eq!(strip.focused(), Some(window));
}

#[test]
fn focus_up_down() {
    let mut strip = zero_gap_strip();
    let first_id = insert_proportional_window(&mut strip, FIRST_STACK_INDEX);
    let second_id = insert_proportional_window(&mut strip, SECOND_STACK_INDEX);
    let third_id = insert_proportional_window(&mut strip, THIRD_STACK_INDEX);

    strip.focus_set(first_id);
    rat_scrolltile::nav::focus_down(&mut strip);
    assert_eq!(strip.focused(), Some(second_id));
    rat_scrolltile::nav::focus_down(&mut strip);
    assert_eq!(strip.focused(), Some(third_id));
    rat_scrolltile::nav::focus_down(&mut strip);
    assert_eq!(strip.focused(), Some(third_id));

    rat_scrolltile::nav::focus_up(&mut strip);
    assert_eq!(strip.focused(), Some(second_id));
}

#[test]
fn focus_first_last() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, FIRST_COLUMN_INDEX, FIRST_STACK_INDEX);
    insert_default_window(&mut strip, SECOND_COLUMN_INDEX, FIRST_STACK_INDEX);
    let last_id = insert_default_window(&mut strip, THIRD_COLUMN_INDEX, FIRST_STACK_INDEX);

    rat_scrolltile::nav::focus_last(&mut strip);
    assert_eq!(strip.focused(), Some(last_id));
    rat_scrolltile::nav::focus_first(&mut strip);
    assert_eq!(strip.focused(), Some(first_id));
}

#[test]
fn focus_first_empty_strip() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    rat_scrolltile::nav::focus_first(&mut strip);

    assert_eq!(strip.focused(), None);
}

#[test]
fn focus_affinity_preserved() {
    let mut strip = zero_gap_strip();
    let first_id = insert_fixed_column(&mut strip, FIRST_COLUMN_INDEX);
    let second_id = strip.insert_window(
        SECOND_COLUMN_INDEX,
        FIRST_STACK_INDEX,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::Fixed(SHORT_WINDOW_HEIGHT_CELLS),
    );
    strip.resize_column(
        SECOND_COLUMN_INDEX,
        rat_scrolltile::SizeConstraint::Fixed(COLUMN_TWENTY_CELLS),
    );
    let _upper_third_id = insert_default_window(&mut strip, THIRD_COLUMN_INDEX, FIRST_STACK_INDEX);
    let lower_third_id = strip.insert_window(
        THIRD_COLUMN_INDEX,
        SECOND_STACK_INDEX,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::Proportion(1.0),
    );
    strip.resize_column(
        THIRD_COLUMN_INDEX,
        rat_scrolltile::SizeConstraint::Fixed(COLUMN_TWENTY_CELLS),
    );

    strip.focus_set(first_id);
    rat_scrolltile::nav::focus_right(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    assert_eq!(strip.focused(), Some(second_id));
    rat_scrolltile::nav::focus_right(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    assert_eq!(strip.focused(), Some(lower_third_id));
}

#[test]
fn focus_affinity_reset_on_vertical_move() {
    let mut strip = zero_gap_strip();
    let upper_first_id = insert_proportional_window(&mut strip, FIRST_STACK_INDEX);
    let lower_first_id = insert_proportional_window(&mut strip, SECOND_STACK_INDEX);
    strip.resize_column(
        FIRST_COLUMN_INDEX,
        rat_scrolltile::SizeConstraint::Fixed(COLUMN_TWENTY_CELLS),
    );

    let upper_second_id = strip.insert_window(
        SECOND_COLUMN_INDEX,
        FIRST_STACK_INDEX,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::Proportion(1.0),
    );
    let lower_second_id = strip.insert_window(
        SECOND_COLUMN_INDEX,
        SECOND_STACK_INDEX,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::Proportion(1.0),
    );
    strip.resize_column(
        SECOND_COLUMN_INDEX,
        rat_scrolltile::SizeConstraint::Fixed(COLUMN_TWENTY_CELLS),
    );

    strip.focus_set(upper_first_id);
    rat_scrolltile::nav::focus_right(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    assert_eq!(strip.focused(), Some(upper_second_id));
    rat_scrolltile::nav::focus_left(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    rat_scrolltile::nav::focus_down(&mut strip);
    assert_eq!(strip.focused(), Some(lower_first_id));
    rat_scrolltile::nav::focus_right(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    assert_eq!(strip.focused(), Some(lower_second_id));
}

#[test]
fn focus_removal_fallback() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, FIRST_COLUMN_INDEX, FIRST_STACK_INDEX);
    let second_id = insert_default_window(&mut strip, FIRST_COLUMN_INDEX, SECOND_STACK_INDEX);

    strip.focus_set(first_id);
    assert!(strip.remove_window(first_id));

    assert_eq!(strip.focused(), Some(second_id));
}

#[test]
fn focus_removal_fallback_adjacent_column() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, FIRST_COLUMN_INDEX, FIRST_STACK_INDEX);
    let second_id = insert_default_window(&mut strip, SECOND_COLUMN_INDEX, FIRST_STACK_INDEX);

    strip.focus_set(first_id);
    assert!(strip.remove_window(first_id));

    assert_eq!(strip.focused(), Some(second_id));
}

#[test]
fn focus_removal_empty_strip() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let window_id = insert_default_window(&mut strip, FIRST_COLUMN_INDEX, FIRST_STACK_INDEX);

    strip.focus_set(window_id);
    assert!(strip.remove_window(window_id));

    assert_eq!(strip.focused(), None);
}

#[test]
fn focus_left_right_skip_an_empty_column() {
    let mut strip = zero_gap_strip();
    let first_id = insert_default_window(&mut strip, FIRST_COLUMN_INDEX, FIRST_STACK_INDEX);
    // Inserting past the end leaves column 1 empty: columns are [[first], [], [third]].
    let third_id = insert_default_window(&mut strip, THIRD_COLUMN_INDEX, FIRST_STACK_INDEX);

    strip.focus_set(first_id);
    rat_scrolltile::nav::focus_right(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    assert_eq!(strip.focused(), Some(third_id));

    rat_scrolltile::nav::focus_left(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);
    assert_eq!(strip.focused(), Some(first_id));
}

#[test]
fn focus_removal_fallback_crosses_an_empty_column() {
    let mut strip = zero_gap_strip();
    let first_id = insert_default_window(&mut strip, FIRST_COLUMN_INDEX, FIRST_STACK_INDEX);
    let third_id = insert_default_window(&mut strip, THIRD_COLUMN_INDEX, FIRST_STACK_INDEX);

    strip.focus_set(first_id);
    assert!(strip.remove_window(first_id));

    assert_eq!(strip.focused(), Some(third_id));
}

#[test]
fn focus_right_measures_windows_whose_cross_extent_exceeds_the_u16_range() {
    const TALL_WINDOW_HEIGHT_CELLS: u16 = 60_000;
    let mut strip = zero_gap_strip();
    let first_id = insert_default_window(&mut strip, FIRST_COLUMN_INDEX, FIRST_STACK_INDEX);
    let mut stacked = Vec::new();
    for stack_index in [FIRST_STACK_INDEX, SECOND_STACK_INDEX] {
        stacked.push(strip.insert_window(
            SECOND_COLUMN_INDEX,
            stack_index,
            rat_scrolltile::SizeConstraint::default(),
            rat_scrolltile::SizeConstraint::Fixed(TALL_WINDOW_HEIGHT_CELLS),
        ));
    }

    strip.focus_set(first_id);
    // The second window starts at row 60_000 and is as tall: its end and centre pass u16::MAX.
    rat_scrolltile::nav::focus_right(&mut strip, VIEWPORT_WIDTH_CELLS, VIEWPORT_HEIGHT_CELLS);

    assert_eq!(strip.focused(), Some(stacked[FIRST_STACK_INDEX]));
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
) -> rat_scrolltile::WindowId {
    let window_id = insert_default_window(strip, column_index, FIRST_STACK_INDEX);
    strip.resize_column(
        column_index,
        rat_scrolltile::SizeConstraint::Fixed(COLUMN_TWENTY_CELLS),
    );
    window_id
}

fn insert_proportional_window(
    strip: &mut rat_scrolltile::Strip,
    stack_index: usize,
) -> rat_scrolltile::WindowId {
    strip.insert_window(
        FIRST_COLUMN_INDEX,
        stack_index,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::Proportion(1.0),
    )
}

fn insert_default_window(
    strip: &mut rat_scrolltile::Strip,
    column_index: usize,
    stack_index: usize,
) -> rat_scrolltile::WindowId {
    strip.insert_window(
        column_index,
        stack_index,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    )
}
