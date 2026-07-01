use dioxus::prelude::*;

const DEFAULT_STACK_GAP: &str = "var(--met-space-sm)";
const VSTACK_CLASS: &str = "met-vstack";
const HSTACK_CLASS: &str = "met-hstack";

#[derive(Props, Clone, PartialEq)]
pub struct StackProps {
    /// Gap between items. Defaults to `var(--met-space-sm)`.
    #[props(default = DEFAULT_STACK_GAP.to_string())]
    pub gap: String,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    pub children: Element,
}

/// Vertical stack layout.
#[component]
pub fn VStack(props: StackProps) -> Element {
    let class = stack_classes(StackClassParts::new(VSTACK_CLASS, &props.class));

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            style: "gap: {props.gap};",
            {props.children}
        }
    }
}

/// Horizontal stack layout.
#[component]
pub fn HStack(props: StackProps) -> Element {
    let class = stack_classes(StackClassParts::new(HSTACK_CLASS, &props.class));

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            style: "gap: {props.gap};",
            {props.children}
        }
    }
}

struct StackClassParts<'a> {
    base_class: &'static str,
    extra_class: &'a str,
}

impl<'a> StackClassParts<'a> {
    const fn new(base_class: &'static str, extra_class: &'a str) -> Self {
        Self {
            base_class,
            extra_class,
        }
    }
}

fn stack_classes(parts: StackClassParts<'_>) -> String {
    join_classes(&[parts.base_class, parts.extra_class])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-stack";

    #[test]
    fn stack_classes_append_extra_class() {
        assert_eq!(stack_classes(StackClassParts::new(VSTACK_CLASS, EXTRA_CLASS)), "met-vstack consumer-stack");
    }

    #[test]
    fn stack_classes_omit_empty_extra_class() {
        assert_eq!(stack_classes(StackClassParts::new(HSTACK_CLASS, "")), "met-hstack");
    }
}
