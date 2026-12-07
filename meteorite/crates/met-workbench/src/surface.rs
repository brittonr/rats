//! Meteorite-owned dispatch and cross-surface receipt comparison.

use rats_workbench::message::{SurfaceInput, Transition};
use rats_workbench::model::AppModel;
use rats_workbench::{apply_input, reference_receipt, run_fixture};

/// Dispatches one normalized input through the one Workbench model.
#[must_use]
pub fn dispatch(model: &mut AppModel, input: SurfaceInput) -> Transition {
    apply_input(model, input)
}

/// Returns the fixture receipt through this shell's dispatch path.
#[must_use]
pub fn surface_receipt() -> rats_workbench::SurfaceReceipt {
    run_fixture(dispatch)
}

/// Returns the canonical model receipt.
#[must_use]
pub fn model_reference() -> rats_workbench::SurfaceReceipt {
    reference_receipt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meteorite_receipt_is_byte_identical_to_the_model_reference() {
        let receipt = surface_receipt();
        assert_eq!(receipt.steps.len(), rats_workbench::fixture_inputs().len());
        if let Err(difference) = rats_workbench::compare_receipts("met-workbench", &receipt, &model_reference()) {
            panic!("{difference}");
        }
    }
}
