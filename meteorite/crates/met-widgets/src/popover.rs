use dioxus::prelude::*;

const POPOVER_CONTAINER_CLASS: &str = "met-popover-container";
const POPOVER_CLASS: &str = "met-popover";
const POPOVER_ARROW_CLASS: &str = "met-popover-arrow";
const POPOVER_CONTENT_CLASS: &str = "met-popover-content";
const POPOVER_TRIGGER_CLASS: &str = "met-popover-trigger";

/// Wrapper for popover content (used as a marker in some components).
#[component]
pub fn PopoverContent(children: Element) -> Element {
    rsx! { {children} }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverPosition {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
    TopStart,
    TopEnd,
    BottomStart,
    BottomEnd,
}

#[derive(Props, Clone, PartialEq)]
pub struct PopoverProps {
    /// The content to display in the popover.
    pub content: Element,
    /// The trigger element.
    pub children: Element,
    /// Whether the popover is open.
    pub open: Signal<bool>,
    /// Position of the popover.
    #[props(default)]
    pub position: PopoverPosition,
    /// Whether to show an arrow pointing to the trigger.
    #[props(default = true)]
    pub arrow: bool,
    #[props(default)]
    pub class: String,
    #[props(default = POPOVER_ARROW_CLASS.to_string())]
    pub arrow_class: String,
    #[props(default = POPOVER_CONTENT_CLASS.to_string())]
    pub content_class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn Popover(props: PopoverProps) -> Element {
    let container_class = popover_container_classes(&props.class);
    let popover_class = popover_classes(props.position);

    rsx! {
        div {
            class: "{container_class}",
            "data-testid": props.testid.unwrap_or_default(),
            {props.children}
            if (props.open)() {
                div { class: "{popover_class}",
                    if props.arrow {
                        div { class: "{props.arrow_class}" }
                    }
                    div { class: "{props.content_class}", {props.content} }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct PopoverTriggerProps {
    /// The popover content.
    pub content: Element,
    /// The trigger element.
    pub children: Element,
    /// Position of the popover.
    #[props(default)]
    pub position: PopoverPosition,
    /// Whether to trigger on hover (`true`) or click (`false`).
    #[props(default = false)]
    pub hover_triggered: bool,
    #[props(default)]
    pub class: String,
    #[props(default = POPOVER_TRIGGER_CLASS.to_string())]
    pub trigger_class: String,
    #[props(default = true)]
    pub arrow: bool,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn PopoverTrigger(props: PopoverTriggerProps) -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        div {
            class: "{props.trigger_class}",
            onmouseenter: move |_| {
                if props.hover_triggered {
                    open.set(true);
                }
            },
            onmouseleave: move |_| {
                if props.hover_triggered {
                    open.set(false);
                }
            },
            onclick: move |_| {
                if !props.hover_triggered {
                    open.set(!open());
                }
            },
            Popover {
                content: props.content,
                open,
                position: props.position,
                arrow: props.arrow,
                class: props.class,
                testid: props.testid,
                {props.children}
            }
        }
    }
}

fn popover_container_classes(extra_class: &str) -> String {
    join_classes(&[POPOVER_CONTAINER_CLASS, extra_class])
}

fn popover_classes(position: PopoverPosition) -> String {
    join_classes(&[POPOVER_CLASS, popover_position_class(position)])
}

fn popover_position_class(position: PopoverPosition) -> &'static str {
    match position {
        PopoverPosition::Top => "met-popover-top",
        PopoverPosition::Bottom => "met-popover-bottom",
        PopoverPosition::Left => "met-popover-left",
        PopoverPosition::Right => "met-popover-right",
        PopoverPosition::TopStart => "met-popover-top-start",
        PopoverPosition::TopEnd => "met-popover-top-end",
        PopoverPosition::BottomStart => "met-popover-bottom-start",
        PopoverPosition::BottomEnd => "met-popover-bottom-end",
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-popover";

    #[test]
    fn popover_container_classes_append_extra_class() {
        let classes = popover_container_classes(EXTRA_CLASS);

        assert_eq!(classes, "met-popover-container consumer-popover");
    }

    #[test]
    fn popover_container_classes_omit_empty_extra_class() {
        let classes = popover_container_classes("");

        assert_eq!(classes, "met-popover-container");
    }

    #[test]
    fn popover_classes_include_position() {
        let classes = popover_classes(PopoverPosition::BottomEnd);

        assert_eq!(classes, "met-popover met-popover-bottom-end");
    }
}
