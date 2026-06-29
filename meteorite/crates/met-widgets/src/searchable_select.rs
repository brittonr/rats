//! Searchable select with dropdown filtering.

use dioxus::prelude::*;
use met_core::Size;

use crate::searchable_select_core::{filter_options, preferred_enter_selection, should_show_dropdown};

#[cfg(target_arch = "wasm32")]
const BLUR_CLOSE_DELAY_MS: u32 = 150;
const SEARCHABLE_SELECT_CLASS: &str = "met-searchable-select";
const SEARCHABLE_SELECT_INPUT_CLASS: &str = "met-searchable-select-input";
const SEARCHABLE_SELECT_DROPDOWN_CLASS: &str = "met-searchable-select-dropdown";
const SEARCHABLE_SELECT_EMPTY_CLASS: &str = "met-searchable-select-empty";
const SEARCHABLE_SELECT_OPTION_CLASS: &str = "met-searchable-select-option";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchableSelectClasses {
    pub root: String,
    pub input: String,
    pub dropdown: String,
    pub empty: String,
    pub option: String,
}

impl Default for SearchableSelectClasses {
    fn default() -> Self {
        Self {
            root: SEARCHABLE_SELECT_CLASS.to_string(),
            input: SEARCHABLE_SELECT_INPUT_CLASS.to_string(),
            dropdown: SEARCHABLE_SELECT_DROPDOWN_CLASS.to_string(),
            empty: SEARCHABLE_SELECT_EMPTY_CLASS.to_string(),
            option: SEARCHABLE_SELECT_OPTION_CLASS.to_string(),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct SearchableSelectProps {
    /// Current selected value
    pub value: String,
    /// Called when the selection changes
    pub on_change: EventHandler<String>,
    /// Available options
    pub options: Vec<String>,
    /// Placeholder text
    #[props(default = "Select…".to_string())]
    pub placeholder: String,
    /// Whether the component is disabled
    #[props(default)]
    pub disabled: bool,
    /// Size variant
    #[props(default)]
    pub size: Size,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default)]
    pub classes: SearchableSelectClasses,
}

/// Filterable dropdown select.
#[component]
pub fn SearchableSelect(props: SearchableSelectProps) -> Element {
    let mut is_open = use_signal(|| false);
    let mut search_term = use_signal(String::new);

    use_effect({
        let value = props.value.clone();
        move || {
            if !is_open() {
                search_term.set(value.clone());
            }
        }
    });

    let filtered = filter_options(&props.options, &search_term());
    let root_class = searchable_select_root_classes(props.size, &props.class, &props.classes);

    rsx! {
        div {
            class: "{root_class}",
            "data-testid": props.testid.unwrap_or_default(),
            input {
                class: "{props.classes.input}",
                r#type: "text",
                value: "{search_term}",
                placeholder: "{props.placeholder}",
                disabled: props.disabled,
                autocomplete: "off",
                onfocus: move |_| { is_open.set(true); },
                onblur: move |_| {
                    spawn(async move {
                        #[cfg(target_arch = "wasm32")]
                        {
                            gloo_timers::future::TimeoutFuture::new(BLUR_CLOSE_DELAY_MS).await;
                        }
                        is_open.set(false);
                    });
                },
                oninput: move |evt| {
                    search_term.set(evt.value());
                    is_open.set(true);
                },
                onkeydown: {
                    let filtered_for_key = filtered.clone();
                    let value_for_key = props.value.clone();
                    move |evt: KeyboardEvent| {
                        match evt.key() {
                            Key::Escape => {
                                is_open.set(false);
                                search_term.set(value_for_key.clone());
                            }
                            Key::Enter => {
                                if let Some(pick) = preferred_enter_selection(&filtered_for_key, &search_term()) {
                                    props.on_change.call(pick.clone());
                                    search_term.set(pick);
                                    is_open.set(false);
                                }
                                evt.prevent_default();
                            }
                            Key::ArrowDown => {
                                if !is_open() { is_open.set(true); }
                                evt.prevent_default();
                            }
                            _ => {}
                        }
                    }
                },
            }
            if should_show_dropdown(is_open(), props.disabled) {
                div { class: "{props.classes.dropdown}",
                    if filtered.is_empty() {
                        div { class: "{props.classes.empty}", "No options found" }
                    } else {
                        for option in filtered.iter() {
                            {
                                let opt = option.clone();
                                rsx! {
                                    div {
                                        class: "{props.classes.option}",
                                        onmousedown: move |_| {
                                            props.on_change.call(opt.clone());
                                            search_term.set(opt.clone());
                                            is_open.set(false);
                                        },
                                        {option.as_str()}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn searchable_select_root_classes(size: Size, extra_class: &str, classes: &SearchableSelectClasses) -> String {
    join_classes(&[&classes.root, size.class(), extra_class])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-select";

    #[test]
    fn root_classes_include_size_and_extra_class() {
        let classes = searchable_select_root_classes(Size::Lg, EXTRA_CLASS, &SearchableSelectClasses::default());

        assert_eq!(classes, "met-searchable-select met-lg consumer-select");
    }

    #[test]
    fn root_classes_omit_empty_extra_class() {
        let classes = searchable_select_root_classes(Size::Md, "", &SearchableSelectClasses::default());

        assert_eq!(classes, "met-searchable-select met-md");
    }

    #[test]
    fn filter_empty_term_returns_all() {
        let opts = vec!["A".into(), "B".into()];
        assert_eq!(filter_options(&opts, ""), opts);
    }

    #[test]
    fn filter_narrows_results() {
        let opts = vec!["Apple".into(), "Banana".into(), "Apricot".into()];
        let result = filter_options(&opts, "ap");
        assert_eq!(result, vec!["Apple".to_string(), "Apricot".to_string()]);
    }

    #[test]
    fn filter_no_match_returns_empty() {
        let opts = vec!["Apple".into(), "Banana".into()];
        assert!(filter_options(&opts, "xyz").is_empty());
    }
}
