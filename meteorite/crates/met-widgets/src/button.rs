use dioxus::prelude::*;
use met_core::Size;
use met_core::Variant;

const BUTTON_BASE_CLASS: &str = "met-btn";
const BUTTON_FULL_WIDTH_CLASS: &str = "met-btn-full-width";
const BUTTON_SPINNER_CLASS: &str = "met-btn-spinner";

#[derive(Props, Clone, PartialEq)]
pub struct ButtonProps {
    #[props(default)]
    pub variant: Variant,
    #[props(default)]
    pub size: Size,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub loading: bool,
    #[props(default = false)]
    pub full_width: bool,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default)]
    pub aria_label: Option<String>,
    pub onclick: Option<EventHandler<MouseEvent>>,
    pub children: Element,
}

#[component]
pub fn Button(props: ButtonProps) -> Element {
    let class = button_classes(props.variant, props.size, props.full_width, &props.class);
    let disabled = button_disabled(props.disabled, props.loading);

    rsx! {
        button {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            "aria-label": accessible_label(props.aria_label.as_deref()),
            disabled,
            onclick: move |evt| {
                if !disabled && let Some(handler) = &props.onclick {
                    handler.call(evt);
                }
            },
            if props.loading {
                span { class: BUTTON_SPINNER_CLASS }
            }
            {props.children}
        }
    }
}

fn button_classes(variant: Variant, size: Size, full_width: bool, extra_class: &str) -> String {
    let variant_class = variant.class();
    let width_class = if full_width { BUTTON_FULL_WIDTH_CLASS } else { "" };

    join_classes(&[
        BUTTON_BASE_CLASS,
        &variant_class,
        size.class(),
        width_class,
        extra_class,
    ])
}

fn button_disabled(disabled: bool, loading: bool) -> bool {
    disabled || loading
}

fn accessible_label(label: Option<&str>) -> Option<&str> {
    label.filter(|value| !value.is_empty())
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-button";

    #[test]
    fn button_classes_include_variant_size_full_width_and_extra_class() {
        let classes = button_classes(Variant::Primary, Size::Lg, true, EXTRA_CLASS);

        assert_eq!(classes, "met-btn met-primary met-lg met-btn-full-width consumer-button");
    }

    #[test]
    fn button_classes_omit_empty_optional_classes() {
        let classes = button_classes(Variant::Default, Size::Md, false, "");

        assert_eq!(classes, "met-btn met-default met-md");
    }

    #[test]
    fn button_disabled_when_disabled_or_loading() {
        assert!(button_disabled(true, false));
        assert!(button_disabled(false, true));
    }

    #[test]
    fn button_enabled_when_not_disabled_or_loading() {
        assert!(!button_disabled(false, false));
    }

    #[test]
    fn accessible_label_preserves_non_empty_value() {
        assert_eq!(accessible_label(Some("Save pipeline")), Some("Save pipeline"));
    }

    #[test]
    fn accessible_label_rejects_empty_or_absent_value() {
        assert_eq!(accessible_label(Some("")), None);
        assert_eq!(accessible_label(None), None);
    }
}
