//! Themed tooltip wrapping `dioxus_primitives::tooltip`.

use dioxus::prelude::*;
pub use dioxus_primitives::tooltip::TooltipContent;
pub use dioxus_primitives::tooltip::TooltipTrigger;

#[derive(Props, Clone, PartialEq)]
pub struct TooltipProps {
    /// Controlled open state
    pub open: ReadSignal<Option<bool>>,
    /// Default open state when uncontrolled
    #[props(default)]
    pub default_open: bool,
    /// Called when open state changes
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Disable the tooltip
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn Tooltip(props: TooltipProps) -> Element {
    rsx! {
        dioxus_primitives::tooltip::Tooltip {
            class: "met-tooltip {props.class}",
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            disabled: props.disabled,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use met_widgets::Button;

    use super::*;

    fn open_tooltip() -> Element {
        rsx! {
            Tooltip {
                default_open: true,
                TooltipTrigger {
                    Button { aria_label: Some("Settings".to_string()), "⚙" }
                }
                TooltipContent { "Opens settings" }
            }
        }
    }

    #[test]
    fn the_trigger_is_described_by_the_tooltip_and_keeps_its_name() {
        let mut dom = VirtualDom::new(open_tooltip);
        let mutations = dom.rebuild_to_vec();
        let rendered = format!("{:?}", mutations.edits);

        assert!(rendered.contains("aria-describedby"), "{rendered}");
        assert!(rendered.contains("Settings"), "the trigger keeps its own accessible name: {rendered}");
    }
}
