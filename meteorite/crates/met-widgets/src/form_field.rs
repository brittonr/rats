//! Compound form field: label + input + validation + help text.

use dioxus::prelude::*;
use met_core::Size;

const INLINE_HELP_MAX_BYTES: usize = 50;
const DEFAULT_TEXTAREA_ROWS: u32 = 3;
const DEFAULT_FIELD_CLASS: &str = "met-form-field";
const DEFAULT_LABEL_CLASS: &str = "met-form-label";
const DEFAULT_REQUIRED_CLASS: &str = "met-required";
const DEFAULT_HELP_ICON_CLASS: &str = "met-help-icon";
const DEFAULT_INPUT_CLASS: &str = "met-form-input";
const DEFAULT_ERROR_STATE_CLASS: &str = "met-has-error";
const DEFAULT_WARNING_STATE_CLASS: &str = "met-has-warning";
const DEFAULT_SUCCESS_STATE_CLASS: &str = "met-has-success";
const DEFAULT_DISABLED_CLASS: &str = "met-disabled";
const DEFAULT_ERROR_MESSAGE_CLASS: &str = "met-form-error";
const DEFAULT_WARNING_MESSAGE_CLASS: &str = "met-form-warning";
const DEFAULT_SUCCESS_MESSAGE_CLASS: &str = "met-form-success";
const DEFAULT_HELP_TEXT_CLASS: &str = "met-form-help";
const CHECKED_VALUE: &str = "true";
const UNCHECKED_VALUE: &str = "false";

/// Option for select inputs.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

/// Supported input types for [`FormField`].
#[derive(Clone, Debug, PartialEq)]
pub enum InputType {
    Text,
    Number {
        min: Option<f64>,
        max: Option<f64>,
        step: Option<f64>,
    },
    Email,
    Password,
    TextArea {
        rows: Option<u32>,
    },
    Select {
        options: Vec<SelectOption>,
    },
    Checkbox,
}

/// Validation state displayed under the input.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum ValidationState {
    #[default]
    None,
    Valid,
    Warning(String),
    Error(String),
}

/// CSS class names used by [`FormField`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormFieldClasses {
    pub field: String,
    pub label: String,
    pub required: String,
    pub help_icon: String,
    pub input: String,
    pub error_state: String,
    pub warning_state: String,
    pub success_state: String,
    pub disabled: String,
    pub error_message: String,
    pub warning_message: String,
    pub success_message: String,
    pub help_text: String,
}

impl Default for FormFieldClasses {
    fn default() -> Self {
        Self {
            field: DEFAULT_FIELD_CLASS.to_string(),
            label: DEFAULT_LABEL_CLASS.to_string(),
            required: DEFAULT_REQUIRED_CLASS.to_string(),
            help_icon: DEFAULT_HELP_ICON_CLASS.to_string(),
            input: DEFAULT_INPUT_CLASS.to_string(),
            error_state: DEFAULT_ERROR_STATE_CLASS.to_string(),
            warning_state: DEFAULT_WARNING_STATE_CLASS.to_string(),
            success_state: DEFAULT_SUCCESS_STATE_CLASS.to_string(),
            disabled: DEFAULT_DISABLED_CLASS.to_string(),
            error_message: DEFAULT_ERROR_MESSAGE_CLASS.to_string(),
            warning_message: DEFAULT_WARNING_MESSAGE_CLASS.to_string(),
            success_message: DEFAULT_SUCCESS_MESSAGE_CLASS.to_string(),
            help_text: DEFAULT_HELP_TEXT_CLASS.to_string(),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct FormFieldProps {
    pub label: String,
    pub value: String,
    pub input_type: InputType,
    pub on_change: EventHandler<String>,

    #[props(default)]
    pub validation: ValidationState,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub size: Size,
    #[props(default)]
    pub placeholder: Option<String>,
    #[props(default)]
    pub help_text: Option<String>,
    #[props(default)]
    pub on_enter: Option<EventHandler<()>>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub field_id: Option<String>,
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default)]
    pub classes: FormFieldClasses,
}

#[component]
pub fn FormField(props: FormFieldProps) -> Element {
    let input_class = build_input_classes(&props);
    let field_class = field_classes(&props.classes, &props.class);

    rsx! {
        div {
            class: "{field_class}",
            "data-testid": props.testid.unwrap_or_default(),
            label {
                class: "{props.classes.label}",
                r#for: props.field_id.clone(),
                "{props.label}"
                if props.required {
                    span { class: "{props.classes.required}", " *" }
                }
                if let Some(help) = &props.help_text {
                    if is_inline_help(help) {
                        span { class: "{props.classes.help_icon}", title: "{help}", "ⓘ" }
                    }
                }
            }
            {render_input(&props, &input_class)}
            {render_validation(&props.validation, &props.classes)}
            if let Some(help) = &props.help_text {
                if !is_inline_help(help) {
                    div { class: "{props.classes.help_text}", "{help}" }
                }
            }
        }
    }
}

fn field_classes(classes: &FormFieldClasses, extra_class: &str) -> String {
    join_classes(&[&classes.field, extra_class])
}

fn build_input_classes(props: &FormFieldProps) -> String {
    input_classes(props.size, &props.validation, props.disabled, &props.classes)
}

fn input_classes(size: Size, validation: &ValidationState, disabled: bool, classes: &FormFieldClasses) -> String {
    let validation_class = validation_state_class(validation, classes);
    let disabled_class = if disabled { classes.disabled.as_str() } else { "" };

    join_classes(&[&classes.input, size.class(), validation_class, disabled_class])
}

fn validation_state_class<'a>(validation: &ValidationState, classes: &'a FormFieldClasses) -> &'a str {
    match validation {
        ValidationState::Error(_) => &classes.error_state,
        ValidationState::Warning(_) => &classes.warning_state,
        ValidationState::Valid => &classes.success_state,
        ValidationState::None => "",
    }
}

fn is_inline_help(help: &str) -> bool {
    help.len() <= INLINE_HELP_MAX_BYTES
}

fn render_input(props: &FormFieldProps, class: &str) -> Element {
    let on_change = props.on_change;
    let on_enter = props.on_enter;
    let disabled = props.disabled;
    let placeholder = props.placeholder.clone().unwrap_or_default();
    let value = props.value.clone();
    let class = class.to_string();
    let field_id = props.field_id.clone();

    match &props.input_type {
        InputType::Text => rsx! {
            input {
                id: field_id,
                class: "{class}",
                r#type: "text",
                value: "{value}",
                placeholder: "{placeholder}",
                disabled: disabled,
                oninput: move |e| on_change.call(e.value()),
                onkeypress: move |e| {
                    if e.key() == Key::Enter && let Some(h) = &on_enter {
                        h.call(());
                    }
                },
            }
        },
        InputType::Number { min, max, step } => rsx! {
            input {
                id: field_id,
                class: "{class}",
                r#type: "number",
                value: "{value}",
                placeholder: "{placeholder}",
                disabled: disabled,
                min: min.map(|v| v.to_string()),
                max: max.map(|v| v.to_string()),
                step: step.map(|v| v.to_string()),
                oninput: move |e| on_change.call(e.value()),
                onkeypress: move |e| {
                    if e.key() == Key::Enter && let Some(h) = &on_enter {
                        h.call(());
                    }
                },
            }
        },
        InputType::Email => rsx! {
            input {
                id: field_id,
                class: "{class}",
                r#type: "email",
                value: "{value}",
                placeholder: "{placeholder}",
                disabled: disabled,
                oninput: move |e| on_change.call(e.value()),
            }
        },
        InputType::Password => rsx! {
            input {
                id: field_id,
                class: "{class}",
                r#type: "password",
                value: "{value}",
                placeholder: "{placeholder}",
                disabled: disabled,
                oninput: move |e| on_change.call(e.value()),
            }
        },
        InputType::TextArea { rows } => {
            let rows = rows.unwrap_or(DEFAULT_TEXTAREA_ROWS);
            rsx! {
                textarea {
                    id: field_id,
                    class: "{class}",
                    value: "{value}",
                    placeholder: "{placeholder}",
                    disabled: disabled,
                    rows: rows,
                    oninput: move |e| on_change.call(e.value()),
                }
            }
        }
        InputType::Select { options } => {
            let options = options.clone();
            rsx! {
                select {
                    id: field_id,
                    class: "{class}",
                    disabled: disabled,
                    onchange: move |e| on_change.call(e.value()),
                    if !placeholder.is_empty() {
                        option { value: "", disabled: true, selected: value.is_empty(), "{placeholder}" }
                    }
                    for opt in options {
                        option {
                            value: "{opt.value}",
                            selected: value == opt.value,
                            disabled: opt.disabled,
                            "{opt.label}"
                        }
                    }
                }
            }
        }
        InputType::Checkbox => rsx! {
            input {
                id: field_id,
                class: "{class}",
                r#type: "checkbox",
                checked: value == CHECKED_VALUE,
                disabled: disabled,
                onchange: move |e| {
                    on_change.call(if e.checked() { CHECKED_VALUE.into() } else { UNCHECKED_VALUE.into() });
                },
            }
        },
    }
}

fn render_validation(state: &ValidationState, classes: &FormFieldClasses) -> Element {
    match state {
        ValidationState::Error(msg) => rsx! {
            div { class: "{classes.error_message}", "⚠ {msg}" }
        },
        ValidationState::Warning(msg) => rsx! {
            div { class: "{classes.warning_message}", "⚠ {msg}" }
        },
        ValidationState::Valid => rsx! {
            div { class: "{classes.success_message}", "✓ Valid" }
        },
        ValidationState::None => rsx! {},
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-field";
    const LONG_HELP: &str = "This help text is intentionally long enough to be rendered below the field.";

    #[test]
    fn field_classes_include_base_and_extra_class() {
        let classes = field_classes(&FormFieldClasses::default(), EXTRA_CLASS);

        assert_eq!(classes, "met-form-field consumer-field");
    }

    #[test]
    fn input_classes_include_state_size_and_disabled_classes() {
        let classes =
            input_classes(Size::Lg, &ValidationState::Error("bad".to_string()), true, &FormFieldClasses::default());

        assert_eq!(classes, "met-form-input met-lg met-has-error met-disabled");
    }

    #[test]
    fn input_classes_omit_empty_optional_state_classes() {
        let classes = input_classes(Size::Md, &ValidationState::None, false, &FormFieldClasses::default());

        assert_eq!(classes, "met-form-input met-md");
    }

    #[test]
    fn validation_state_class_maps_warning() {
        let classes = FormFieldClasses::default();
        let state = ValidationState::Warning("careful".to_string());

        assert_eq!(validation_state_class(&state, &classes), "met-has-warning");
    }

    #[test]
    fn inline_help_uses_byte_threshold() {
        assert!(is_inline_help("short help"));
        assert!(!is_inline_help(LONG_HELP));
    }
}
