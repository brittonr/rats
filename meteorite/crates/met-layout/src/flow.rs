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
    let class = stack_classes(VSTACK_CLASS, &props.class);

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
    let class = stack_classes(HSTACK_CLASS, &props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            style: "gap: {props.gap};",
            {props.children}
        }
    }
}

fn stack_classes(base_class: &'static str, extra_class: &str) -> String {
    join_classes(&[base_class, extra_class])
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
        assert_eq!(stack_classes(VSTACK_CLASS, EXTRA_CLASS), "met-vstack consumer-stack");
    }

    #[test]
    fn stack_classes_omit_empty_extra_class() {
        assert_eq!(stack_classes(HSTACK_CLASS, ""), "met-hstack");
    }
}
