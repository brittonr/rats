use dioxus::prelude::*;
use met_core::Size;

const FORM_GROUP_CLASS: &str = "met-form-group";
const FORM_LABEL_CLASS: &str = "met-form-label";
const FORM_LABEL_REQUIRED_CLASS: &str = "met-form-label-required";
const FORM_INPUT_CLASS: &str = "met-form-input";
const FORM_SELECT_CLASS: &str = "met-form-select";
const FORM_TEXTAREA_CLASS: &str = "met-form-textarea";
const FORM_CHECKBOX_CLASS: &str = "met-form-checkbox";
const FORM_ERROR_CLASS: &str = "met-form-error";
const FORM_INPUT_ERROR_CLASS: &str = "met-form-input-error";
const DEFAULT_INPUT_TYPE: &str = "text";
const DEFAULT_TEXTAREA_ROWS: u32 = 3;

#[derive(Props, Clone, PartialEq)]
pub struct FormGroupProps {
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    pub children: Element,
}

#[component]
pub fn FormGroup(props: FormGroupProps) -> Element {
    let class = form_group_classes(&props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct FormLabelProps {
    pub text: String,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub r#for: Option<String>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn FormLabel(props: FormLabelProps) -> Element {
    let class = form_label_classes(props.required, &props.class);

    rsx! {
        label {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            r#for: props.r#for,
            {props.text}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct FormInputProps {
    pub value: String,
    pub onchange: EventHandler<String>,
    #[props(default = DEFAULT_INPUT_TYPE.to_string())]
    pub r#type: String,
    #[props(default)]
    pub placeholder: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub size: Size,
    #[props(default = false)]
    pub error: bool,
    #[props(default)]
    pub id: Option<String>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn FormInput(props: FormInputProps) -> Element {
    let class = form_control_classes(FORM_INPUT_CLASS, props.size, props.error, &props.class);

    rsx! {
        input {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            r#type: "{props.r#type}",
            value: "{props.value}",
            placeholder: "{props.placeholder}",
            disabled: props.disabled,
            required: props.required,
            id: props.id,
            oninput: move |e| props.onchange.call(e.value()),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct FormTextareaProps {
    pub value: String,
    pub onchange: EventHandler<String>,
    #[props(default)]
    pub placeholder: String,
    #[props(default = DEFAULT_TEXTAREA_ROWS)]
    pub rows: u32,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub error: bool,
    #[props(default)]
    pub id: Option<String>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn FormTextarea(props: FormTextareaProps) -> Element {
    let class = form_textarea_classes(props.error, &props.class);

    rsx! {
        textarea {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            value: "{props.value}",
            placeholder: "{props.placeholder}",
            rows: props.rows as i64,
            disabled: props.disabled,
            required: props.required,
            id: props.id,
            oninput: move |e| props.onchange.call(e.value()),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct FormSelectProps {
    pub value: String,
    pub onchange: EventHandler<String>,
    pub children: Element,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub size: Size,
    #[props(default = false)]
    pub error: bool,
    #[props(default)]
    pub id: Option<String>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn FormSelect(props: FormSelectProps) -> Element {
    let class = form_control_classes(FORM_SELECT_CLASS, props.size, props.error, &props.class);

    rsx! {
        select {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            value: "{props.value}",
            disabled: props.disabled,
            required: props.required,
            id: props.id,
            onchange: move |e| props.onchange.call(e.value()),
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct FormCheckboxProps {
    pub checked: bool,
    pub onchange: EventHandler<bool>,
    pub label: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub id: Option<String>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn FormCheckbox(props: FormCheckboxProps) -> Element {
    let class = form_checkbox_classes(&props.class);

    rsx! {
        label {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            input {
                r#type: "checkbox",
                checked: props.checked,
                disabled: props.disabled,
                id: props.id,
                onchange: move |e| props.onchange.call(e.checked()),
            }
            {props.label}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct FormErrorProps {
    pub message: String,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn FormError(props: FormErrorProps) -> Element {
    let class = form_error_classes(&props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            {props.message}
        }
    }
}

fn form_group_classes(extra_class: &str) -> String {
    join_classes(&[FORM_GROUP_CLASS, extra_class])
}

fn form_label_classes(required: bool, extra_class: &str) -> String {
    let required_class = if required { FORM_LABEL_REQUIRED_CLASS } else { "" };
    join_classes(&[FORM_LABEL_CLASS, required_class, extra_class])
}

fn form_control_classes(base_class: &'static str, size: Size, error: bool, extra_class: &str) -> String {
    let error_class = if error { FORM_INPUT_ERROR_CLASS } else { "" };
    join_classes(&[base_class, size.class(), error_class, extra_class])
}

fn form_textarea_classes(error: bool, extra_class: &str) -> String {
    let error_class = if error { FORM_INPUT_ERROR_CLASS } else { "" };
    join_classes(&[FORM_TEXTAREA_CLASS, error_class, extra_class])
}

fn form_checkbox_classes(extra_class: &str) -> String {
    join_classes(&[FORM_CHECKBOX_CLASS, extra_class])
}

fn form_error_classes(extra_class: &str) -> String {
    join_classes(&[FORM_ERROR_CLASS, extra_class])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-form";

    #[test]
    fn form_group_classes_append_extra_class() {
        assert_eq!(form_group_classes(EXTRA_CLASS), "met-form-group consumer-form");
    }

    #[test]
    fn form_label_classes_include_required_state() {
        assert_eq!(form_label_classes(true, EXTRA_CLASS), "met-form-label met-form-label-required consumer-form");
    }

    #[test]
    fn form_control_classes_include_size_error_and_extra_class() {
        assert_eq!(
            form_control_classes(FORM_INPUT_CLASS, Size::Lg, true, EXTRA_CLASS),
            "met-form-input met-lg met-form-input-error consumer-form"
        );
    }

    #[test]
    fn form_control_classes_omit_empty_optional_classes() {
        assert_eq!(form_control_classes(FORM_SELECT_CLASS, Size::Md, false, ""), "met-form-select met-md");
    }
}
