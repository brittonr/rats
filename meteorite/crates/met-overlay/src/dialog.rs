//! Themed dialog wrapping `dioxus_primitives::dialog`.

use dioxus::prelude::*;
pub use dioxus_primitives::dialog::DialogContent;
pub use dioxus_primitives::dialog::DialogDescription;
pub use dioxus_primitives::dialog::DialogTitle;

#[derive(Props, Clone, PartialEq)]
pub struct DialogProps {
    /// Controlled open state
    pub open: ReadSignal<Option<bool>>,
    /// Default open state
    #[props(default)]
    pub default_open: bool,
    /// Called when open state changes
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Whether to trap focus (default true)
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub is_modal: ReadSignal<bool>,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn Dialog(props: DialogProps) -> Element {
    rsx! {
        dioxus_primitives::dialog::DialogRoot {
            class: "met-dialog {props.class}",
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            is_modal: props.is_modal,
            {props.children}
        }
    }
}
