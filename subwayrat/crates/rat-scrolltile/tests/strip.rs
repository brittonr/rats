const TARGET_COLUMN_INDEX: usize = 1;
const FAR_COLUMN_INDEX: usize = 3;
const FAR_STACK_POSITION: usize = 100;
const FIXED_WIDTH_CELLS: u16 = 10;
const FIXED_HEIGHT_CELLS: u16 = 5;
const EXPECTED_SINGLE_COLUMN_COUNT: u64 = 1;
const EXPECTED_TWO_COLUMN_COUNT: u64 = 2;
const EXPECTED_THREE_COLUMN_COUNT: u64 = 3;
const EXPECTED_FOUR_COLUMN_COUNT: u64 = 4;
const EMPTY_WINDOW_COUNT: u64 = 0;

#[test]
fn insert_creates_intervening_columns() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    strip.insert_window(
        FAR_COLUMN_INDEX,
        0,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    );

    assert_eq!(
        strip.column_count(),
        usize_from_count(EXPECTED_FOUR_COLUMN_COUNT)
    );
    assert_eq!(
        strip.columns()[0].window_count(),
        usize_from_count(EMPTY_WINDOW_COUNT)
    );
    assert_eq!(
        strip.columns()[FAR_COLUMN_INDEX].window_count(),
        usize_from_count(EXPECTED_SINGLE_COLUMN_COUNT)
    );
}

#[test]
fn insert_at_stack_position() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, 0, 0);
    let second_id = insert_default_window(&mut strip, 0, FAR_STACK_POSITION);
    let inserted_id = insert_default_window(&mut strip, 0, TARGET_COLUMN_INDEX);

    assert_eq!(strip.find_window(first_id), Some((0, 0)));
    assert_eq!(
        strip.find_window(inserted_id),
        Some((0, TARGET_COLUMN_INDEX))
    );
    assert_eq!(
        strip.find_window(second_id),
        Some((0, usize_from_count(EXPECTED_TWO_COLUMN_COUNT)))
    );
}

#[test]
fn remove_cleans_up_empty_column() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, 0, 0);
    insert_default_window(&mut strip, TARGET_COLUMN_INDEX, 0);

    assert_eq!(
        strip.column_count(),
        usize_from_count(EXPECTED_TWO_COLUMN_COUNT)
    );
    assert!(strip.remove_window(first_id));
    assert_eq!(
        strip.column_count(),
        usize_from_count(EXPECTED_SINGLE_COLUMN_COUNT)
    );
}

#[test]
fn move_window_across_columns() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, 0, 0);
    insert_default_window(&mut strip, TARGET_COLUMN_INDEX, 0);

    assert!(strip.move_window(first_id, TARGET_COLUMN_INDEX, 0));
    assert_eq!(
        strip.column_count(),
        usize_from_count(EXPECTED_SINGLE_COLUMN_COUNT)
    );
    assert_eq!(strip.find_window(first_id), Some((0, 0)));
}

#[test]
fn move_window_within_column() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, 0, 0);
    let second_id = insert_default_window(&mut strip, 0, TARGET_COLUMN_INDEX);
    let third_id =
        insert_default_window(&mut strip, 0, usize_from_count(EXPECTED_TWO_COLUMN_COUNT));

    assert!(strip.move_window(second_id, 0, 0));

    assert_eq!(strip.find_window(second_id), Some((0, 0)));
    assert_eq!(strip.find_window(first_id), Some((0, TARGET_COLUMN_INDEX)));
    assert_eq!(
        strip.find_window(third_id),
        Some((0, usize_from_count(EXPECTED_TWO_COLUMN_COUNT)))
    );
}

#[test]
fn move_sole_window_to_its_own_column_changes_nothing() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, 0, 0);
    let second_id = insert_default_window(&mut strip, TARGET_COLUMN_INDEX, 0);

    assert!(strip.move_window(first_id, 0, 0));

    assert_eq!(
        strip.column_count(),
        usize_from_count(EXPECTED_TWO_COLUMN_COUNT)
    );
    assert_eq!(strip.find_window(first_id), Some((0, 0)));
    assert_eq!(strip.find_window(second_id), Some((TARGET_COLUMN_INDEX, 0)));
}

#[test]
fn resize_window_updates_constraints() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let window_id = strip.insert_window(
        0,
        0,
        rat_scrolltile::SizeConstraint::Fixed(FIXED_WIDTH_CELLS),
        rat_scrolltile::SizeConstraint::Fixed(FIXED_HEIGHT_CELLS),
    );

    assert!(strip.resize_window(
        window_id,
        rat_scrolltile::SizeConstraint::Proportion(1.0),
        rat_scrolltile::SizeConstraint::Proportion(1.0),
    ));
    let (column_index, window_index) = strip
        .find_window(window_id)
        .expect("window should remain present");
    let window = &strip.columns()[column_index].windows()[window_index];

    assert_eq!(
        window.width_constraint,
        rat_scrolltile::SizeConstraint::Proportion(1.0)
    );
    assert_eq!(
        window.height_constraint,
        rat_scrolltile::SizeConstraint::Proportion(1.0)
    );
}

#[test]
fn insert_column_shifts_right() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, 0, 0);
    let second_id = insert_default_window(&mut strip, TARGET_COLUMN_INDEX, 0);

    let inserted_id = strip.insert_column(
        TARGET_COLUMN_INDEX,
        rat_scrolltile::SizeConstraint::Fixed(FIXED_WIDTH_CELLS),
        Some((
            rat_scrolltile::SizeConstraint::default(),
            rat_scrolltile::SizeConstraint::default(),
        )),
    );

    assert!(inserted_id.is_some());
    assert_eq!(
        strip.column_count(),
        usize_from_count(EXPECTED_THREE_COLUMN_COUNT)
    );
    assert_eq!(strip.find_window(first_id), Some((0, 0)));
    assert_eq!(
        strip.find_window(second_id),
        Some((usize_from_count(EXPECTED_TWO_COLUMN_COUNT), 0))
    );
}

#[test]
fn ids_never_reused() {
    let mut strip = rat_scrolltile::Strip::new(rat_scrolltile::StripConfig::default());
    let first_id = insert_default_window(&mut strip, 0, 0);
    assert!(strip.remove_window(first_id));
    let second_id = insert_default_window(&mut strip, 0, 0);

    assert_ne!(first_id, second_id);
}

fn insert_default_window(
    strip: &mut rat_scrolltile::Strip,
    column_index: usize,
    stack_position: usize,
) -> rat_scrolltile::WindowId {
    strip.insert_window(
        column_index,
        stack_position,
        rat_scrolltile::SizeConstraint::default(),
        rat_scrolltile::SizeConstraint::default(),
    )
}

fn usize_from_count(count: u64) -> usize {
    usize::try_from(count).expect("test counts fit usize")
}
