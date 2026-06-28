use dioxus::prelude::*;
use dioxus_primitives::separator::Separator;

const DIVIDER_BASE_CLASS: &str = "met-divider";
const DIVIDER_WITH_TEXT_CLASS: &str = "met-divider-with-text";
const DIVIDER_TEXT_CLASS: &str = "met-divider-text";

/// Line style for dividers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerStyle {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

impl DividerStyle {
    fn class(&self) -> &'static str {
        match self {
            Self::Solid => "met-divider-solid",
            Self::Dashed => "met-divider-dashed",
            Self::Dotted => "met-divider-dotted",
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct DividerProps {
    /// Horizontal (default) or vertical
    #[props(default = true)]
    pub horizontal: bool,
    /// Line style
    #[props(default)]
    pub style: DividerStyle,
    /// Optional text label in the middle of the divider
    #[props(default)]
    pub text: Option<String>,
    #[props(default)]
    pub class: String,
    #[props(default = DIVIDER_TEXT_CLASS.to_string())]
    pub text_class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn Divider(props: DividerProps) -> Element {
    let class = divider_classes(props.style, &props.class);

    if let Some(text) = &props.text {
        let container_class = divider_with_text_classes(&class);

        rsx! {
            div {
                class: "{container_class}",
                "data-testid": props.testid.unwrap_or_default(),
                Separator { horizontal: props.horizontal, decorative: true }
                span { class: "{props.text_class}", {text.clone()} }
                Separator { horizontal: props.horizontal, decorative: true }
            }
        }
    } else {
        rsx! {
            Separator {
                class: "{class}",
                "data-testid": props.testid.unwrap_or_default(),
                horizontal: props.horizontal,
                decorative: true,
            }
        }
    }
}

fn divider_classes(style: DividerStyle, extra_class: &str) -> String {
    join_classes(&[DIVIDER_BASE_CLASS, style.class(), extra_class])
}

fn divider_with_text_classes(line_class: &str) -> String {
    join_classes(&[DIVIDER_WITH_TEXT_CLASS, line_class])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-divider";

    #[test]
    fn divider_classes_include_style_and_extra_class() {
        let classes = divider_classes(DividerStyle::Dashed, EXTRA_CLASS);

        assert_eq!(classes, "met-divider met-divider-dashed consumer-divider");
    }

    #[test]
    fn divider_classes_keep_solid_style_without_extra_class() {
        let classes = divider_classes(DividerStyle::Solid, "");

        assert_eq!(classes, "met-divider met-divider-solid");
    }

    #[test]
    fn divider_with_text_classes_wrap_line_class() {
        let classes = divider_with_text_classes("line-class");

        assert_eq!(classes, "met-divider-with-text line-class");
    }
}
