use super::*;

struct MockGrid {
    cells: std::collections::HashMap<crate::cell::CellAddr, crate::cell::CellValue>,
}

impl MockGrid {
    fn new() -> Self {
        Self {
            cells: std::collections::HashMap::new(),
        }
    }

    fn set(&mut self, addr: crate::cell::CellAddr, value: crate::cell::CellValue) {
        self.cells.insert(addr, value);
    }
}

impl Grid for MockGrid {
    fn get(&self, addr: crate::cell::CellAddr) -> &crate::cell::CellValue {
        self.cells
            .get(&addr)
            .unwrap_or(&crate::cell::CellValue::Empty)
    }
}

#[test]
fn test_parse_and_eval_simple() {
    let grid = MockGrid::new();

    let expr = parse("1+2").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Number(3.0));
}

#[test]
fn test_precedence() {
    let grid = MockGrid::new();

    let expr = parse("2+3*4").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Number(14.0));

    let expr = parse("(2+3)*4").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Number(20.0));
}

#[test]
fn test_division_by_zero() {
    let grid = MockGrid::new();

    let expr = parse("1/0").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(
        result,
        crate::cell::CellValue::Error(crate::cell::CellError::DivByZero)
    );
}

#[test]
fn test_cell_references() {
    let mut grid = MockGrid::new();
    grid.set(
        crate::cell::CellAddr::from_host(0, 0),
        crate::cell::CellValue::Number(5.0),
    );
    grid.set(
        crate::cell::CellAddr::from_host(1, 0),
        crate::cell::CellValue::Number(3.0),
    );

    let expr = parse("A1+B1").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Number(8.0));
}

#[test]
fn test_sum_function() {
    let mut grid = MockGrid::new();
    grid.set(
        crate::cell::CellAddr::from_host(0, 0),
        crate::cell::CellValue::Number(1.0),
    );
    grid.set(
        crate::cell::CellAddr::from_host(0, 1),
        crate::cell::CellValue::Number(2.0),
    );
    grid.set(
        crate::cell::CellAddr::from_host(0, 2),
        crate::cell::CellValue::Number(3.0),
    );

    let expr = parse("SUM(A1:A3)").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Number(6.0));
}

#[test]
fn test_count_function() {
    let mut grid = MockGrid::new();
    grid.set(
        crate::cell::CellAddr::from_host(0, 0),
        crate::cell::CellValue::Number(1.0),
    );
    grid.set(
        crate::cell::CellAddr::from_host(0, 1),
        crate::cell::CellValue::Empty,
    );
    grid.set(
        crate::cell::CellAddr::from_host(0, 2),
        crate::cell::CellValue::Text("hello".to_string()),
    );

    let expr = parse("COUNT(A1:A3)").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Number(2.0));
}

#[test]
fn test_ranges_near_the_cell_limit_evaluate_without_tripping_bounds() {
    let grid = MockGrid::new();

    // Each formula needs more than 4096 evaluation values once its range cells
    // are counted, which must not trip the frame-bound assertion.
    for formula in [
        "SUM(A1:A4095)",
        "SUM(A1:A4096)",
        "SUM(B1:B3000)+SUM(C1:C3000)",
    ] {
        let result = evaluate(&parse(formula).unwrap(), &grid);
        assert_eq!(result, crate::cell::CellValue::Number(0.0), "{formula}");
    }
}

#[test]
fn test_leading_decimal_point_is_part_of_the_number() {
    let grid = MockGrid::new();

    let result = evaluate(&parse(".5+1").unwrap(), &grid);

    assert_eq!(result, crate::cell::CellValue::Number(1.5));
}

#[test]
fn test_unknown_characters_and_identifiers_are_parse_errors() {
    // Each of these used to parse by silently ignoring the unknown part.
    for formula in ["1+2#", "1@+2", "A1 foo", "1 foo 2", "foo", "A1 B", "$A1"] {
        assert!(
            matches!(parse(formula), Err(crate::cell::CellError::ParseError)),
            "{formula}"
        );
    }
}

#[test]
fn test_if_function() {
    let grid = MockGrid::new();

    let expr = parse("IF(1,5,10)").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Number(5.0));

    let expr = parse("IF(0,5,10)").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Number(10.0));
}

#[test]
fn test_dependency_graph() {
    let mut graph = DependencyGraph::new();

    let expr = parse("B1+C1").unwrap();
    graph.update_deps(crate::cell::CellAddr::from_host(0, 0), &expr);

    let deps_b1 = graph.get_dependents(crate::cell::CellAddr::from_host(1, 0));
    assert!(deps_b1.contains(&crate::cell::CellAddr::from_host(0, 0)));

    let deps_c1 = graph.get_dependents(crate::cell::CellAddr::from_host(2, 0));
    assert!(deps_c1.contains(&crate::cell::CellAddr::from_host(0, 0)));
}

#[test]
fn test_recalc_order() {
    let mut graph = DependencyGraph::new();

    let expr = parse("B1+C1").unwrap();
    graph.update_deps(crate::cell::CellAddr::from_host(0, 0), &expr);

    let expr = parse("A1*2").unwrap();
    graph.update_deps(crate::cell::CellAddr::from_host(3, 0), &expr);

    let order = graph
        .get_recalc_order(crate::cell::CellAddr::from_host(1, 0))
        .unwrap();

    assert!(order.contains(&crate::cell::CellAddr::from_host(0, 0)));
    assert!(order.contains(&crate::cell::CellAddr::from_host(3, 0)));
}

#[test]
fn test_recalc_order_puts_dependencies_before_dependents() {
    let mut graph = DependencyGraph::new();
    // A1 = B1+C1 and D1 = A1*2, so a change to B1 must refresh A1 before D1.
    graph.update_deps(
        crate::cell::CellAddr::from_host(0, 0),
        &parse("B1+C1").unwrap(),
    );
    graph.update_deps(
        crate::cell::CellAddr::from_host(3, 0),
        &parse("A1*2").unwrap(),
    );

    let order = graph
        .get_recalc_order(crate::cell::CellAddr::from_host(1, 0))
        .unwrap();

    assert_eq!(
        order,
        vec![
            crate::cell::CellAddr::from_host(0, 0),
            crate::cell::CellAddr::from_host(3, 0),
        ]
    );
}

#[test]
fn test_cycle_detection() {
    let mut graph = DependencyGraph::new();

    let expr = parse("B1").unwrap();
    graph.update_deps(crate::cell::CellAddr::from_host(0, 0), &expr);

    let expr = parse("A1").unwrap();
    graph.update_deps(crate::cell::CellAddr::from_host(1, 0), &expr);

    let result = graph.get_recalc_order(crate::cell::CellAddr::from_host(0, 0));
    assert!(matches!(result, Err(crate::cell::CellError::CycleError)));
}

#[test]
fn test_update_deps_stops_walking_a_huge_range_at_the_dependency_cap() {
    // About 3e14 cells: visiting every one never finishes.
    let mut graph = DependencyGraph::new();
    let formula_cell = crate::cell::CellAddr::from_host(0, 0);

    graph.update_deps(formula_cell, &parse("SUM(B1:ZZZZZZ999999)").unwrap());

    // Dependencies are recorded in row-major order up to the cap.
    assert_eq!(
        graph.get_dependents(crate::cell::CellAddr::from_host(1, 0)),
        vec![formula_cell]
    );
}

#[test]
fn test_comparison_operators() {
    let grid = MockGrid::new();

    let expr = parse("5>3").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Boolean(true));

    let expr = parse("2<=2").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Boolean(true));

    let expr = parse("1<>1").unwrap();
    let result = evaluate(&expr, &grid);
    assert_eq!(result, crate::cell::CellValue::Boolean(false));
}

#[test]
fn test_deeply_nested_parentheses_are_a_parse_error_not_a_stack_overflow() {
    // The parser recurses once per level, and a draft may be a mebibyte long.
    let formula = format!("{}1{}", "(".repeat(100_000), ")".repeat(100_000));

    assert!(matches!(
        parse(&formula),
        Err(crate::cell::CellError::ParseError)
    ));
}

#[test]
fn test_nesting_is_allowed_up_to_the_bound() {
    let nested = |depth: usize| format!("{}1{}", "(".repeat(depth), ")".repeat(depth));

    assert!(parse(&nested(64)).is_ok());
    assert!(matches!(
        parse(&nested(65)),
        Err(crate::cell::CellError::ParseError)
    ));
}

#[test]
fn test_function_arguments_count_towards_the_nesting_bound() {
    let formula = format!("{}1{}", "SUM(".repeat(100_000), ")".repeat(100_000));

    assert!(matches!(
        parse(&formula),
        Err(crate::cell::CellError::ParseError)
    ));
}

#[test]
fn test_a_formula_with_more_tokens_than_the_bound_is_a_parse_error() {
    // Every operator deepens the parsed tree, and dropping it recurses through it.
    let too_long = format!("{}1", "1+".repeat(10_000));
    let long_enough = format!("{}1", "1+".repeat(4_000));

    assert!(matches!(
        parse(&too_long),
        Err(crate::cell::CellError::ParseError)
    ));
    assert!(parse(&long_enough).is_ok());
}

#[test]
fn blank_cells_are_ignored_by_min_max_and_average() {
    let mut grid = MockGrid::new();
    let at =
        |column: u64, row: u64| crate::cell::CellAddr::from_zero_based_u64(column, row).unwrap();
    grid.set(at(1, 0), crate::cell::CellValue::Number(13.0));
    // B2 stays empty.
    grid.set(at(1, 2), crate::cell::CellValue::Text("note".into()));
    grid.set(at(1, 3), crate::cell::CellValue::Number(7.0));
    grid.set(at(0, 0), crate::cell::CellValue::Number(-5.0));

    // A blank is not a zero: MIN of {13, blank, text, 7} is 7 and MAX of {-5, blank} is -5.
    assert_eq!(
        evaluate(&parse("MIN(B1:B4)").unwrap(), &grid),
        crate::cell::CellValue::Number(7.0)
    );
    assert_eq!(
        evaluate(&parse("MAX(A1:A2)").unwrap(), &grid),
        crate::cell::CellValue::Number(-5.0)
    );
    // AVERAGE divides by the numbers it has, not by the cells the range spans.
    assert_eq!(
        evaluate(&parse("AVG(B1:B4)").unwrap(), &grid),
        crate::cell::CellValue::Number(10.0)
    );
    // Nothing to average is a division by zero, not a zero average.
    assert_eq!(
        evaluate(&parse("AVG(B2)").unwrap(), &grid),
        crate::cell::CellValue::Error(crate::cell::CellError::DivByZero)
    );
    assert_eq!(
        evaluate(&parse("AVG(B3)").unwrap(), &grid),
        crate::cell::CellValue::Error(crate::cell::CellError::DivByZero)
    );
}

#[test]
fn numeric_aggregates_propagate_a_cell_error_instead_of_ignoring_it() {
    let mut grid = MockGrid::new();
    let at =
        |column: u64, row: u64| crate::cell::CellAddr::from_zero_based_u64(column, row).unwrap();
    grid.set(at(0, 0), crate::cell::CellValue::Number(1.0));
    grid.set(
        at(0, 1),
        crate::cell::CellValue::Error(crate::cell::CellError::DivByZero),
    );
    grid.set(at(0, 2), crate::cell::CellValue::Number(3.0));

    // An error inside the range is the range's value, not missing data: silently summing the
    // other cells would report a plausible total that contradicts the cell the user can see.
    for formula in ["SUM(A1:A3)", "AVG(A1:A3)", "MIN(A1:A3)", "MAX(A1:A3)"] {
        assert_eq!(
            evaluate(&parse(formula).unwrap(), &grid),
            crate::cell::CellValue::Error(crate::cell::CellError::DivByZero),
            "{formula}"
        );
    }
    // COUNT reports how many cells hold something, so an error is counted, not propagated.
    assert_eq!(
        evaluate(&parse("COUNT(A1:A3)").unwrap(), &grid),
        crate::cell::CellValue::Number(3.0)
    );

    // Text is not data for a numeric aggregate, even when it looks like a number.
    let mut text_grid = MockGrid::new();
    text_grid.set(at(1, 0), crate::cell::CellValue::Text("12".into()));
    text_grid.set(at(1, 1), crate::cell::CellValue::Number(4.0));
    assert_eq!(
        evaluate(&parse("SUM(B1:B2)").unwrap(), &text_grid),
        crate::cell::CellValue::Number(4.0)
    );
}
