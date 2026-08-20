use dioxus::prelude::*;
use met_core::Size;

const INPUT_BASE_CLASS: &str = "met-input";
const DEFAULT_INPUT_TYPE: &str = "text";

#[derive(Props, Clone, PartialEq)]
pub struct TextInputProps {
    pub value: String,
    #[props(default)]
    pub placeholder: String,
    #[props(default = DEFAULT_INPUT_TYPE.to_string())]
    pub input_type: String,
    #[props(default)]
    pub size: Size,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub readonly: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default)]
    pub oninput: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_value_input: Option<EventHandler<String>>,
    #[props(default)]
    pub onchange: Option<EventHandler<String>>,
    #[props(default)]
    pub onfocus: Option<EventHandler<()>>,
    #[props(default)]
    pub onblur: Option<EventHandler<()>>,
    #[props(default)]
    pub onkeypress: Option<EventHandler<KeyboardEvent>>,
}

#[component]
pub fn TextInput(props: TextInputProps) -> Element {
    let class = text_input_classes(props.size, &props.class);

    rsx! {
        input {
            r#type: "{props.input_type}",
            class: "{class}",
            value: "{props.value}",
            placeholder: "{props.placeholder}",
            disabled: props.disabled,
            readonly: props.readonly,
            required: props.required,
            "data-testid": props.testid.unwrap_or_default(),
            oninput: move |evt| {
                if input_accepts_events(props.disabled) {
                    let value = evt.value();
                    if let Some(handler) = &props.oninput {
                        handler.call(evt);
                    }
                    if let Some(handler) = &props.on_value_input {
                        handler.call(value);
                    }
                }
            },
            onchange: move |evt| {
                if input_accepts_events(props.disabled)
                    && let Some(handler) = &props.onchange
                {
                    handler.call(evt.value());
                }
            },
            onfocus: move |_| {
                if input_accepts_events(props.disabled)
                    && let Some(handler) = &props.onfocus
                {
                    handler.call(());
                }
            },
            onblur: move |_| {
                if input_accepts_events(props.disabled)
                    && let Some(handler) = &props.onblur
                {
                    handler.call(());
                }
            },
            onkeypress: move |evt| {
                if input_accepts_events(props.disabled)
                    && let Some(handler) = &props.onkeypress
                {
                    handler.call(evt);
                }
            },
        }
    }
}

fn text_input_classes(size: Size, extra_class: &str) -> String {
    join_classes(&[INPUT_BASE_CLASS, size.class(), extra_class])
}

fn input_accepts_events(disabled: bool) -> bool {
    !disabled
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-input";

    #[test]
    fn text_input_classes_include_size_and_extra_class() {
        let classes = text_input_classes(Size::Lg, EXTRA_CLASS);

        assert_eq!(classes, "met-input met-lg consumer-input");
    }

    #[test]
    fn text_input_classes_omit_empty_extra_class() {
        let classes = text_input_classes(Size::Md, "");

        assert_eq!(classes, "met-input met-md");
    }

    #[test]
    fn enabled_input_accepts_events() {
        assert!(input_accepts_events(false));
    }

    #[test]
    fn disabled_input_rejects_events() {
        assert!(!input_accepts_events(true));
    }
}
