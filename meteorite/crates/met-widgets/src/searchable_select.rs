//! Searchable select with dropdown filtering.

// r[impl listbox_model.adapters]
// r[verify listbox_model.adapters.scenario]
// r[impl listbox_model.browser_ordering]
// r[verify listbox_model.browser_ordering.scenario]

use std::rc::Rc;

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
///
/// The component is controlled: `options` and `value` are props. The only local
/// state is the open flag, the query, and the active row while the popup is open;
/// the reducer state is rebuilt from the props on every render.
#[component]
pub fn SearchableSelect(props: SearchableSelectProps) -> Element {
    let interaction = use_signal(Interaction::default);
    let mut composing = use_signal(|| false);
    let options = Rc::new(props.options.clone());
    let value = props.value.clone();
    let projection = project_listbox(&project_state(&options, &value, &interaction.read()));
    let root_class = searchable_select_root_classes(props.size, &props.class, &props.classes);
    let input_value = if projection.control.is_open {
        projection.control.query.clone()
    } else {
        value.clone()
    };
    let on_change = props.on_change;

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
                "aria-autocomplete": "list",
                "aria-haspopup": "listbox",
                r#type: "text",
                value: "{input_value}",
                placeholder: "{props.placeholder}",
                disabled: props.disabled,
                autocomplete: "off",
                oncompositionstart: move |_| composing.set(true),
                oncompositionend: move |_| composing.set(false),
                onfocus: {
                    let options = options.clone();
                    let value = value.clone();
                    move |_| apply(&options, &value, interaction, [ListboxMessage::Open], on_change)
                },
                onblur: {
                    let options = options.clone();
                    let value = value.clone();
                    move |_| apply(&options, &value, interaction, [ListboxMessage::Close], on_change)
                },
                oninput: {
                    let options = options.clone();
                    let value = value.clone();
                    move |evt| {
                        if !composing() {
                            apply(
                                &options,
                                &value,
                                interaction,
                                [ListboxMessage::ReplaceQuery(evt.value())],
                                on_change,
                            );
                        }
                    }
                },
                onkeydown: {
                    let options = options.clone();
                    let value = value.clone();
                    move |evt: KeyboardEvent| {
                        let message = combobox_key_message(&evt.key());
                        if let Some(message) = message {
                            apply(&options, &value, interaction, [message], on_change);
                            evt.prevent_default();
                        }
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
                                let row_options = options.clone();
                                let row_value = value.clone();
                                rsx! {
                                    div {
                                        id: "{option.semantic_id}",
                                        class: "{props.classes.option}",
                                        role: "option",
                                        "aria-selected": option.is_selected,
                                        "aria-disabled": option.is_disabled,
                                        "data-listbox-option-id": "{option_id_attr}",
                                        onmousedown: move |_| {
                                            apply(
                                                &row_options,
                                                &row_value,
                                                interaction,
                                                [ListboxMessage::FocusOption(option_id.clone()), ListboxMessage::Activate],
                                                on_change,
                                            );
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

/// Maps one key to a listbox message.
///
/// Home and End are deliberately absent: the input is editable, so those keys
/// keep moving the text caret instead of the active option.
fn combobox_key_message(key: &Key) -> Option<ListboxMessage> {
    match key {
        Key::Escape => Some(ListboxMessage::Cancel),
        Key::Enter => Some(ListboxMessage::Activate),
        Key::ArrowDown => Some(ListboxMessage::Next),
        Key::ArrowUp => Some(ListboxMessage::Previous),
        _ => None,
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

/// Local interaction state the parent does not own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Interaction {
    is_open: bool,
    query: String,
    active: Option<ListboxOptionId>,
}

impl Interaction {
    fn from_state(state: &ListboxState) -> Self {
        Self {
            is_open: state.is_open(),
            query: state.query().to_string(),
            active: state.active().cloned(),
        }
    }
}

/// Rebuilds the reducer state from the controlled props and the local interaction.
fn project_state(options: &[String], value: &str, interaction: &Interaction) -> ListboxState {
    let mut state = listbox_state(options, value);
    if interaction.is_open {
        let _ = reduce_listbox(&mut state, ListboxMessage::Open);
        if !interaction.query.is_empty() {
            let _ = reduce_listbox(&mut state, ListboxMessage::ReplaceQuery(interaction.query.clone()));
        }
        if let Some(active) = &interaction.active {
            let _ = reduce_listbox(&mut state, ListboxMessage::FocusOption(active.clone()));
        }
    }
    state
}

/// Applies messages against the props-derived state and returns the next
/// interaction plus any proposed label.
fn reduce_interaction(
    options: &[String],
    value: &str,
    interaction: &Interaction,
    messages: impl IntoIterator<Item = ListboxMessage>,
) -> (Interaction, Option<String>) {
    let mut state = project_state(options, value, interaction);
    let mut proposal = None;
    for message in messages {
        let transition = reduce_listbox(&mut state, message);
        if proposal.is_none() {
            proposal = transition.intents.into_iter().find_map(|intent| match intent {
                ListboxIntent::SelectionProposed(id) => state.catalog().option(&id).map(|option| option.label.clone()),
                ListboxIntent::Cancelled | ListboxIntent::Closed => None,
            });
        }
    }
    (Interaction::from_state(&state), proposal)
}

/// Stores the interaction a message produced and reports any proposed label.
fn apply(
    options: &[String],
    value: &str,
    mut interaction: Signal<Interaction>,
    messages: impl IntoIterator<Item = ListboxMessage>,
    on_change: EventHandler<String>,
) {
    let (next, proposal) = reduce_interaction(options, value, &interaction.peek(), messages);
    interaction.set(next);
    if let Some(label) = proposal {
        on_change.call(label);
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
    fn home_and_end_keep_the_caret_while_arrows_move_the_active_option() {
        assert_eq!(combobox_key_message(&Key::Home), None);
        assert_eq!(combobox_key_message(&Key::End), None);
        assert_eq!(combobox_key_message(&Key::ArrowDown), Some(ListboxMessage::Next));
        assert_eq!(combobox_key_message(&Key::ArrowUp), Some(ListboxMessage::Previous));
        assert_eq!(combobox_key_message(&Key::Enter), Some(ListboxMessage::Activate));
        assert_eq!(combobox_key_message(&Key::Escape), Some(ListboxMessage::Cancel));
    }

    #[test]
    fn root_classes_omit_empty_extra_class() {
        let classes = searchable_select_root_classes(Size::Md, "", &SearchableSelectClasses::default());

        assert_eq!(classes, "met-searchable-select met-md");
    }

    #[test]
    fn the_select_mounts_without_queued_work() {
        fn harness() -> Element {
            rsx! { SearchableSelect {
                value: "Alpha".to_string(),
                options: vec!["Alpha".to_string(), "Beta".to_string()],
                on_change: move |_: String| {},
            } }
        }

        let mut dom = VirtualDom::new(harness);
        let edits = format!("{:?}", dom.rebuild_to_vec().edits);
        assert!(edits.contains("met-searchable-select"), "the select did not render: {edits}");

        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let idle = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
        assert!(idle.is_pending(), "the select still has work queued after mounting");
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
        let (opened, _) = reduce_interaction(&options, "Alpha", &Interaction::default(), [ListboxMessage::Open]);
        let (moved, _) = reduce_interaction(&options, "Alpha", &opened, [ListboxMessage::Next]);
        let (closed, proposal) = reduce_interaction(&options, "Alpha", &moved, [ListboxMessage::Activate]);

        assert_eq!(proposal, Some("Beta".to_string()));
        assert!(!closed.is_open);
        assert_eq!(
            project_state(&options, "Alpha", &closed).selected(),
            Some(&ListboxOptionId::new("option-0")),
            "the caller's value still owns the selection"
        );
        assert!(
            !project_state(&options, "Beta", &closed).is_open(),
            "a closed interaction must stay closed when rebuilt from the committed props"
        );
    }

    #[test]
    fn pointer_adapter_focuses_target_before_proposal() {
        let options = vec!["Alpha".to_string(), "Beta".to_string()];
        let (opened, _) = reduce_interaction(&options, "Alpha", &Interaction::default(), [ListboxMessage::Open]);
        let (_, proposal) = reduce_interaction(&options, "Alpha", &opened, [
            ListboxMessage::FocusOption("option-1".into()),
            ListboxMessage::Activate,
        ]);

        assert_eq!(proposal, Some("Beta".to_string()));
    }

    #[test]
    fn the_props_decide_the_selected_identity() {
        let options = vec!["Alpha".to_string(), "Beta".to_string()];

        let alpha = project_state(&options, "Alpha", &Interaction::default());
        let beta = project_state(&options, "Beta", &Interaction::default());

        assert_eq!(alpha.selected(), Some(&ListboxOptionId::new("option-0")));
        assert_eq!(beta.selected(), Some(&ListboxOptionId::new("option-1")));
        assert_eq!(beta.active(), Some(&ListboxOptionId::new("option-1")));
    }

    #[test]
    fn the_projection_matches_the_incremental_reduction() {
        let options = vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()];
        let mut reduced = listbox_state(&options, "Alpha");
        for message in [
            ListboxMessage::Open,
            ListboxMessage::ReplaceQuery("a".to_string()),
            ListboxMessage::Next,
        ] {
            let _ = reduce_listbox(&mut reduced, message);
        }

        let derived = project_state(&options, "Alpha", &Interaction::from_state(&reduced));

        assert_eq!(derived, reduced, "the props-derived projection must rebuild the reduced state");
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
