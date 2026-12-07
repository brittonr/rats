//! Command palette Dioxus component and event adapter.

use std::collections::BTreeSet;
use std::rc::Rc;

use dioxus::prelude::*;
use met_hooks::CommandModelTransition;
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
    /// Catalog-derived winning shortcut labels rendered beside the label.
    pub shortcuts: Vec<String>,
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
            shortcuts: projection
                .bindings
                .iter()
                .filter(|binding| {
                    binding.state == ratcore::action_registry::BindingInspectionState::Winner
                })
                .map(|binding| binding.sequence_label.clone())
                .collect(),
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
            shortcuts: Vec::new(),
            icon: None,
            group: None,
            disabled_reason: None,
        }
    }

    /// Adds a shortcut hint.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcuts.push(shortcut.into());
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
    /// Whether the palette is visible; the parent owns this and closing unmounts
    /// the surface.
    pub open: bool,
    /// Available commands to search through, rendered exactly as supplied.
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
///
/// The component is controlled: `open` and `items` are props. Closing unmounts
/// the surface, so the next open starts with an empty query and no active row.
#[component]
pub fn CommandPalette(props: CommandPaletteProps) -> Element {
    if !props.open {
        return rsx! {};
    }

    rsx! {
        CommandPaletteSurface {
            items: props.items,
            on_select: props.on_select,
            on_close: props.on_close,
            placeholder: props.placeholder,
            class: props.class,
        }
    }
}

/// Properties for the mounted palette surface.
#[derive(Props, Clone, PartialEq)]
struct PaletteSurfaceProps {
    items: Vec<PaletteItem>,
    on_select: EventHandler<ActionId>,
    on_close: EventHandler<()>,
    placeholder: String,
    class: String,
}

/// Interaction state the parent does not own: the query and the active row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Interaction {
    query: String,
    active: Option<ActionId>,
}

impl Interaction {
    fn from_model(model: &CommandPaletteModel) -> Self {
        Self {
            query: model.query().to_string(),
            active: model.active_action_id().cloned(),
        }
    }
}

#[component]
fn CommandPaletteSurface(props: PaletteSurfaceProps) -> Element {
    let interaction = use_signal(Interaction::default);
    // `autofocus` only runs on initial document load, and this surface mounts
    // whenever the palette opens. Focus the query input so typing, the arrow
    // keys, Enter and Escape reach it.
    #[cfg(target_arch = "wasm32")]
    use_effect(|| {
        let _ = dioxus::document::eval("document.querySelector('.met-command-palette-input')?.focus();");
    });
    let items = Rc::new(props.items.clone());
    let current = interaction.read().clone();
    let model = project_model(&items, &current);
    let rendered_rows = model
        .matches()
        .iter()
        .filter_map(|row| {
            let candidate = &model.candidates()[row.candidate_index()];
            items
                .iter()
                .find(|item| item.id == *candidate.action_id())
                .map(|item| (row.clone(), item.clone(), candidate.clone()))
        })
        .collect::<Vec<_>>();
    let has_results = !rendered_rows.is_empty();
    let class = format!("met-command-palette {}", props.class);
    let query = model.query().to_string();
    let on_select = props.on_select;
    let on_close = props.on_close;
    let placeholder = props.placeholder.clone();

    rsx! {
        div {
            class: "met-command-palette-backdrop",
            onclick: {
                let items = items.clone();
                move |_| {
                    apply(&items, interaction, CommandPaletteMessage::Cancel, on_select, on_close);
                }
            },

            div {
                class: "{class}",
                onclick: move |event: MouseEvent| event.stop_propagation(),

                input {
                    class: "met-command-palette-input",
                    r#type: "text",
                    placeholder: "{placeholder}",
                    autofocus: true,
                    value: "{query}",
                    oninput: {
                        let items = items.clone();
                        move |event: FormEvent| {
                            apply(
                                &items,
                                interaction,
                                CommandPaletteMessage::ReplaceQuery(event.value()),
                                on_select,
                                on_close,
                            );
                        }
                    },
                    onkeydown: {
                        let items = items.clone();
                        move |event: KeyboardEvent| {
                            if let Some(message) = message_for_key(&event.key()) {
                                apply(&items, interaction, message, on_select, on_close);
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
                            let icon = item.icon.clone();
                            let shortcuts = item.shortcuts.clone();
                            let row_items = items.clone();

                            rsx! {
                                li {
                                    class: "{row_class}",
                                    role: "option",
                                    "data-command-id": "{item_id}",
                                    "aria-selected": if is_selected { "true" } else { "false" },
                                    "aria-disabled": if is_disabled { "true" } else { "false" },
                                    onclick: {
                                        let action_id = item_id.clone();
                                        let row_items = row_items.clone();
                                        move |_| {
                                            apply(
                                                &row_items,
                                                interaction,
                                                activation_message(action_id.clone()),
                                                on_select,
                                                on_close,
                                            );
                                        }
                                    },
                                    onmouseenter: {
                                        let row_items = row_items.clone();
                                        move |_| {
                                            let (next, output) = reduce_interaction(
                                                &row_items,
                                                &interaction.peek(),
                                                hover_message(item_id.clone()),
                                            );
                                            if let Some(next) = next {
                                                let mut interaction = interaction;
                                                interaction.set(next);
                                            }
                                            execute_output(output, on_select, on_close);
                                        }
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

                                    for shortcut_text in shortcuts {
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

/// Rebuilds the reducer model from the controlled items and the local query.
///
/// The candidate list and the open flag come from props; only the query and the
/// active row survive from the previous interaction.
fn project_model(items: &[PaletteItem], interaction: &Interaction) -> CommandPaletteModel {
    let mut model =
        CommandPaletteModel::build(project_candidates(items), CommandPaletteNavigationPolicy::Wrap, true).model;
    if !interaction.query.is_empty()
        && let Some(next) =
            update_command_palette(&model, CommandPaletteMessage::ReplaceQuery(interaction.query.clone())).next_model()
    {
        model = next.clone();
    }
    if let Some(active) = &interaction.active
        && let Some(next) = update_command_palette(&model, CommandPaletteMessage::Hover(active.clone())).next_model()
    {
        model = next.clone();
    }
    model
}

/// Applies one message against the props-derived model.
fn reduce_interaction(
    items: &[PaletteItem],
    interaction: &Interaction,
    message: CommandPaletteMessage,
) -> (Option<Interaction>, Option<CommandPaletteOutput>) {
    let transition = update_command_palette(&project_model(items, interaction), message);
    let next = transition.next_model().map(Interaction::from_model);
    (next, transition.output().cloned())
}

/// Stores the interaction a message produced and runs its output.
fn apply(
    items: &[PaletteItem],
    mut interaction: Signal<Interaction>,
    message: CommandPaletteMessage,
    on_select: EventHandler<ActionId>,
    on_close: EventHandler<()>,
) {
    let (next, output) = reduce_interaction(items, &interaction.peek(), message);
    if let Some(next) = next {
        interaction.set(next);
    }
    execute_output(output, on_select, on_close);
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

fn execute_output(output: Option<CommandPaletteOutput>, on_select: EventHandler<ActionId>, on_close: EventHandler<()>) {
    match output {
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
        execute_output(Some(CommandPaletteOutput::Select(ActionId::new("action.open"))), on_select, on_close);
        execute_output(Some(CommandPaletteOutput::Close), on_select, on_close);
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
            bindings: vec![ratcore::action_registry::BindingInspection {
                binding_id: ratcore::action_registry::ActionBindingId::new("binding.save"),
                action_id: ActionId::new("action.save"),
                sequence: ratcore::action_registry::parse_key_sequence("Ctrl+S")
                    .expect("save sequence"),
                sequence_label: "Ctrl+S".to_string(),
                layer_id: ratcore::action_registry::BindingLayerId::new("application.defaults"),
                source: ratcore::action_registry::ActionBindingSource::new(
                    "test",
                    ratcore::action_registry::ActionBindingSourceKind::Default,
                ),
                state: ratcore::action_registry::BindingInspectionState::Winner,
                reason: None,
                renderer_support: ratcore::action_registry::RendererBindingSupport {
                    supported: true,
                    reasons: Vec::new(),
                },
            }],
            enabled: false,
            disabled_reason: Some("read only".to_string()),
        });
        assert_eq!(projected.id, ActionId::new("action.save"));
        assert_eq!(projected.shortcuts, vec!["Ctrl+S".to_string()]);
        assert_eq!(projected.disabled_reason.as_deref(), Some("read only"));
    }

    #[test]
    fn shadowed_binding_is_not_displayed_as_active_in_the_palette() {
        use ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID;
        use ratcore::action_registry::ActionDescriptor;
        use ratcore::action_registry::ActionSource;
        use ratcore::action_registry::ActiveBindingLayer;
        use ratcore::action_registry::BindingCatalogBuilder;
        use ratcore::action_registry::BindingInspectionState;
        use ratcore::action_registry::RendererKeyCapabilities;
        use ratcore::action_registry::USER_BINDING_LAYER_ID;
        use ratcore::action_registry::accept_binding_catalog;
        use ratcore::action_registry::build_registry;
        use ratcore::action_registry::project_binding_command_views;
        use ratcore::action_registry::project_command_palette_items;

        let registry =
            build_registry(vec![ActionDescriptor::new("file.save", "Save", ActionSource::new("test"))]).snapshot;
        let candidate = BindingCatalogBuilder::application_defaults(1)
            .bind(APPLICATION_DEFAULT_LAYER_ID, "file.save", "Ctrl+s")
            .expect("default binding")
            .with_user_layer()
            .bind(USER_BINDING_LAYER_ID, "file.save", "Ctrl+s")
            .expect("user binding")
            .candidate();
        let build = accept_binding_catalog(candidate, &registry, None);
        assert!(build.diagnostics.is_empty(), "{:?}", build.diagnostics);
        let catalog = build.snapshot.expect("accepted catalog");
        let active = catalog
            .activate(
                1,
                vec![
                    ActiveBindingLayer::new(APPLICATION_DEFAULT_LAYER_ID, 1),
                    ActiveBindingLayer::new(USER_BINDING_LAYER_ID, 1),
                ],
            )
            .expect("active layers");

        let views = project_binding_command_views(&catalog, &registry, &active, &RendererKeyCapabilities::meteorite());
        let items = project_command_palette_items(&views);
        let item = PaletteItem::from(items[0].clone());
        assert_eq!(item.shortcuts, vec!["Ctrl+s".to_string()]);
        assert_eq!(item.shortcuts.len(), 1, "the shadowed binding is not active");

        let shadowed = views.palette[0]
            .bindings
            .iter()
            .filter(|binding| binding.state == BindingInspectionState::Shadowed)
            .collect::<Vec<_>>();
        assert_eq!(shadowed.len(), 1);
        assert!(
            shadowed[0].reason.as_deref().is_some_and(|reason| reason.contains("shadowed")),
            "{:?}",
            shadowed[0].reason
        );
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

        assert_eq!(
            CALLBACK_EVENTS.with(|events| events.borrow().clone()),
            vec!["select:action.open".to_string(), "close".to_string()]
        );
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

    #[test]
    fn the_derived_model_matches_the_incremental_reduction() {
        let items = vec![
            PaletteItem::new("action.open", "Open file"),
            PaletteItem::new("action.settings", "Settings"),
            PaletteItem::new("action.save", "Save file"),
        ];
        let mut reduced =
            CommandPaletteModel::build(project_candidates(&items), CommandPaletteNavigationPolicy::Wrap, true).model;
        reduced = update_command_palette(&reduced, CommandPaletteMessage::ReplaceQuery("s".to_string()))
            .into_next_model()
            .expect("query accepted");
        reduced = update_command_palette(&reduced, CommandPaletteMessage::Move(CommandPaletteDirection::Next))
            .into_next_model()
            .expect("move accepted");

        let derived = project_model(
            &items,
            &Interaction {
                query: reduced.query().to_string(),
                active: reduced.active_action_id().cloned(),
            },
        );

        assert_eq!(derived, reduced, "the props-derived projection must rebuild the reduced model");
    }

    thread_local! {
        static ITEMS_SIGNAL: RefCell<Option<Signal<Vec<PaletteItem>>>> = const { RefCell::new(None) };
        static OPEN_SIGNAL: RefCell<Option<Signal<bool>>> = const { RefCell::new(None) };
    }

    fn items_harness() -> Element {
        let items = use_signal(|| vec![PaletteItem::new("action.open", "Open file")]);
        ITEMS_SIGNAL.with(|slot| *slot.borrow_mut() = Some(items));
        let on_select = EventHandler::new(|_: ActionId| {});
        let on_close = EventHandler::new(|()| {});
        rsx! { CommandPalette { open: true, items: items(), on_select, on_close } }
    }

    #[test]
    fn a_parent_items_change_reaches_the_palette_without_running_effects() {
        let mut dom = VirtualDom::new(items_harness);
        dom.rebuild_in_place();
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            let _ = dom.render_immediate_to_vec();
        }
        let mut items = ITEMS_SIGNAL.with(|slot| slot.borrow().expect("harness rendered"));

        dom.in_scope(ScopeId::APP, || {
            items.set(vec![
                PaletteItem::new("action.open", "Open file"),
                PaletteItem::new("action.settings", "Settings"),
            ]);
        });
        // No effect polling: a controlled palette must render the new items now.
        let edits = format!("{:?}", dom.render_immediate_to_vec().edits);

        assert!(edits.contains("action.settings"), "the parent's items did not reach the palette: {edits}");
    }

    #[test]
    fn the_open_prop_leaves_a_model_that_already_agrees_untouched() {
        let items = vec![PaletteItem::new("action.open", "Open file")];
        let fresh =
            CommandPaletteModel::build(project_candidates(&items), CommandPaletteNavigationPolicy::Wrap, true).model;

        // A freshly mounted surface projects exactly the build, so reopening after
        // the unmount starts empty without any reconciliation step.
        assert_eq!(project_model(&items, &Interaction::default()), fresh);
    }

    fn open_harness() -> Element {
        let open = use_signal(|| true);
        OPEN_SIGNAL.with(|slot| *slot.borrow_mut() = Some(open));
        let on_select = EventHandler::new(|_: ActionId| {});
        let on_close = EventHandler::new(|()| {});
        rsx! { CommandPalette { open: open(), items: vec![PaletteItem::new("action.open", "Open file")], on_select, on_close } }
    }

    #[test]
    fn the_open_prop_mounts_and_unmounts_the_surface() {
        let mut dom = VirtualDom::new(open_harness);
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let mounted = format!("{:?}", dom.rebuild_to_vec().edits);
        assert!(mounted.contains("met-command-palette"), "an open palette did not render: {mounted}");

        let mut open = OPEN_SIGNAL.with(|slot| slot.borrow().expect("harness rendered"));
        dom.in_scope(ScopeId::APP, || open.set(false));
        let closed = format!("{:?}", dom.render_immediate_to_vec().edits);
        assert!(
            !closed.contains("SetAttribute { name: \"class\", ns: None, value: Text(\"met-command-palette"),
            "a closed palette still rendered its surface: {closed}"
        );

        dom.in_scope(ScopeId::APP, || open.set(true));
        let reopened = format!("{:?}", dom.render_immediate_to_vec().edits);
        assert!(reopened.contains("met-command-palette"), "reopening did not mount a fresh surface: {reopened}");
        let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
    }
}
