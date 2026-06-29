use dioxus::prelude::*;

const TOOLTIP_BASE_CLASS: &str = "met-tooltip";
const TOOLTIP_CONTENT_CLASS: &str = "met-tooltip-content";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipPosition {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Props, Clone, PartialEq)]
pub struct TooltipProps {
    /// The content to display in the tooltip.
    pub tooltip: String,
    /// The element that triggers the tooltip.
    pub children: Element,
    /// Position of the tooltip relative to the trigger.
    #[props(default)]
    pub position: TooltipPosition,
    #[props(default)]
    pub class: String,
    #[props(default = TOOLTIP_CONTENT_CLASS.to_string())]
    pub content_class: String,
    /// Whether to show on hover (`true`) or click (`false`).
    #[props(default = true)]
    pub hover_triggered: bool,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn Tooltip(props: TooltipProps) -> Element {
    let mut show_tooltip = use_signal(|| false);
    let class = tooltip_classes(props.position, &props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            onmouseenter: move |_| {
                if props.hover_triggered {
                    show_tooltip.set(true);
                }
            },
            onmouseleave: move |_| {
                if props.hover_triggered {
                    show_tooltip.set(false);
                }
            },
            onclick: move |_| {
                if !props.hover_triggered {
                    show_tooltip.set(!show_tooltip());
                }
            },
            {props.children}
            if show_tooltip() {
                div { class: "{props.content_class}", {props.tooltip} }
            }
        }
    }
}

fn tooltip_classes(position: TooltipPosition, extra_class: &str) -> String {
    join_classes(&[TOOLTIP_BASE_CLASS, tooltip_position_class(position), extra_class])
}

fn tooltip_position_class(position: TooltipPosition) -> &'static str {
    match position {
        TooltipPosition::Top => "met-tooltip-top",
        TooltipPosition::Bottom => "met-tooltip-bottom",
        TooltipPosition::Left => "met-tooltip-left",
        TooltipPosition::Right => "met-tooltip-right",
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-tooltip";

    #[test]
    fn tooltip_classes_include_position_and_extra_class() {
        let classes = tooltip_classes(TooltipPosition::Right, EXTRA_CLASS);

        assert_eq!(classes, "met-tooltip met-tooltip-right consumer-tooltip");
    }

    #[test]
    fn tooltip_classes_omit_empty_extra_class() {
        let classes = tooltip_classes(TooltipPosition::Top, "");

        assert_eq!(classes, "met-tooltip met-tooltip-top");
    }
}
