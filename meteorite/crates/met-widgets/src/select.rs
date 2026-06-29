//! Themed select wrapping `dioxus_primitives::select`.

use dioxus::prelude::*;
pub use dioxus_primitives::select::SelectGroup;
pub use dioxus_primitives::select::SelectGroupLabel;
pub use dioxus_primitives::select::SelectItemIndicator;
pub use dioxus_primitives::select::SelectList;
pub use dioxus_primitives::select::SelectOption;
pub use dioxus_primitives::select::SelectTrigger;
pub use dioxus_primitives::select::SelectValue;

const SELECT_BASE_CLASS: &str = "met-select";
const NATIVE_SELECT_BASE_CLASS: &str = "met-native-select";
const DEFAULT_PLACEHOLDER: &str = "Select an option";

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
    #[props(default = ReadSignal::new(Signal::new(String::from(DEFAULT_PLACEHOLDER))))]
    pub placeholder: ReadSignal<String>,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn Select(props: SelectProps) -> Element {
    let value = use_memo(move || controlled_select_value(props.value));
    let class = select_classes(&props.class);

    rsx! {
        dioxus_primitives::select::Select::<String> {
            class,
            value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            disabled: props.disabled,
            placeholder: props.placeholder,
            {props.children}
        }
    }
}

/// Simple native HTML select for consumers that need plain `<select>` markup.
#[derive(Props, Clone, PartialEq)]
pub struct NativeSelectProps {
    pub value: String,
    pub options: Vec<String>,
    #[props(default = DEFAULT_PLACEHOLDER.to_string())]
    pub placeholder: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default)]
    pub on_change: Option<EventHandler<String>>,
}

#[component]
pub fn NativeSelect(props: NativeSelectProps) -> Element {
    let class = native_select_classes(&props.class);
    let show_placeholder = should_show_placeholder(&props.value);

    rsx! {
        select {
            value: "{props.value}",
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            disabled: props.disabled,
            onchange: move |evt| {
                if let Some(handler) = &props.on_change {
                    handler.call(evt.value());
                }
            },
            if show_placeholder {
                option {
                    value: "",
                    disabled: true,
                    selected: true,
                    "{props.placeholder}"
                }
            }
            for option in props.options {
                option {
                    value: "{option}",
                    selected: option_selected(&props.value, &option),
                    "{option}"
                }
            }
        }
    }
}

fn controlled_select_value(value: Option<ReadSignal<Option<String>>>) -> Option<Option<String>> {
    controlled_select_value_from_snapshot(value.map(|signal| signal()))
}

fn controlled_select_value_from_snapshot(value: Option<Option<String>>) -> Option<Option<String>> {
    value
}

fn select_classes(extra_class: &str) -> String {
    join_classes(&[SELECT_BASE_CLASS, extra_class])
}

fn native_select_classes(extra_class: &str) -> String {
    join_classes(&[NATIVE_SELECT_BASE_CLASS, extra_class])
}

fn should_show_placeholder(value: &str) -> bool {
    value.is_empty()
}

fn option_selected(value: &str, option: &str) -> bool {
    value == option
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SELECTED_VALUE: &str = "apple";
    const OTHER_VALUE: &str = "orange";
    const EXTRA_CLASS: &str = "consumer-select";

    #[test]
    fn controlled_select_value_preserves_selected_snapshot() {
        let value = controlled_select_value_from_snapshot(Some(Some(SELECTED_VALUE.to_string())));

        assert_eq!(value, Some(Some(SELECTED_VALUE.to_string())));
    }

    #[test]
    fn controlled_select_value_preserves_absent_control() {
        let value = controlled_select_value_from_snapshot(None);

        assert_eq!(value, None);
    }

    #[test]
    fn select_classes_include_extra_class() {
        let classes = select_classes(EXTRA_CLASS);

        assert_eq!(classes, "met-select consumer-select");
    }

    #[test]
    fn native_select_classes_omit_empty_extra_class() {
        let classes = native_select_classes("");

        assert_eq!(classes, "met-native-select");
    }

    #[test]
    fn placeholder_is_shown_only_for_empty_value() {
        assert!(should_show_placeholder(""));
        assert!(!should_show_placeholder(SELECTED_VALUE));
    }

    #[test]
    fn option_selection_matches_current_value() {
        assert!(option_selected(SELECTED_VALUE, SELECTED_VALUE));
        assert!(!option_selected(SELECTED_VALUE, OTHER_VALUE));
    }
}
