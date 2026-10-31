//! Command palette Dioxus component and event adapter.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use met_hooks::CommandDispatchResult;
use met_hooks::CommandModelTransition;
use met_hooks::use_command_model;
use ratcore::action_registry::ActionId;
use ratcore::action_registry::CommandPaletteItemProjection;
use ratcore::command_palette::CommandPaletteCandidate;
use ratcore::command_palette::CommandPaletteDiagnostic;
use ratcore::command_palette::CommandPaletteDirection;
use ratcore::command_palette::CommandPaletteMessage;
use ratcore::command_palette::CommandPaletteModel;
use ratcore::command_palette::CommandPaletteNavigationPolicy;
use ratcore::command_palette::CommandPaletteOutput;
use ratcore::command_palette::CommandPaletteTransition;
use ratcore::prompt_completion::reduce_command_palette_through_prompt;

/// A single command palette entry projected into the shared command model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteItem {
    /// Stable action identity.
    pub id: ActionId,
    /// Human-readable label.
    pub label: String,
    /// Optional shortcut hint rendered beside the label.
    pub shortcut: Option<String>,
    /// Optional icon text rendered before the label.
    pub icon: Option<String>,
    /// Optional visual grouping label.
    pub group: Option<String>,
    /// Reason this action cannot currently be selected.
    pub disabled_reason: Option<String>,
}

impl From<CommandPaletteItemProjection> for PaletteItem {
    fn from(projection: CommandPaletteItemProjection) -> Self {
        Self {
            id: projection.action_id,
            label: projection.label,
            shortcut: projection.shortcut_label,
            icon: None,
            group: Some(projection.category),
            disabled_reason: if projection.enabled {
                None
            } else {
                Some(projection.disabled_reason.unwrap_or_else(|| "action registry reports disabled".to_string()))
            },
        }
    }
}

impl PaletteItem {
    /// Creates an enabled palette item.
    #[must_use]
    pub fn new(id: impl Into<ActionId>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: None,
            icon: None,
            group: None,
            disabled_reason: None,
        }
    }

    /// Adds a shortcut hint.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Adds icon text.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Adds a group label.
    #[must_use]
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Marks the action as disabled and records why activation is unavailable.
    #[must_use]
    pub fn disabled(mut self, reason: impl Into<String>) -> Self {
        self.disabled_reason = Some(reason.into());
        self
    }

    fn candidate(&self) -> CommandPaletteCandidate {
        self.disabled_reason.as_ref().map_or_else(
            || CommandPaletteCandidate::enabled(self.id.clone(), self.label.clone()),
            |reason| CommandPaletteCandidate::disabled(self.id.clone(), self.label.clone(), reason.clone()),
        )
    }
}

/// Properties for [`CommandPalette`].
#[derive(Props, Clone, PartialEq)]
pub struct CommandPaletteProps {
    /// Whether the palette is visible.
    pub open: bool,
    /// Available commands to search through.
    pub items: Vec<PaletteItem>,
    /// Called after the shared model accepts an action selection.
    pub on_select: EventHandler<ActionId>,
    /// Called after the shared model accepts cancellation.
    pub on_close: EventHandler<()>,
    /// Placeholder text for the search input.
    #[props(default = "Type a command…".into())]
    pub placeholder: String,
    /// Extra CSS class.
    #[props(default)]
    pub class: String,
}

/// Renders a command palette bound to the shared synchronous reducer.
#[component]
pub fn CommandPalette(props: CommandPaletteProps) -> Element {
    let initial_items = props.items.clone();
    let initially_open = props.open;
    let binding = use_command_model(
        move || {
            CommandPaletteModel::build(
                project_candidates(&initial_items),
                CommandPaletteNavigationPolicy::Wrap,
                initially_open,
            )
            .model
        },
        update_command_palette,
    );

    use_effect(use_reactive((&props.items,), {
        move |(items,)| {
            let candidates = project_candidates(&items);
            if binding.state().peek().candidates() != candidates {
                let _ = binding.dispatch(CommandPaletteMessage::ReplaceCandidates(candidates));
            }
        }
    }));

    use_effect(use_reactive((&props.open,), {
        move |(open,)| {
            let model_open = binding.state().peek().is_open();
            if let Some(message) = sync_open_message(open, model_open) {
                let _ = binding.dispatch(message);
            }
        }
    }));

    if !props.open {
        return rsx! {};
    }

    let model = binding.state().read().clone();
    let rendered_rows = model
        .matches()
        .iter()
        .filter_map(|row| {
            let candidate = &model.candidates()[row.candidate_index()];
            props
                .items
                .iter()
                .find(|item| item.id == *candidate.action_id())
                .map(|item| (row.clone(), item.clone(), candidate.clone()))
        })
        .collect::<Vec<_>>();
    let has_results = !rendered_rows.is_empty();
    let class = format!("met-command-palette {}", props.class);

    rsx! {
        div {
            class: "met-command-palette-backdrop",
            onclick: {
                let on_close = props.on_close;
                move |_| {
                    execute_output(
                        binding.dispatch(CommandPaletteMessage::Cancel),
                        props.on_select,
                        on_close,
                    );
                }
            },

            div {
                class: "{class}",
                onclick: move |event: MouseEvent| event.stop_propagation(),

                input {
                    class: "met-command-palette-input",
                    r#type: "text",
                    placeholder: "{props.placeholder}",
                    autofocus: true,
                    value: "{model.query()}",
                    oninput: move |event: FormEvent| {
                        let _ = binding.dispatch(CommandPaletteMessage::ReplaceQuery(event.value()));
                    },
                    onkeydown: {
                        let on_select = props.on_select;
                        let on_close = props.on_close;
                        move |event: KeyboardEvent| {
                            if let Some(message) = message_for_key(&event.key()) {
                                execute_output(binding.dispatch(message), on_select, on_close);
                                event.prevent_default();
                            }
                        }
                    },
                }

                ul {
                    class: "met-command-palette-list",
                    role: "listbox",
                    for (row, item, candidate) in rendered_rows {
                        {
                            let item_id = candidate.action_id().clone();
                            let is_selected = model.active_action_id() == Some(candidate.action_id());
                            let is_disabled = !candidate.is_enabled();
                            let row_class = row_class(is_selected, is_disabled);
                            let label_chars = candidate.label().chars().collect::<Vec<_>>();
                            let match_set = row.positions().iter().copied().collect::<BTreeSet<_>>();
                            let on_select = props.on_select;
                            let on_close = props.on_close;
                            let icon = item.icon.clone();
                            let shortcut = item.shortcut.clone();

                            rsx! {
                                li {
                                    class: "{row_class}",
                                    role: "option",
                                    "aria-selected": if is_selected { "true" } else { "false" },
                                    "aria-disabled": if is_disabled { "true" } else { "false" },
                                    onclick: {
                                        let action_id = item_id.clone();
                                        move |_| {
                                            execute_output(
                                                binding.dispatch(activation_message(action_id.clone())),
                                                on_select,
                                                on_close,
                                            );
                                        }
                                    },
                                    onmouseenter: move |_| {
                                        let _ = binding.dispatch(hover_message(item_id.clone()));
                                    },

                                    if let Some(ref icon_text) = icon {
                                        span { class: "met-command-palette-icon", "{icon_text}" }
                                    }

                                    span {
                                        class: "met-command-palette-label",
                                        for (character_index, character) in label_chars.iter().enumerate() {
                                            if match_set.contains(&character_index) {
                                                mark { "{character}" }
                                            } else {
                                                span { "{character}" }
                                            }
                                        }
                                    }

                                    if let Some(ref shortcut_text) = shortcut {
                                        span { class: "met-command-palette-shortcut", "{shortcut_text}" }
                                    }
                                }
                            }
                        }
                    }

                    if !has_results {
                        li { class: "met-command-palette-empty", "No results" }
                    }
                }
            }
        }
    }
}

fn project_candidates(items: &[PaletteItem]) -> Vec<CommandPaletteCandidate> {
    items.iter().map(PaletteItem::candidate).collect()
}

/// Message that brings the shared model in line with the controlled `open` prop.
fn sync_open_message(open: bool, model_open: bool) -> Option<CommandPaletteMessage> {
    match (open, model_open) {
        (true, false) => Some(CommandPaletteMessage::Open),
        // The parent closed the palette itself, not through the model: close the model too,
        // or it stays open and reopening would skip `Open`, which clears the query and the
        // active row typed before.
        (false, true) => Some(CommandPaletteMessage::Cancel),
        (true, true) | (false, false) => None,
    }
}

fn update_command_palette(
    model: &CommandPaletteModel,
    message: CommandPaletteMessage,
) -> CommandModelTransition<CommandPaletteModel, CommandPaletteOutput, CommandPaletteDiagnostic> {
    let CommandPaletteTransition {
        model,
        accepted,
        output,
        diagnostics,
    } = reduce_command_palette_through_prompt(model, message);
    if accepted {
        CommandModelTransition::accepted(model, output, diagnostics)
    } else {
        CommandModelTransition::preserved(output, diagnostics)
    }
}

fn execute_output(
    result: CommandDispatchResult<CommandPaletteOutput, CommandPaletteDiagnostic>,
    on_select: EventHandler<ActionId>,
    on_close: EventHandler<()>,
) {
    match result.output {
        Some(CommandPaletteOutput::Select(action_id)) => on_select.call(action_id),
        Some(CommandPaletteOutput::Close) => on_close.call(()),
        None => {}
    }
}

fn activation_message(action_id: ActionId) -> CommandPaletteMessage {
    CommandPaletteMessage::ActivateAction(action_id)
}

fn hover_message(action_id: ActionId) -> CommandPaletteMessage {
    CommandPaletteMessage::Hover(action_id)
}

fn message_for_key(key: &Key) -> Option<CommandPaletteMessage> {
    match key {
        Key::Escape => Some(CommandPaletteMessage::Cancel),
        Key::ArrowDown => Some(CommandPaletteMessage::Move(CommandPaletteDirection::Next)),
        Key::ArrowUp => Some(CommandPaletteMessage::Move(CommandPaletteDirection::Previous)),
        Key::Enter => Some(CommandPaletteMessage::Activate),
        _ => None,
    }
}

fn row_class(selected: bool, disabled: bool) -> &'static str {
    match (selected, disabled) {
        (true, true) => "met-command-palette-item met-command-palette-item-active met-command-palette-item-disabled",
        (true, false) => "met-command-palette-item met-command-palette-item-active",
        (false, true) => "met-command-palette-item met-command-palette-item-disabled",
        (false, false) => "met-command-palette-item",
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use ratcore::command_palette::CommandPaletteDiagnosticCode;

    use super::*;

    thread_local! {
        static CALLBACK_EVENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn callback_harness() -> Element {
        let on_select = EventHandler::new(|action_id: ActionId| {
            CALLBACK_EVENTS.with(|events| {
                events.borrow_mut().push(format!("select:{action_id}"));
            });
        });
        let on_close = EventHandler::new(|()| {
            CALLBACK_EVENTS.with(|events| events.borrow_mut().push("close".to_string()));
        });
        execute_output(
            CommandDispatchResult {
                committed: true,
                output: Some(CommandPaletteOutput::Select(ActionId::new("action.open"))),
                diagnostics: Vec::new(),
            },
            on_select,
            on_close,
        );
        execute_output(
            CommandDispatchResult {
                committed: true,
                output: Some(CommandPaletteOutput::Close),
                diagnostics: Vec::new(),
            },
            on_select,
            on_close,
        );
        rsx! { span { "callbacks" } }
    }

    #[test]
    fn palette_projection_preserves_typed_identity_and_disabled_metadata() {
        let items = vec![PaletteItem::new("action.build", "Build").disabled("busy")];

        let candidates = project_candidates(&items);

        assert_eq!(candidates[0].action_id(), &ActionId::new("action.build"));
        assert_eq!(candidates[0].disabled_reason(), Some("busy"));

        let projected = PaletteItem::from(CommandPaletteItemProjection {
            action_id: ActionId::new("action.save"),
            label: "Save".to_string(),
            description: Some("Save the document".to_string()),
            category: "File".to_string(),
            shortcut_label: Some("Ctrl+S".to_string()),
            enabled: false,
            disabled_reason: Some("read only".to_string()),
        });
        assert_eq!(projected.id, ActionId::new("action.save"));
        assert_eq!(projected.shortcut.as_deref(), Some("Ctrl+S"));
        assert_eq!(projected.disabled_reason.as_deref(), Some("read only"));
    }

    #[test]
    fn dom_keys_map_to_typed_model_messages() {
        assert_eq!(message_for_key(&Key::ArrowDown), Some(CommandPaletteMessage::Move(CommandPaletteDirection::Next)));
        assert_eq!(
            message_for_key(&Key::ArrowUp),
            Some(CommandPaletteMessage::Move(CommandPaletteDirection::Previous))
        );
        assert_eq!(message_for_key(&Key::Enter), Some(CommandPaletteMessage::Activate));
        assert_eq!(message_for_key(&Key::Escape), Some(CommandPaletteMessage::Cancel));
        assert_eq!(message_for_key(&Key::Tab), None);
        assert_eq!(
            activation_message(ActionId::new("action.open")),
            CommandPaletteMessage::ActivateAction(ActionId::new("action.open"))
        );
        assert_eq!(
            hover_message(ActionId::new("action.open")),
            CommandPaletteMessage::Hover(ActionId::new("action.open"))
        );
    }

    #[test]
    fn reducer_outputs_map_to_controlled_component_callbacks() {
        CALLBACK_EVENTS.with(|events| events.borrow_mut().clear());
        let mut dom = VirtualDom::new(callback_harness);

        dom.rebuild_in_place();

        assert_eq!(CALLBACK_EVENTS.with(|events| events.borrow().clone()), vec![
            "select:action.open".to_string(),
            "close".to_string()
        ]);
    }

    #[test]
    fn adapter_preserves_rejected_model_and_returns_typed_diagnostic() {
        let original = CommandPaletteModel::build(
            project_candidates(&[PaletteItem::new("action.build", "Build").disabled("busy")]),
            CommandPaletteNavigationPolicy::Wrap,
            true,
        )
        .model;

        let transition = update_command_palette(&original, CommandPaletteMessage::Activate);

        assert!(transition.next_model().is_none());
        assert_eq!(transition.diagnostics()[0].code, CommandPaletteDiagnosticCode::DisabledAction);
        assert_eq!(original.selected_action_id(), None);
    }

    #[test]
    fn adapter_handles_stale_pointer_cancel_and_changing_candidates() {
        let original = CommandPaletteModel::build(
            project_candidates(&[
                PaletteItem::new("action.open", "Open file"),
                PaletteItem::new("action.settings", "Settings"),
            ]),
            CommandPaletteNavigationPolicy::Wrap,
            true,
        )
        .model;
        let stale = update_command_palette(&original, hover_message(ActionId::new("action.missing")));
        assert!(stale.next_model().is_none());
        assert_eq!(stale.diagnostics()[0].code, CommandPaletteDiagnosticCode::UnknownAction);

        let active_settings = update_command_palette(&original, hover_message(ActionId::new("action.settings")))
            .into_next_model()
            .expect("hover accepted");
        let changed = update_command_palette(
            &active_settings,
            CommandPaletteMessage::ReplaceCandidates(project_candidates(&[PaletteItem::new(
                "action.new",
                "New action",
            )])),
        )
        .into_next_model()
        .expect("candidate replacement accepted");
        assert_eq!(changed.active_action_id(), Some(&ActionId::new("action.new")));

        let cancelled = update_command_palette(&changed, CommandPaletteMessage::Cancel);
        assert_eq!(cancelled.output(), Some(&CommandPaletteOutput::Close));
        assert!(cancelled.next_model().expect("cancel accepted").is_cancelled());
    }

    #[test]
    fn adapter_accepts_query_and_selection_through_shared_reducer() {
        let original = CommandPaletteModel::build(
            project_candidates(&[
                PaletteItem::new("action.open", "Open file"),
                PaletteItem::new("action.settings", "Settings"),
            ]),
            CommandPaletteNavigationPolicy::Wrap,
            true,
        )
        .model;
        let queried = update_command_palette(&original, CommandPaletteMessage::ReplaceQuery("set".to_string()))
            .into_next_model()
            .expect("query accepted");
        let selected = update_command_palette(&queried, CommandPaletteMessage::Activate);

        assert_eq!(selected.output(), Some(&CommandPaletteOutput::Select(ActionId::new("action.settings"))));
    }

    /// Applies what the open effect would dispatch for the controlled `open` prop.
    fn follow_open_prop(model: CommandPaletteModel, open: bool) -> CommandPaletteModel {
        match sync_open_message(open, model.is_open()) {
            Some(message) => update_command_palette(&model, message).into_next_model().expect("sync accepted"),
            None => model,
        }
    }

    #[test]
    fn reopening_after_the_parent_closed_the_palette_starts_empty() {
        let typed = update_command_palette(
            &CommandPaletteModel::build(
                project_candidates(&[
                    PaletteItem::new("action.open", "Open file"),
                    PaletteItem::new("action.settings", "Settings"),
                ]),
                CommandPaletteNavigationPolicy::Wrap,
                true,
            )
            .model,
            CommandPaletteMessage::ReplaceQuery("set".to_string()),
        )
        .into_next_model()
        .expect("query accepted");
        assert_eq!(typed.query(), "set");

        // The parent closes the palette without going through the model, then opens it again.
        let closed = follow_open_prop(typed, false);
        assert!(!closed.is_open());
        let reopened = follow_open_prop(closed, true);

        assert!(reopened.is_open());
        assert_eq!(reopened.query(), "");
    }

    #[test]
    fn the_open_prop_leaves_a_model_that_already_agrees_untouched() {
        let open =
            CommandPaletteModel::build(project_candidates(&[]), CommandPaletteNavigationPolicy::Wrap, true).model;

        assert_eq!(sync_open_message(true, open.is_open()), None);
        assert_eq!(sync_open_message(false, false), None);
    }
}
