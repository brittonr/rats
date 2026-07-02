//! Pure selection projections for segmented controls and filter chips.

use super::base::*;

const STATE_READY: &str = "ready";
const STATE_MULTI: &str = "multi";
const DIAG_DUPLICATE_OPTION: &str = "option identifiers are duplicated";
const DIAG_REQUIRED_SELECTION: &str = "required selection is empty";
const DIAG_MISSING_SELECTION: &str = "selected identifier is missing";
const DIAG_DISABLED_SELECTION: &str = "disabled option is selected";
const DIAG_CHIP_OVERFLOW: &str = "chip row cannot fit without overflow behavior";
const SEGMENT_WIDTH_PX: u32 = 80;
const CHIP_WIDTH_PX: u32 = 96;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentedInput {
    pub options: Vec<OptionSpec>,
    pub selected_id: Option<String>,
    pub required: bool,
    pub viewport_width_px: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChipsInput {
    pub chips: Vec<OptionSpec>,
    pub active_ids: Vec<String>,
    pub allow_wrap: bool,
    pub viewport_width_px: u32,
}

#[must_use]
pub fn project_segmented(input: &SegmentedInput) -> Projection {
    let mut projection = Projection::new(PrimitiveKind::SegmentedControl, STATE_READY, Bounds {
        x_px: u32::default(),
        y_px: u32::default(),
        width_px: input.viewport_width_px,
        height_px: touch_target_px(),
    });
    validate_segmented(input, &mut projection);
    projection.items = input
        .options
        .iter()
        .map(|option| option_item(option, input.selected_id.as_deref() == Some(option.id.as_str())))
        .collect();
    projection.intents = projection
        .items
        .iter()
        .filter(|item| !item.disabled)
        .map(|item| Intent::Select(item.id.clone()))
        .collect();
    projection
}

#[must_use]
pub fn project_chips(input: &ChipsInput) -> Projection {
    let mut projection = Projection::new(PrimitiveKind::FilterChips, STATE_MULTI, Bounds {
        x_px: u32::default(),
        y_px: u32::default(),
        width_px: input.viewport_width_px,
        height_px: touch_target_px(),
    });
    validate_chips(input, &mut projection);
    projection.items = input
        .chips
        .iter()
        .map(|chip| option_item(chip, input.active_ids.iter().any(|active_id| active_id == &chip.id)))
        .collect();
    projection.intents = projection
        .items
        .iter()
        .filter(|item| !item.disabled)
        .map(|item| Intent::Toggle(item.id.clone()))
        .collect();
    projection
}

fn validate_segmented(input: &SegmentedInput, projection: &mut Projection) {
    if duplicate_ids(input.options.iter().map(|option| option.id.as_str())) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::DuplicateIdentifier, DIAG_DUPLICATE_OPTION, None));
    }
    if input.required && input.selected_id.is_none() {
        projection.diagnostics.push(diagnostic(
            DiagnosticCode::MissingRequiredSelection,
            DIAG_REQUIRED_SELECTION,
            None,
        ));
    }
    if let Some(selected_id) = &input.selected_id {
        validate_selected_option(selected_id, &input.options, projection);
    }
    if !has_visible_capacity(visible_count(&input.options), SEGMENT_WIDTH_PX, input.viewport_width_px) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::Overflow, DIAG_CHIP_OVERFLOW, None));
    }
}

fn validate_chips(input: &ChipsInput, projection: &mut Projection) {
    if duplicate_ids(input.chips.iter().map(|chip| chip.id.as_str())) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::DuplicateIdentifier, DIAG_DUPLICATE_OPTION, None));
    }
    for active_id in &input.active_ids {
        validate_selected_option(active_id, &input.chips, projection);
    }
    if !input.allow_wrap && !has_visible_capacity(visible_count(&input.chips), CHIP_WIDTH_PX, input.viewport_width_px) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::Overflow, DIAG_CHIP_OVERFLOW, None));
    }
}

fn validate_selected_option(selected_id: &str, options: &[OptionSpec], projection: &mut Projection) {
    match options.iter().find(|option| option.id == selected_id) {
        Some(option) if option.disabled => projection.diagnostics.push(diagnostic(
            DiagnosticCode::DisabledSelection,
            DIAG_DISABLED_SELECTION,
            Some(option.id.clone()),
        )),
        Some(_) => {}
        None => projection.diagnostics.push(diagnostic(
            DiagnosticCode::MissingSelectedIdentifier,
            DIAG_MISSING_SELECTION,
            Some(selected_id.to_string()),
        )),
    }
}

fn visible_count(options: &[OptionSpec]) -> u32 {
    options.iter().filter(|option| !option.hidden).count().try_into().unwrap_or(u32::MAX)
}
