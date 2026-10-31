const FIXED_TEN_CELLS: u16 = 10;
const FIXED_TWENTY_CELLS: u16 = 20;
const FIXED_THIRTY_CELLS: u16 = 30;
const FIXED_SIXTY_CELLS: u16 = 60;
const TOTAL_FORTY_CELLS: u16 = 40;
const TOTAL_EIGHTY_ONE_CELLS: u16 = 81;
const TOTAL_NINETY_CELLS: u16 = 90;
const TOTAL_HUNDRED_CELLS: u16 = 100;
const SINGLE_GAP_CELLS: u16 = 1;
const FIVE_GAP_CELLS: u16 = 5;
const FIRST_PROPORTION: f32 = 1.0;
const SECOND_PROPORTION: f32 = 2.0;
const INVALID_WINDOW_ID_VALUE: u64 = 999;
const LARGE_MIN_CELLS: u16 = 40_000;
const TOTAL_TWENTY_FOUR_CELLS: u16 = 24;

#[test]
fn resolve_all_fixed() {
    let resolved_cells = crate::layout::resolve_constraints(
        &[
            crate::types::SizeConstraint::Fixed(FIXED_TEN_CELLS),
            crate::types::SizeConstraint::Fixed(FIXED_TWENTY_CELLS),
        ],
        TOTAL_HUNDRED_CELLS,
        0,
    );

    assert_eq!(resolved_cells, vec![FIXED_TEN_CELLS, FIXED_TWENTY_CELLS]);
}

#[test]
fn resolve_all_proportional() {
    let resolved_cells = crate::layout::resolve_constraints(
        &[
            crate::types::SizeConstraint::Proportion(FIRST_PROPORTION),
            crate::types::SizeConstraint::Proportion(SECOND_PROPORTION),
        ],
        TOTAL_NINETY_CELLS,
        0,
    );

    assert_eq!(resolved_cells, vec![FIXED_THIRTY_CELLS, FIXED_SIXTY_CELLS]);
}

#[test]
fn resolve_mixed_fixed_proportional() {
    let resolved_cells = crate::layout::resolve_constraints(
        &[
            crate::types::SizeConstraint::Fixed(FIXED_TWENTY_CELLS),
            crate::types::SizeConstraint::Proportion(FIRST_PROPORTION),
        ],
        TOTAL_EIGHTY_ONE_CELLS,
        SINGLE_GAP_CELLS,
    );

    assert_eq!(resolved_cells, vec![FIXED_TWENTY_CELLS, FIXED_SIXTY_CELLS]);
}

#[test]
fn resolve_minmax_clamps() {
    let resolved_cells = crate::layout::resolve_constraints(
        &[crate::types::SizeConstraint::MinMax(
            FIXED_TEN_CELLS,
            FIXED_THIRTY_CELLS,
        )],
        TOTAL_HUNDRED_CELLS,
        0,
    );

    assert_eq!(resolved_cells, vec![FIXED_THIRTY_CELLS]);
}

#[test]
fn resolve_min_grows() {
    let resolved_cells = crate::layout::resolve_constraints(
        &[crate::types::SizeConstraint::Min(FIXED_TEN_CELLS)],
        TOTAL_FORTY_CELLS,
        0,
    );

    assert_eq!(resolved_cells, vec![TOTAL_FORTY_CELLS]);
}

#[test]
fn resolve_minmax_with_inverted_bounds_keeps_the_minimum() {
    let resolved_cells = crate::layout::resolve_constraints(
        &[crate::types::SizeConstraint::MinMax(
            FIXED_THIRTY_CELLS,
            FIXED_TEN_CELLS,
        )],
        TOTAL_HUNDRED_CELLS,
        0,
    );

    assert_eq!(resolved_cells, vec![FIXED_THIRTY_CELLS]);
}

#[test]
fn resolve_minimums_that_overflow_u16_saturate_instead_of_panicking() {
    let resolved_cells = crate::layout::resolve_constraints(
        &[
            crate::types::SizeConstraint::Min(LARGE_MIN_CELLS),
            crate::types::SizeConstraint::Min(LARGE_MIN_CELLS),
        ],
        TOTAL_TWENTY_FOUR_CELLS,
        0,
    );

    assert_eq!(resolved_cells, vec![LARGE_MIN_CELLS, LARGE_MIN_CELLS]);
}

#[test]
fn resolve_empty() {
    let resolved_cells = crate::layout::resolve_constraints(&[], TOTAL_HUNDRED_CELLS, 0);

    assert!(resolved_cells.is_empty());
}

#[test]
fn resolve_with_gaps() {
    let resolved_cells = crate::layout::resolve_constraints(
        &[
            crate::types::SizeConstraint::Fixed(FIXED_TEN_CELLS),
            crate::types::SizeConstraint::Fixed(FIXED_TEN_CELLS),
            crate::types::SizeConstraint::Fixed(FIXED_TEN_CELLS),
        ],
        TOTAL_HUNDRED_CELLS,
        FIVE_GAP_CELLS,
    );

    assert_eq!(
        resolved_cells,
        vec![FIXED_TEN_CELLS, FIXED_TEN_CELLS, FIXED_TEN_CELLS]
    );
}

#[test]
fn remove_nonexistent_is_noop() {
    let mut strip = crate::Strip::new(crate::StripConfig::default());
    let window_id = strip.insert_window(
        0,
        0,
        crate::SizeConstraint::default(),
        crate::SizeConstraint::default(),
    );

    assert!(!strip.remove_window(crate::WindowId(INVALID_WINDOW_ID_VALUE)));
    assert_eq!(strip.focused(), None);
    assert_eq!(strip.find_window(window_id), Some((0, 0)));
}
