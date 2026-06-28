use dioxus::prelude::*;
use met_core::Size;
use met_core::Variant;

const BADGE_BASE_CLASS: &str = "met-badge";
const BADGE_ROUNDED_CLASS: &str = "met-badge-rounded";

#[derive(Props, Clone, PartialEq)]
pub struct BadgeProps {
    #[props(default)]
    pub variant: Variant,
    #[props(default)]
    pub size: Size,
    #[props(default = false)]
    pub rounded: bool,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    pub children: Element,
}

#[component]
pub fn Badge(props: BadgeProps) -> Element {
    let class = badge_classes(props.variant, props.size, props.rounded, &props.class);

    rsx! {
        span {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            {props.children}
        }
    }
}

fn badge_classes(variant: Variant, size: Size, rounded: bool, extra_class: &str) -> String {
    let variant_class = variant.class();
    let rounded_class = if rounded { BADGE_ROUNDED_CLASS } else { "" };

    join_classes(&[
        BADGE_BASE_CLASS,
        &variant_class,
        size.class(),
        rounded_class,
        extra_class,
    ])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-badge";

    #[test]
    fn badge_classes_include_variant_size_rounded_and_extra_class() {
        let classes = badge_classes(Variant::Primary, Size::Lg, true, EXTRA_CLASS);

        assert_eq!(classes, "met-badge met-primary met-lg met-badge-rounded consumer-badge");
    }

    #[test]
    fn badge_classes_omit_empty_optional_classes() {
        let classes = badge_classes(Variant::Default, Size::Md, false, "");

        assert_eq!(classes, "met-badge met-default met-md");
    }
}
