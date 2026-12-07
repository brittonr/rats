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

#[cfg(test)]
mod tests {
    use super::*;

    fn opened_dialog() -> Element {
        rsx! {
            Dialog {
                default_open: true,
                DialogContent {
                    DialogTitle { "Confirm action" }
                    DialogDescription { "This action cannot be undone." }
                    button { "Cancel" }
                    button { "Confirm" }
                }
            }
        }
    }

    #[test]
    fn the_primitive_dialog_publishes_a_labelled_description_target() {
        let mut dom = VirtualDom::new(opened_dialog);
        dom.rebuild_in_place();
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        let mut rendered = String::new();
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut context);
            rendered.push_str(&format!("{:?}", dom.render_immediate_to_vec().edits));
        }

        assert!(rendered.contains("aria-labelledby"), "{rendered}");
        assert!(rendered.contains("aria-describedby"), "{rendered}");
        assert!(!rendered.contains("aria-describedby\", ns: None, value: None"), "{rendered}");
    }
}
