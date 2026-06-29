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
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default)]
    pub oninput: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_value_input: Option<EventHandler<String>>,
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
            "data-testid": props.testid.unwrap_or_default(),
            oninput: move |evt| {
                let value = evt.value();
                if let Some(handler) = &props.oninput {
                    handler.call(evt);
                }
                if let Some(handler) = &props.on_value_input {
                    handler.call(value);
                }
            },
        }
    }
}

fn text_input_classes(size: Size, extra_class: &str) -> String {
    join_classes(&[INPUT_BASE_CLASS, size.class(), extra_class])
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
}
