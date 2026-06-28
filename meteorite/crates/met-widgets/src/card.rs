use dioxus::prelude::*;
use met_core::Size;
use met_core::Variant;

const CARD_BASE_CLASS: &str = "met-card";
const CARD_HOVERABLE_CLASS: &str = "met-card-hoverable";

#[derive(Props, Clone, PartialEq)]
pub struct CardProps {
    #[props(default)]
    pub variant: Variant,
    /// Padding size (Sm, Md, Lg, etc.)
    #[props(default)]
    pub padding: Size,
    /// Show hover effect
    #[props(default = false)]
    pub hoverable: bool,
    #[props(default)]
    pub onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    pub children: Element,
}

#[component]
pub fn Card(props: CardProps) -> Element {
    let class = card_classes(props.variant, props.padding, props.hoverable || props.onclick.is_some(), &props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            onclick: move |e| {
                if let Some(handler) = &props.onclick {
                    handler.call(e);
                }
            },
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct CardHeaderProps {
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn CardHeader(props: CardHeaderProps) -> Element {
    rsx! {
        div { class: "met-card-header {props.class}", {props.children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct CardBodyProps {
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn CardBody(props: CardBodyProps) -> Element {
    rsx! {
        div { class: "met-card-body {props.class}", {props.children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct CardFooterProps {
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn CardFooter(props: CardFooterProps) -> Element {
    rsx! {
        div { class: "met-card-footer {props.class}", {props.children} }
    }
}

fn card_classes(variant: Variant, padding: Size, hoverable: bool, extra_class: &str) -> String {
    let variant_class = variant.class();
    let hover = if hoverable { CARD_HOVERABLE_CLASS } else { "" };
    join_classes(&[CARD_BASE_CLASS, &variant_class, padding.class(), hover, extra_class])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "legacy-card";

    #[test]
    fn card_classes_include_variant_padding_hover_and_extra_class() {
        let classes = card_classes(Variant::Primary, Size::Lg, true, EXTRA_CLASS);

        assert_eq!(classes, "met-card met-primary met-lg met-card-hoverable legacy-card");
    }

    #[test]
    fn card_classes_omit_empty_optional_classes() {
        let classes = card_classes(Variant::Default, Size::Md, false, "");

        assert_eq!(classes, "met-card met-default met-md");
    }
}
