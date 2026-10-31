//! Searchable select with dropdown filtering.

// r[impl listbox_model.adapters]
// r[verify listbox_model.adapters.scenario]
// r[impl listbox_model.browser_ordering]
// r[verify listbox_model.browser_ordering.scenario]

use dioxus::prelude::*;
use met_core::Size;
use ratcore::headless_components::LISTBOX_MAX_OPTION_TEXT_BYTES;
use ratcore::headless_components::LISTBOX_MAX_OPTIONS;
use ratcore::headless_components::ListboxCatalog;
use ratcore::headless_components::ListboxIntent;
use ratcore::headless_components::ListboxMessage;
use ratcore::headless_components::ListboxOption;
use ratcore::headless_components::ListboxOptionId;
use ratcore::headless_components::ListboxPolicy;
use ratcore::headless_components::ListboxState;
use ratcore::headless_components::project_listbox;
use ratcore::headless_components::reduce_listbox;

#[cfg(test)]
use crate::searchable_select_core::filter_options;
use crate::searchable_select_core::should_show_dropdown;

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

/// Filterable dropdown select backed by the shared listbox reducer.
#[component]
pub fn SearchableSelect(props: SearchableSelectProps) -> Element {
    let initial_options = props.options.clone();
    let initial_value = props.value.clone();
    let mut state = use_signal(move || listbox_state(&initial_options, &initial_value));
    let mut composing = use_signal(|| false);

    // `options` and `value` are plain props: without `use_reactive` this effect reran only when
    // `state` changed, so a parent replacing the options or the value was not applied to the
    // listbox until the next user action. Reading `state` inside still re-enforces the caller's
    // selection after the user acts.
    use_effect(use_reactive((&props.options, &props.value), move |(options, value)| {
        let selected = selected_id(&options, &value);
        let needs_sync = {
            let current = state.read();
            current.selected() != selected.as_ref()
                || current
                    .catalog()
                    .options()
                    .iter()
                    .map(|option| option.label.as_str())
                    .ne(accepted_options(&options).map(|(_, label)| label.as_str()))
        };
        if needs_sync {
            let generation = state.read().catalog().generation().saturating_add(1);
            let catalog = listbox_catalog(generation, &options);
            let _ = reduce_listbox(&mut state.write(), ListboxMessage::ReplaceCatalog { catalog, selected });
        }
    }));

    let projection = project_listbox(&state.read());
    let root_class = searchable_select_root_classes(props.size, &props.class, &props.classes);
    let input_value = if projection.control.is_open {
        projection.control.query.clone()
    } else {
        props.value.clone()
    };
    let on_change_for_key = props.on_change;
    let on_change_for_pointer = props.on_change;

    rsx! {
        div {
            class: "{root_class}",
            "data-testid": props.testid.unwrap_or_default(),
            input {
                id: "{projection.control.id}",
                class: "{props.classes.input}",
                role: "combobox",
                "aria-controls": "{projection.popup.id}",
                "aria-expanded": projection.control.is_open,
                "aria-activedescendant": projection.control.active_descendant,
                r#type: "text",
                value: "{input_value}",
                placeholder: "{props.placeholder}",
                disabled: props.disabled,
                autocomplete: "off",
                oncompositionstart: move |_| composing.set(true),
                oncompositionend: move |_| composing.set(false),
                onfocus: move |_| { let _ = reduce_listbox(&mut state.write(), ListboxMessage::Open); },
                onblur: move |_| { let _ = reduce_listbox(&mut state.write(), ListboxMessage::Close); },
                oninput: move |evt| {
                    if !composing() {
                        let _ = reduce_listbox(&mut state.write(), ListboxMessage::ReplaceQuery(evt.value()));
                    }
                },
                onkeydown: move |evt: KeyboardEvent| {
                    let message = match evt.key() {
                        Key::Escape => Some(ListboxMessage::Cancel),
                        Key::Enter => Some(ListboxMessage::Activate),
                        Key::ArrowDown => Some(ListboxMessage::Next),
                        Key::ArrowUp => Some(ListboxMessage::Previous),
                        Key::Home => Some(ListboxMessage::First),
                        Key::End => Some(ListboxMessage::Last),
                        _ => None,
                    };
                    if let Some(message) = message {
                        if let Some(label) = apply_and_take_proposal(&mut state.write(), message) {
                            on_change_for_key.call(label);
                        }
                        evt.prevent_default();
                    }
                },
            }
            if should_show_dropdown(projection.popup.is_visible, props.disabled) {
                div {
                    id: "{projection.popup.id}",
                    class: "{props.classes.dropdown}",
                    role: "listbox",
                    if projection.show_empty {
                        div { class: "{props.classes.empty}", "No options found" }
                    } else {
                        for option in projection.options {
                            {
                                let option_id = option.id.clone();
                                let option_id_attr = option.id.as_str().to_string();
                                rsx! {
                                    div {
                                        id: "{option.semantic_id}",
                                        class: "{props.classes.option}",
                                        role: "option",
                                        "aria-selected": option.is_selected,
                                        "aria-disabled": option.is_disabled,
                                        "data-listbox-option-id": "{option_id_attr}",
                                        onmousedown: move |_| {
                                            let _ = reduce_listbox(&mut state.write(), ListboxMessage::FocusOption(option_id.clone()));
                                            if let Some(label) = apply_and_take_proposal(&mut state.write(), ListboxMessage::Activate) {
                                                on_change_for_pointer.call(label);
                                            }
                                        },
                                        {option.label}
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

/// Mounted browser fixture for direct keyboard, pointer, blur, and composition evidence.
#[component]
pub fn BrowserListboxFixture() -> Element {
    let mut value = use_signal(|| "Alpha".to_string());
    let mut callback_count = use_signal(|| 0_u64);
    rsx! {
        div {
            id: "mounted-listbox-runtime-fixture",
            "data-listbox-ready": "true",
            "data-listbox-value": "{value}",
            "data-listbox-callback-count": "{callback_count}",
            SearchableSelect {
                value: value(),
                options: vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
                testid: "mounted-listbox",
                on_change: move |next: String| {
                    callback_count.with_mut(|count| *count = count.saturating_add(1));
                    value.set(next);
                },
            }
        }
    }
}

fn listbox_state(options: &[String], value: &str) -> ListboxState {
    ListboxState::new(listbox_catalog(1, options), selected_id(options, value), ListboxPolicy::default())
        .expect("generated searchable-select state is valid")
}

fn listbox_catalog(generation: u64, options: &[String]) -> ListboxCatalog {
    let options = accepted_options(options)
        .map(|(index, label)| ListboxOption {
            id: ListboxOptionId::new(format!("option-{index}")),
            label: label.clone(),
            is_disabled: false,
            is_hidden: false,
        })
        .collect();
    ListboxCatalog::new(generation, options).expect("accepted searchable-select options form a valid catalog")
}

/// The options the listbox core accepts, with their position in `options`.
///
/// An empty or oversized label, or an option past the catalog bound, would make the whole
/// catalog invalid, so such options are left out rather than failing the component.
fn accepted_options(options: &[String]) -> impl Iterator<Item = (usize, &String)> {
    options
        .iter()
        .enumerate()
        .filter(|(_, label)| !label.is_empty() && label.len() <= LISTBOX_MAX_OPTION_TEXT_BYTES)
        .take(LISTBOX_MAX_OPTIONS)
}

fn selected_id(options: &[String], value: &str) -> Option<ListboxOptionId> {
    accepted_options(options)
        .find(|(_, option)| option.as_str() == value)
        .map(|(index, _)| ListboxOptionId::new(format!("option-{index}")))
}

fn apply_and_take_proposal(state: &mut ListboxState, message: ListboxMessage) -> Option<String> {
    let transition = reduce_listbox(state, message);
    let proposed = transition.intents.into_iter().find_map(|intent| match intent {
        ListboxIntent::SelectionProposed(id) => Some(id),
        ListboxIntent::Cancelled | ListboxIntent::Closed => None,
    })?;
    state.catalog().option(&proposed).map(|option| option.label.clone())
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

    #[test]
    fn keyboard_adapter_proposes_before_controlled_commit() {
        let options = vec!["Alpha".to_string(), "Beta".to_string()];
        let mut state = listbox_state(&options, "Alpha");
        let _ = reduce_listbox(&mut state, ListboxMessage::Open);
        let _ = reduce_listbox(&mut state, ListboxMessage::Next);
        assert_eq!(apply_and_take_proposal(&mut state, ListboxMessage::Activate), Some("Beta".to_string()));
        assert_eq!(state.selected(), Some(&ListboxOptionId::new("option-0")));
        assert!(!state.is_open());
    }

    #[test]
    fn pointer_adapter_focuses_target_before_proposal() {
        let options = vec!["Alpha".to_string(), "Beta".to_string()];
        let mut state = listbox_state(&options, "Alpha");
        let _ = reduce_listbox(&mut state, ListboxMessage::Open);
        let _ = reduce_listbox(&mut state, ListboxMessage::FocusOption("option-1".into()));
        assert_eq!(apply_and_take_proposal(&mut state, ListboxMessage::Activate), Some("Beta".to_string()));
    }

    #[test]
    fn prop_catalog_sync_can_commit_the_caller_selection() {
        let options = vec!["Alpha".to_string(), "Beta".to_string()];
        let mut state = listbox_state(&options, "Alpha");
        let transition = reduce_listbox(&mut state, ListboxMessage::ReplaceCatalog {
            catalog: listbox_catalog(2, &options),
            selected: selected_id(&options, "Beta"),
        });
        assert_eq!(transition.events[0], ratcore::headless_components::ListboxEvent::CatalogReplaced);
        assert_eq!(state.selected(), Some(&ListboxOptionId::new("option-1")));
        assert_eq!(state.active(), Some(&ListboxOptionId::new("option-1")));
    }

    #[test]
    fn options_the_listbox_core_rejects_are_skipped_instead_of_panicking() {
        let mut options = vec![String::new(), "Alpha".to_string(), "x".repeat(300)];
        options.extend((0..600).map(|index| format!("Option {index}")));

        let state = listbox_state(&options, "Alpha");
        let blank = listbox_state(&options, "");

        assert_eq!(state.catalog().options().len(), 512);
        assert_eq!(state.selected(), Some(&ListboxOptionId::new("option-1")));
        assert_eq!(blank.selected(), None, "a skipped option is never selected");
    }
}
