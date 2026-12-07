//! Pins the constraints that an S-expression row or remote-evaluator lane
//! would have to change. These tests document the current local-only engine;
//! passing them is not approval of a lane.

use super::FunctionRegistry;
use super::parse;
use crate::cell::CellError;
use crate::cell::CellValue;

#[test]
fn s_expression_and_row_pipeline_forms_are_not_a1_formulas() {
    for input in ["(+ 1 2)", "$1", "$*", "(reduce + $*)", "(fn [x] x)"] {
        assert!(
            parse(input).is_err(),
            "{input:?} unexpectedly parsed as an A1 formula"
        );
    }
}

#[test]
fn formula_values_have_no_pending_or_remote_variant() {
    let values = [
        CellValue::Empty,
        CellValue::Text("text".to_string()),
        CellValue::Number(1.0),
        CellValue::Boolean(true),
        CellValue::Error(CellError::ValueError),
        CellValue::Formula {
            expr: "1+1".to_string(),
            cached: Box::new(CellValue::Number(2.0)),
        },
    ];

    // This exhaustive match is the guard: adding a pending/remote variant
    // forces the lane evaluation to be revisited before it compiles.
    fn is_local(value: &CellValue) -> bool {
        match value {
            CellValue::Empty
            | CellValue::Text(_)
            | CellValue::Number(_)
            | CellValue::Boolean(_)
            | CellValue::Error(_)
            | CellValue::Formula { .. } => true,
        }
    }

    assert!(values.iter().all(is_local));
}

#[test]
fn custom_functions_remain_synchronous_and_local() {
    fn local(_: &[CellValue]) -> CellValue {
        CellValue::Number(1.0)
    }

    let mut registry = FunctionRegistry::new();
    registry.register("LOCAL", local);

    assert_eq!(registry.call("LOCAL", &[]), CellValue::Number(1.0));
    assert_eq!(
        registry.call("REMOTE", &[]),
        CellValue::Error(CellError::ValueError)
    );
}
