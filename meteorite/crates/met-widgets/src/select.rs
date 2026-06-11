//! Themed select wrapping `dioxus_primitives::select`.

use dioxus::prelude::*;
pub use dioxus_primitives::select::SelectGroup;
pub use dioxus_primitives::select::SelectGroupLabel;
pub use dioxus_primitives::select::SelectItemIndicator;
pub use dioxus_primitives::select::SelectList;
pub use dioxus_primitives::select::SelectOption;
pub use dioxus_primitives::select::SelectTrigger;
pub use dioxus_primitives::select::SelectValue;

#[derive(Props, Clone, PartialEq)]
pub struct SelectProps {
    /// Controlled value
    #[props(default)]
    pub value: Option<ReadSignal<Option<String>>>,
    /// Default value when uncontrolled
    #[props(default)]
    pub default_value: Option<String>,
    /// Called when selection changes
    #[props(default)]
    pub on_value_change: Callback<Option<String>>,
    /// Whether the select is disabled
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Placeholder text shown when nothing is selected
    #[props(default = ReadSignal::new(Signal::new(String::from("Select an option"))))]
    pub placeholder: ReadSignal<String>,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn Select(props: SelectProps) -> Element {
    rsx! {
        dioxus_primitives::select::Select::<String> {
            class: "met-select {props.class}",
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            disabled: props.disabled,
            {props.children}
        }
    }
}
