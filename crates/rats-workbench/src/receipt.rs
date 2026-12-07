//! Canonical model-state receipts used to compare surfaces.
//!
//! A receipt contains no pixel, font, timing, or shell label. Every surface
//! dispatches the same fixture and must produce this exact text.

use std::fmt::Write as _;

use crate::message::{Diagnostic, Effect, Transition, encode_diagnostics};
use crate::model::{AppModel, PanelFocus};
use crate::projection::project;

/// Receipt schema version.
pub const RECEIPT_SCHEMA: &str = "rats-workbench-receipt-v1";

/// One receipt step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptStep {
    /// One-based step index.
    pub index: usize,
    /// Canonical input encoding.
    pub input: String,
    /// Whether the model accepted the input.
    pub accepted: bool,
    /// Encoded diagnostics.
    pub diagnostics: String,
    /// Encoded effects returned by the transition.
    pub effects: String,
    /// Canonical model state after the transition.
    pub state: String,
}

/// Complete fixture receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceReceipt {
    /// Initial canonical model state.
    pub initial: String,
    /// Steps in fixture order.
    pub steps: Vec<ReceiptStep>,
}

impl SurfaceReceipt {
    /// Renders the receipt exactly as compared across surfaces.
    #[must_use]
    pub fn render(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "schema={RECEIPT_SCHEMA}");
        let _ = writeln!(text, "initial={}", self.initial);
        for step in &self.steps {
            let _ = writeln!(
                text,
                "step={:03} input={} accepted={} diagnostics={} effects={} state={}",
                step.index,
                step.input,
                step.accepted,
                step.diagnostics,
                step.effects,
                step.state
            );
        }
        text
    }

    /// Returns the canonical model state after each step.
    #[must_use]
    pub fn states(&self) -> Vec<String> {
        self.steps.iter().map(|step| step.state.clone()).collect()
    }
}

/// Builds one step record from a transition.
#[must_use]
pub fn receipt_step(
    index: usize,
    input: &str,
    transition: &Transition,
    model: &AppModel,
) -> ReceiptStep {
    ReceiptStep {
        index,
        input: input.to_string(),
        accepted: transition.accepted,
        diagnostics: encode_diagnostics(&transition.diagnostics),
        effects: encode_effects(&transition.effects),
        state: model_state(model),
    }
}

/// Canonical model state.
#[must_use]
pub fn model_state(model: &AppModel) -> String {
    let view = project(model);
    let mut text = String::new();
    let _ = write!(
        text,
        "rev={} focus={} status={} theme={} dock={}:{}",
        view.revision,
        view.focus.label(),
        view.status,
        view.theme.id.label(),
        view.dock.orientation.label(),
        view.dock.split_percent
    );
    text.push_str(" dockpanels=");
    for (index, panel) in view.dock.panels.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        let _ = write!(
            text,
            "{}:{:?}:{}x{}+{}+{}:{}",
            panel.id,
            panel.frame,
            panel.frame.width,
            panel.frame.height,
            panel.frame.x,
            panel.frame.y,
            u8::from(panel.active)
        );
    }
    let _ = write!(
        text,
        " table=cursor:{} window:{}..{}/{} selected:{} rows:",
        view.table.cursor, view.table.visible_start, view.table.visible_end, view.table.total,
        view.table
            .selected
            .map_or_else(|| "none".to_string(), |id| id.to_string())
    );
    for (index, row) in view.table.rows.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        let _ = write!(text, "{}{}", row.id, if row.selected { "*" } else { "" });
    }
    let _ = write!(
        text,
        " tree=cursor:{} selected:{} rows:",
        view.tree.cursor,
        view.tree
            .selected
            .map_or_else(|| "none".to_string(), |node| node.to_string())
    );
    for (index, row) in view.tree.rows.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        let _ = write!(
            text,
            "{}{}{}",
            row.node,
            if row.expanded { "+" } else { "" },
            if row.selected { "*" } else { "" }
        );
    }
    let _ = write!(
        text,
        " query=text:{} status:{} active:{} matches:{}",
        view.query.text,
        view.query
            .status
            .map_or_else(|| "none".to_string(), |status| status.label().to_string()),
        u8::from(view.query.active),
        view.query.match_count
    );
    text.push_str(" matched=");
    for (index, record) in model.query().matches.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        let _ = write!(text, "{}", model.dataset().records()[*record].id());
    }
    let _ = write!(
        text,
        " palette=open:{} query:{} active:{} rows:",
        u8::from(view.palette.open),
        view.palette.query,
        view.palette
            .active
            .clone()
            .unwrap_or_else(|| "none".to_string())
    );
    for (index, row) in view.palette.rows.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        let _ = write!(text, "{}{}", row.action, if row.active { "*" } else { "" });
    }
    let _ = write!(
        text,
        " dialog=open:{} title:{} focused:{} controls:",
        u8::from(view.dialog.open),
        view.dialog.title,
        view.dialog
            .focused
            .clone()
            .unwrap_or_else(|| "none".to_string())
    );
    for (index, control) in view.dialog.controls.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        let _ = write!(
            text,
            "{}{}",
            control.id,
            if control.focused { "*" } else { "" }
        );
    }
    text.push_str(" pending=");
    for (index, effect) in view.pending.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push_str(&effect.effect);
    }
    text
}

/// Canonical effect list encoding.
#[must_use]
pub fn encode_effects(effects: &[Effect]) -> String {
    let mut text = String::new();
    for (index, effect) in effects.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push_str(&effect.encode());
    }
    text
}

/// Canonical diagnostics encoding helper for tests.
#[must_use]
pub fn diagnostics_text(diagnostics: &[Diagnostic]) -> String {
    encode_diagnostics(diagnostics)
}

/// Compares a surface receipt with the canonical model receipt.
///
/// The error names the surface and the first differing step and field so a
/// shell-local rule cannot fail anonymously.
///
/// # Errors
///
/// Returns a stable diagnostic when the initial state, step count, or any step
/// field differs.
pub fn compare_receipts(
    surface: &str,
    actual: &SurfaceReceipt,
    expected: &SurfaceReceipt,
) -> Result<(), String> {
    if actual.initial != expected.initial {
        return Err(format!(
            "surface={surface} step=initial field=initial expected={} actual={}",
            expected.initial, actual.initial
        ));
    }
    if actual.steps.len() != expected.steps.len() {
        return Err(format!(
            "surface={surface} step=count field=steps expected={} actual={}",
            expected.steps.len(),
            actual.steps.len()
        ));
    }
    for (actual_step, expected_step) in actual.steps.iter().zip(&expected.steps) {
        let index = expected_step.index;
        let fields = [
            (
                "index",
                actual_step.index.to_string(),
                expected_step.index.to_string(),
            ),
            (
                "input",
                actual_step.input.clone(),
                expected_step.input.clone(),
            ),
            (
                "accepted",
                actual_step.accepted.to_string(),
                expected_step.accepted.to_string(),
            ),
            (
                "diagnostics",
                actual_step.diagnostics.clone(),
                expected_step.diagnostics.clone(),
            ),
            (
                "effects",
                actual_step.effects.clone(),
                expected_step.effects.clone(),
            ),
            (
                "state",
                actual_step.state.clone(),
                expected_step.state.clone(),
            ),
        ];
        for (field, actual_value, expected_value) in fields {
            if actual_value != expected_value {
                return Err(format!(
                    "surface={surface} step={index:03} field={field} expected={expected_value} actual={actual_value}"
                ));
            }
        }
    }
    Ok(())
}

/// Focus label helper for shell headers.
#[must_use]
pub fn focus_label(focus: PanelFocus) -> &'static str {
    focus.label()
}

#[cfg(test)]
mod tests {
    use super::compare_receipts;
    use crate::fixture::reference_receipt;

    #[test]
    fn receipt_is_deterministic_and_same_schema() {
        let first = reference_receipt();
        let second = reference_receipt();
        assert_eq!(first.render(), second.render());
        assert!(first.render().starts_with("schema=rats-workbench-receipt-v1\n"));
        assert_eq!(first.steps.len(), crate::fixture::fixture_inputs().len());
    }

    #[test]
    fn receipt_state_tracks_the_model() {
        let receipt = reference_receipt();
        assert!(receipt.initial.contains("rev=0"));
        assert!(receipt.render().contains("table=cursor:0"));
    }

    #[test]
    fn comparison_names_the_surface_and_first_differing_step() {
        let receipt = reference_receipt();
        assert_eq!(compare_receipts("reference", &receipt, &receipt), Ok(()));
        let mut mutated = receipt.clone();
        mutated.steps[2].state.push_str("-drift");
        let error = compare_receipts("iced-workbench", &mutated, &receipt)
            .expect_err("mutated step must differ");
        assert!(error.contains("surface=iced-workbench"), "{error}");
        assert!(error.contains("step=003"), "{error}");
        assert!(error.contains("field=state"), "{error}");
    }
}
