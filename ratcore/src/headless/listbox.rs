//! Bounded renderer-neutral listbox model, reducer, projection, and semantics.

use std::collections::BTreeSet;

// r[impl listbox_model.model]
// r[impl listbox_model.reducer]
// r[impl listbox_model.policy]
// r[impl listbox_model.projection]
// r[impl listbox_model.boundary]
// r[verify listbox_model.model.scenario]
// r[verify listbox_model.reducer.scenario]
// r[verify listbox_model.policy.scenario]
// r[verify listbox_model.projection.scenario]
// r[verify listbox_model.boundary.scenario]

const MAX_OPTIONS: usize = 512;
const MAX_OPTION_TEXT_BYTES: usize = 256;
const MAX_QUERY_BYTES: usize = 1_024;

/// Most options one listbox catalog accepts.
pub const LISTBOX_MAX_OPTIONS: usize = MAX_OPTIONS;
/// Longest option label, in bytes, one listbox catalog accepts.
pub const LISTBOX_MAX_OPTION_TEXT_BYTES: usize = MAX_OPTION_TEXT_BYTES;

semantic_string_id! {
    /// Stable identity of one listbox option.
    pub struct ListboxOptionId;
}

/// One caller-described option without an application payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListboxOption {
    /// Stable option identity.
    pub id: ListboxOptionId,
    /// Bounded semantic label.
    pub label: String,
    /// Whether focus and activation are unavailable.
    pub is_disabled: bool,
    /// Whether the option is absent from projection and traversal.
    pub is_hidden: bool,
}

/// Atomically validated listbox catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListboxCatalog {
    generation: u64,
    options: Vec<ListboxOption>,
}

impl ListboxCatalog {
    /// Validates one ordered catalog generation.
    ///
    /// # Errors
    /// Returns all bounded identity, label, size, and eligibility diagnostics.
    pub fn new(
        generation: u64,
        options: Vec<ListboxOption>,
    ) -> Result<Self, Vec<ListboxDiagnostic>> {
        let mut diagnostics = Vec::new();
        if options.len() > MAX_OPTIONS {
            diagnostics.push(ListboxDiagnostic::new(
                ListboxDiagnosticCode::CatalogTooLarge,
                "catalog",
            ));
        }
        let mut ids = BTreeSet::new();
        for option in &options {
            if option.id.is_empty()
                || option.id.as_str().len() > MAX_OPTION_TEXT_BYTES
                || option.label.is_empty()
                || option.label.len() > MAX_OPTION_TEXT_BYTES
            {
                diagnostics.push(ListboxDiagnostic::new(
                    ListboxDiagnosticCode::InvalidField,
                    option.id.as_str(),
                ));
            }
            if !ids.insert(option.id.clone()) {
                diagnostics.push(ListboxDiagnostic::new(
                    ListboxDiagnosticCode::DuplicateOption,
                    option.id.as_str(),
                ));
            }
        }
        diagnostics.sort();
        diagnostics.dedup();
        if diagnostics.is_empty() {
            Ok(Self {
                generation,
                options,
            })
        } else {
            Err(diagnostics)
        }
    }

    /// Returns the catalog generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns options in stable catalog order.
    #[must_use]
    pub fn options(&self) -> &[ListboxOption] {
        &self.options
    }

    /// Returns one option by stable identity.
    #[must_use]
    pub fn option(&self, id: &ListboxOptionId) -> Option<&ListboxOption> {
        self.options.iter().find(|option| option.id == *id)
    }
}

/// Traversal behavior at the first and last eligible option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListboxBoundaryPolicy {
    /// Continue at the opposite boundary.
    Wrap,
    /// Remain at the current boundary.
    Clamp,
}

/// Filter result ordering policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListboxMatchPolicy {
    /// Put a case-insensitive exact label match first.
    ExactFirst,
    /// Preserve catalog order for all substring matches.
    CatalogOrder,
}

/// Query behavior when the popup closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListboxQueryClosePolicy {
    /// Clear the query and repair active identity.
    Reset,
    /// Keep the accepted query.
    Preserve,
}

/// Popup behavior after an accepted activation proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListboxActivationPolicy {
    /// Close after the proposal event.
    Close,
    /// Keep the popup open.
    KeepOpen,
}

/// Traversal and close policy for one listbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListboxPolicy {
    /// Previous and next boundary behavior.
    pub boundary: ListboxBoundaryPolicy,
    /// Filter ordering behavior.
    pub matching: ListboxMatchPolicy,
    /// Semantic close and cancel query behavior.
    pub query_close: ListboxQueryClosePolicy,
    /// Accepted activation popup behavior.
    pub activation: ListboxActivationPolicy,
}

impl Default for ListboxPolicy {
    fn default() -> Self {
        Self {
            boundary: ListboxBoundaryPolicy::Wrap,
            matching: ListboxMatchPolicy::ExactFirst,
            query_close: ListboxQueryClosePolicy::Reset,
            activation: ListboxActivationPolicy::Close,
        }
    }
}

/// Accepted split-ownership listbox state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListboxState {
    generation: u64,
    catalog: ListboxCatalog,
    selected: Option<ListboxOptionId>,
    active: Option<ListboxOptionId>,
    is_open: bool,
    query: String,
    policy: ListboxPolicy,
}

impl ListboxState {
    /// Constructs accepted state and repairs active identity to the first eligible option.
    ///
    /// # Errors
    /// Returns a diagnostic when the caller-selected identity is absent or ineligible.
    pub fn new(
        catalog: ListboxCatalog,
        selected: Option<ListboxOptionId>,
        policy: ListboxPolicy,
    ) -> Result<Self, ListboxDiagnostic> {
        validate_selected(&catalog, selected.as_ref())?;
        let active = selected.clone().or_else(|| {
            catalog
                .options
                .iter()
                .find(|option| option_eligible(option))
                .map(|option| option.id.clone())
        });
        Ok(Self {
            generation: catalog.generation,
            catalog,
            selected,
            active,
            is_open: false,
            query: String::new(),
            policy,
        })
    }

    /// Returns the behavior and semantic projection generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns the accepted catalog.
    #[must_use]
    pub const fn catalog(&self) -> &ListboxCatalog {
        &self.catalog
    }
    /// Returns the caller-controlled selected identity.
    #[must_use]
    pub const fn selected(&self) -> Option<&ListboxOptionId> {
        self.selected.as_ref()
    }
    /// Returns the reducer-owned active identity.
    #[must_use]
    pub const fn active(&self) -> Option<&ListboxOptionId> {
        self.active.as_ref()
    }
    /// Returns whether the popup is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.is_open
    }
    /// Returns the committed semantic query.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }
    /// Returns explicit listbox policy.
    #[must_use]
    pub const fn policy(&self) -> ListboxPolicy {
        self.policy
    }
}

/// Renderer-neutral listbox message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListboxMessage {
    /// Open the popup and repair active identity.
    Open,
    /// Close without a cancellation intent.
    Close,
    /// Replace the bounded committed query.
    ReplaceQuery(String),
    /// Move to the previous eligible filtered option.
    Previous,
    /// Move to the next eligible filtered option.
    Next,
    /// Move to the first eligible filtered option.
    First,
    /// Move to the last eligible filtered option.
    Last,
    /// Move to the next eligible option whose label starts with this character.
    Typeahead(char),
    /// Focus one eligible filtered identity.
    FocusOption(ListboxOptionId),
    /// Propose the active identity to the caller.
    Activate,
    /// Cancel and close without selection mutation.
    Cancel,
    /// Commit a caller-accepted selection.
    CommitSelection(ListboxOptionId),
    /// Replace catalog and caller-selected facts atomically.
    ReplaceCatalog {
        /// New validated catalog.
        catalog: ListboxCatalog,
        /// Current caller-selected identity for the new catalog.
        selected: Option<ListboxOptionId>,
    },
    /// Replace traversal and close policy.
    ReplacePolicy(ListboxPolicy),
}

/// Typed output that requires caller handling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListboxIntent {
    /// Ask the caller to validate and accept one stable option identity.
    SelectionProposed(ListboxOptionId),
    /// Report semantic cancellation without application effects.
    Cancelled,
    /// Report popup close to a renderer adapter.
    Closed,
}

/// Deterministic accepted transition event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListboxEvent {
    /// Popup opened.
    Opened,
    /// Popup closed.
    Closed,
    /// Query changed.
    QueryChanged,
    /// Active identity changed.
    ActiveChanged(ListboxOptionId),
    /// Selection proposal follows accepted focus state.
    SelectionProposed(ListboxOptionId),
    /// Caller-controlled selection changed.
    SelectionCommitted(ListboxOptionId),
    /// Catalog replacement completed before identity repair events.
    CatalogReplaced,
    /// Policy replacement completed.
    PolicyReplaced,
}

/// Transition classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListboxTransitionKind {
    /// Accepted state or caller fact changed.
    Accepted,
    /// Message was valid and changed no state.
    Ignored,
    /// Message was rejected and preserved state.
    Rejected,
}

/// Complete deterministic listbox transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListboxTransition {
    /// Accepted, ignored, or rejected classification.
    pub kind: ListboxTransitionKind,
    /// Typed caller outputs.
    pub intents: Vec<ListboxIntent>,
    /// Ordered accepted transition events.
    pub events: Vec<ListboxEvent>,
    /// Stable rejection diagnostics.
    pub diagnostics: Vec<ListboxDiagnostic>,
}

/// Stable listbox diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ListboxDiagnosticCode {
    /// Catalog exceeds its fixed option bound.
    CatalogTooLarge,
    /// Option identity occurs more than once.
    DuplicateOption,
    /// Identity or label is empty or oversized.
    InvalidField,
    /// Caller-selected identity is absent.
    UnknownSelection,
    /// Caller-selected identity is disabled or hidden.
    IneligibleSelection,
    /// Message target is absent, disabled, hidden, or filtered out.
    IneligibleTarget,
    /// Query exceeds its fixed byte bound.
    QueryTooLong,
    /// Replacement generation is not newer.
    StaleGeneration,
    /// Activation has no eligible active option.
    NoActiveOption,
}

/// One deterministic listbox diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ListboxDiagnostic {
    /// Stable code.
    pub code: ListboxDiagnosticCode,
    /// Bounded identity or field subject.
    pub subject: String,
}

impl ListboxDiagnostic {
    fn new(code: ListboxDiagnosticCode, subject: &str) -> Self {
        Self {
            code,
            subject: subject.chars().take(MAX_OPTION_TEXT_BYTES).collect(),
        }
    }
}

/// Applies one semantic message and preserves state on rejection.
#[must_use]
pub fn reduce_listbox(state: &mut ListboxState, message: ListboxMessage) -> ListboxTransition {
    let transition = match message {
        ListboxMessage::Open => open(state),
        ListboxMessage::Close => close(state, false),
        ListboxMessage::ReplaceQuery(query) => replace_query(state, query),
        ListboxMessage::Previous => move_active(state, MoveTarget::Previous),
        ListboxMessage::Next => move_active(state, MoveTarget::Next),
        ListboxMessage::First => move_active(state, MoveTarget::First),
        ListboxMessage::Last => move_active(state, MoveTarget::Last),
        ListboxMessage::Typeahead(character) => typeahead(state, character),
        ListboxMessage::FocusOption(id) => focus(state, id),
        ListboxMessage::Activate => activate(state),
        ListboxMessage::Cancel => close(state, true),
        ListboxMessage::CommitSelection(id) => commit(state, id),
        ListboxMessage::ReplaceCatalog { catalog, selected } => {
            replace_catalog(state, catalog, selected)
        }
        ListboxMessage::ReplacePolicy(policy) => replace_policy(state, policy),
    };
    if transition.kind == ListboxTransitionKind::Accepted {
        state.generation = state
            .generation
            .saturating_add(1)
            .max(state.catalog.generation);
    }
    transition
}

fn open(state: &mut ListboxState) -> ListboxTransition {
    if state.is_open {
        return ignored();
    }
    let mut events = Vec::new();
    open_if_closed(state, &mut events);
    repair_active(state);
    accepted(vec![], events)
}

fn open_if_closed(state: &mut ListboxState, events: &mut Vec<ListboxEvent>) {
    if !state.is_open {
        state.is_open = true;
        events.push(ListboxEvent::Opened);
    }
}

fn close(state: &mut ListboxState, cancelled: bool) -> ListboxTransition {
    if !state.is_open && !cancelled {
        return ignored();
    }
    state.is_open = false;
    let previous_active = state.active.clone();
    let had_query = !state.query.is_empty();
    if state.policy.query_close == ListboxQueryClosePolicy::Reset {
        state.query.clear();
        // Dropping the filter also drops the option it highlighted: the active option returns to
        // the committed selection, so a later Activate cannot propose a cancelled option.
        state.active = state.selected.clone();
        repair_active(state);
    }
    let mut intents = vec![ListboxIntent::Closed];
    if cancelled {
        intents.insert(0, ListboxIntent::Cancelled);
    }
    let mut events = Vec::new();
    if had_query && state.policy.query_close == ListboxQueryClosePolicy::Reset {
        events.push(ListboxEvent::QueryChanged);
    }
    if state.active != previous_active
        && let Some(active) = &state.active
    {
        events.push(ListboxEvent::ActiveChanged(active.clone()));
    }
    events.push(ListboxEvent::Closed);
    accepted(intents, events)
}

fn replace_query(state: &mut ListboxState, query: String) -> ListboxTransition {
    if query.len() > MAX_QUERY_BYTES {
        return rejected(ListboxDiagnosticCode::QueryTooLong, "query");
    }
    if state.query == query {
        return ignored();
    }
    state.query = query;
    let mut events = Vec::new();
    open_if_closed(state, &mut events);
    let previous = state.active.take();
    repair_active(state);
    events.push(ListboxEvent::QueryChanged);
    if state.active != previous
        && let Some(active) = &state.active
    {
        events.push(ListboxEvent::ActiveChanged(active.clone()));
    }
    accepted(vec![], events)
}

#[derive(Debug, Clone, Copy)]
enum MoveTarget {
    Previous,
    Next,
    First,
    Last,
}

fn move_active(state: &mut ListboxState, target: MoveTarget) -> ListboxTransition {
    let options = eligible_filtered_options(state);
    if options.is_empty() {
        return rejected(ListboxDiagnosticCode::NoActiveOption, "active");
    }
    let current = state
        .active
        .as_ref()
        .and_then(|active| options.iter().position(|option| &option.id == active));
    let index = match target {
        MoveTarget::First => 0,
        MoveTarget::Last => options.len().saturating_sub(1),
        MoveTarget::Previous => match current {
            Some(0) if state.policy.boundary == ListboxBoundaryPolicy::Wrap => {
                options.len().saturating_sub(1)
            }
            Some(index) => index.saturating_sub(1),
            None => 0,
        },
        MoveTarget::Next => match current {
            Some(index) if index.saturating_add(1) < options.len() => index.saturating_add(1),
            Some(_) if state.policy.boundary == ListboxBoundaryPolicy::Wrap => 0,
            Some(index) => index,
            None => 0,
        },
    };
    let next = options[index].id.clone();
    let mut events = Vec::new();
    open_if_closed(state, &mut events);
    if state.active.as_ref() == Some(&next) {
        if events.is_empty() {
            ignored()
        } else {
            accepted(vec![], events)
        }
    } else {
        state.active = Some(next.clone());
        events.push(ListboxEvent::ActiveChanged(next));
        accepted(vec![], events)
    }
}

fn typeahead(state: &mut ListboxState, character: char) -> ListboxTransition {
    let Some(needle) = character.to_lowercase().next() else {
        return ignored();
    };
    if character.is_control() {
        return ignored();
    }
    let options = eligible_filtered_options(state);
    if options.is_empty() {
        return rejected(ListboxDiagnosticCode::NoActiveOption, "active");
    }
    let current = state
        .active
        .as_ref()
        .and_then(|active| options.iter().position(|option| &option.id == active));
    let start = current.map_or(0, |index| index.saturating_add(1));
    let found = (0..options.len())
        .map(|offset| (start.saturating_add(offset)) % options.len())
        .find(|&index| options[index].label.to_lowercase().starts_with(needle));
    let Some(index) = found else {
        return ignored();
    };
    let next = options[index].id.clone();
    let mut events = Vec::new();
    open_if_closed(state, &mut events);
    if state.active.as_ref() == Some(&next) {
        if events.is_empty() {
            ignored()
        } else {
            accepted(vec![], events)
        }
    } else {
        state.active = Some(next.clone());
        events.push(ListboxEvent::ActiveChanged(next));
        accepted(vec![], events)
    }
}

fn focus(state: &mut ListboxState, id: ListboxOptionId) -> ListboxTransition {
    if !eligible_filtered_id(state, &id) {
        return rejected(ListboxDiagnosticCode::IneligibleTarget, id.as_str());
    }
    let mut events = Vec::new();
    open_if_closed(state, &mut events);
    if state.active.as_ref() == Some(&id) {
        if events.is_empty() {
            ignored()
        } else {
            accepted(vec![], events)
        }
    } else {
        state.active = Some(id.clone());
        events.push(ListboxEvent::ActiveChanged(id));
        accepted(vec![], events)
    }
}

fn activate(state: &mut ListboxState) -> ListboxTransition {
    let Some(active) = state.active.as_ref() else {
        return rejected(ListboxDiagnosticCode::NoActiveOption, "active");
    };
    if !eligible_filtered_id(state, active) {
        return rejected(ListboxDiagnosticCode::IneligibleTarget, active.as_str());
    }
    let active = active.clone();
    let closes = state.policy.activation == ListboxActivationPolicy::Close && state.is_open;
    if closes {
        state.is_open = false;
    }
    let mut intents = vec![ListboxIntent::SelectionProposed(active.clone())];
    let mut events = vec![ListboxEvent::SelectionProposed(active)];
    if closes {
        intents.push(ListboxIntent::Closed);
        events.push(ListboxEvent::Closed);
    }
    accepted(intents, events)
}

fn commit(state: &mut ListboxState, id: ListboxOptionId) -> ListboxTransition {
    if !state.catalog.option(&id).is_some_and(option_eligible) {
        return rejected(ListboxDiagnosticCode::IneligibleSelection, id.as_str());
    }
    if state.selected.as_ref() == Some(&id) {
        return ignored();
    }
    state.selected = Some(id.clone());
    accepted(vec![], vec![ListboxEvent::SelectionCommitted(id)])
}

fn replace_catalog(
    state: &mut ListboxState,
    catalog: ListboxCatalog,
    selected: Option<ListboxOptionId>,
) -> ListboxTransition {
    if catalog.generation <= state.catalog.generation {
        return rejected(ListboxDiagnosticCode::StaleGeneration, "catalog");
    }
    if let Err(diagnostic) = validate_selected(&catalog, selected.as_ref()) {
        return rejected(diagnostic.code, &diagnostic.subject);
    }
    let previous_active = state.active.clone();
    state.catalog = catalog;
    state.selected = selected;
    if !state.is_open {
        state.active.clone_from(&state.selected);
    }
    repair_active(state);
    let mut events = vec![ListboxEvent::CatalogReplaced];
    if state.active != previous_active
        && let Some(active) = &state.active
    {
        events.push(ListboxEvent::ActiveChanged(active.clone()));
    }
    accepted(vec![], events)
}

fn replace_policy(state: &mut ListboxState, policy: ListboxPolicy) -> ListboxTransition {
    if state.policy == policy {
        return ignored();
    }
    state.policy = policy;
    accepted(vec![], vec![ListboxEvent::PolicyReplaced])
}

fn validate_selected(
    catalog: &ListboxCatalog,
    selected: Option<&ListboxOptionId>,
) -> Result<(), ListboxDiagnostic> {
    let Some(selected) = selected else {
        return Ok(());
    };
    let Some(option) = catalog.option(selected) else {
        return Err(ListboxDiagnostic::new(
            ListboxDiagnosticCode::UnknownSelection,
            selected.as_str(),
        ));
    };
    if !option_eligible(option) {
        return Err(ListboxDiagnostic::new(
            ListboxDiagnosticCode::IneligibleSelection,
            selected.as_str(),
        ));
    }
    Ok(())
}

fn option_eligible(option: &ListboxOption) -> bool {
    !option.is_disabled && !option.is_hidden
}

fn matches(option: &ListboxOption, query: &str) -> bool {
    query.is_empty() || option.label.to_lowercase().contains(&query.to_lowercase())
}

fn filtered_options(state: &ListboxState) -> Vec<&ListboxOption> {
    let query = state.query.to_lowercase();
    let mut options: Vec<_> = state
        .catalog
        .options
        .iter()
        .filter(|option| {
            !option.is_hidden && (query.is_empty() || option.label.to_lowercase().contains(&query))
        })
        .collect();
    if state.policy.matching == ListboxMatchPolicy::ExactFirst && !query.is_empty() {
        options.sort_by_key(|option| option.label.to_lowercase() != query);
    }
    options
}

fn eligible_filtered_options(state: &ListboxState) -> Vec<&ListboxOption> {
    let mut options = filtered_options(state);
    options.retain(|option| option_eligible(option));
    options
}

fn eligible_filtered_id(state: &ListboxState, id: &ListboxOptionId) -> bool {
    state
        .catalog
        .option(id)
        .is_some_and(|option| option_eligible(option) && matches(option, &state.query))
}

fn repair_active(state: &mut ListboxState) {
    if state
        .active
        .as_ref()
        .is_some_and(|active| eligible_filtered_id(state, active))
    {
        return;
    }
    state.active = eligible_filtered_options(state)
        .first()
        .map(|option| option.id.clone());
}

fn accepted(intents: Vec<ListboxIntent>, events: Vec<ListboxEvent>) -> ListboxTransition {
    ListboxTransition {
        kind: ListboxTransitionKind::Accepted,
        intents,
        events,
        diagnostics: vec![],
    }
}
fn ignored() -> ListboxTransition {
    ListboxTransition {
        kind: ListboxTransitionKind::Ignored,
        intents: vec![],
        events: vec![],
        diagnostics: vec![],
    }
}
fn rejected(code: ListboxDiagnosticCode, subject: &str) -> ListboxTransition {
    ListboxTransition {
        kind: ListboxTransitionKind::Rejected,
        intents: vec![],
        events: vec![],
        diagnostics: vec![ListboxDiagnostic::new(code, subject)],
    }
}

/// Renderer projection for one listbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListboxProjection {
    /// Control state.
    pub control: ListboxControlPart,
    /// Popup state.
    pub popup: ListboxPopupPart,
    /// Filtered options in deterministic order.
    pub options: Vec<ListboxOptionPart>,
    /// True when an open popup has no filtered option.
    pub show_empty: bool,
    /// Canonical accessibility snapshot.
    pub semantics: crate::attention_core::SemanticSnapshot,
}

/// Control projection part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListboxControlPart {
    /// Stable control identifier.
    pub id: String,
    /// Current committed query.
    pub query: String,
    /// Whether the popup is open.
    pub is_open: bool,
    /// Stable active-descendant semantic identifier.
    pub active_descendant: Option<String>,
}

/// Popup projection part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListboxPopupPart {
    /// Stable popup identifier.
    pub id: String,
    /// Whether the popup is visible.
    pub is_visible: bool,
}

/// One projected option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListboxOptionPart {
    /// Stable option identity.
    pub id: ListboxOptionId,
    /// Stable semantic node identifier.
    pub semantic_id: String,
    /// Option label.
    pub label: String,
    /// Whether this option owns active focus.
    pub is_active: bool,
    /// Whether the caller selected this option.
    pub is_selected: bool,
    /// Whether activation is unavailable.
    pub is_disabled: bool,
    /// One-based position in the filtered collection.
    pub position: u64,
    /// Filtered collection size.
    pub set_size: u64,
}

/// Projects deterministic renderer parts and canonical semantics.
#[must_use]
pub fn project_listbox(state: &ListboxState) -> ListboxProjection {
    let filtered = filtered_options(state);
    let set_size = filtered
        .iter()
        .fold(0_u64, |count, _| count.saturating_add(1));
    let options: Vec<_> = filtered
        .into_iter()
        .enumerate()
        .map(|(index, option)| ListboxOptionPart {
            id: option.id.clone(),
            semantic_id: semantic_option_id(&option.id),
            label: option.label.clone(),
            is_active: state.active.as_ref() == Some(&option.id),
            is_selected: state.selected.as_ref() == Some(&option.id),
            is_disabled: option.is_disabled,
            position: u64::try_from(index).unwrap_or(u64::MAX).saturating_add(1),
            set_size,
        })
        .collect();
    let control = ListboxControlPart {
        id: "headless-listbox.control".to_string(),
        query: state.query.clone(),
        is_open: state.is_open,
        active_descendant: if state.is_open {
            state.active.as_ref().map(semantic_option_id)
        } else {
            None
        },
    };
    let popup = ListboxPopupPart {
        id: "headless-listbox.popup".to_string(),
        is_visible: state.is_open,
    };
    let show_empty = state.is_open && options.is_empty();
    let semantics = semantics(state, &options);
    ListboxProjection {
        control,
        popup,
        options,
        show_empty,
        semantics,
    }
}

fn semantics(
    state: &ListboxState,
    options: &[ListboxOptionPart],
) -> crate::attention_core::SemanticSnapshot {
    use crate::attention_core::{
        SemanticAction, SemanticCollection, SemanticFocusLink, SemanticGeneration, SemanticNode,
        SemanticRole, SemanticSnapshot, SemanticStateKind, SemanticSurface,
    };
    let mut root = SemanticNode::new(
        "semantic.headless-listbox.list",
        "surface.headless-listbox",
        SemanticRole::Listbox,
        "Options",
    );
    if !state.is_open {
        root.state = root.state.with_flag(SemanticStateKind::Hidden);
    }
    let mut nodes = vec![root];
    nodes.extend(options.iter().map(|option| {
        let mut node = SemanticNode::new(
            &option.semantic_id,
            "surface.headless-listbox",
            SemanticRole::Option,
            &option.label,
        )
        .child_of("semantic.headless-listbox.list", option.position);
        node.state.selected = Some(option.is_selected);
        node.collection = Some(SemanticCollection {
            level: 1,
            position: option.position,
            set_size: option.set_size,
        });
        if !state.is_open {
            node.state = node.state.with_flag(SemanticStateKind::Hidden);
        } else if option.is_disabled {
            node.state = node.state.with_flag(SemanticStateKind::Disabled);
        } else {
            node = node
                .with_action(
                    SemanticAction::Focus,
                    crate::nexus_core::ActionId::new(focus_action_id(&option.id)),
                )
                .with_action(
                    SemanticAction::Select,
                    crate::nexus_core::ActionId::new(select_action_id(&option.id)),
                )
                .with_action(
                    SemanticAction::Activate,
                    crate::nexus_core::ActionId::new(activate_action_id(&option.id)),
                );
        }
        node
    }));
    let mut snapshot = SemanticSnapshot::new(
        SemanticGeneration::new(state.generation),
        vec![SemanticSurface::new(
            "surface.headless-listbox",
            "semantic.headless-listbox.list",
        )],
        nodes,
    );
    snapshot.focus_links = options
        .iter()
        .filter(|option| state.is_open && !option.is_disabled)
        .map(|option| SemanticFocusLink {
            focus: crate::attention_core::FocusNodeId::new(focus_action_id(&option.id)),
            semantic: option.semantic_id.clone().into(),
        })
        .collect();
    snapshot
}

fn semantic_option_id(id: &ListboxOptionId) -> String {
    format!("semantic.headless-listbox.option.{}", id.as_str())
}
fn focus_action_id(id: &ListboxOptionId) -> String {
    format!("headless-listbox.focus.{}", id.as_str())
}
fn select_action_id(id: &ListboxOptionId) -> String {
    format!("headless-listbox.select.{}", id.as_str())
}
fn activate_action_id(id: &ListboxOptionId) -> String {
    format!("headless-listbox.activate.{}", id.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(id: &str, label: &str, disabled: bool, hidden: bool) -> ListboxOption {
        ListboxOption {
            id: id.into(),
            label: label.to_string(),
            is_disabled: disabled,
            is_hidden: hidden,
        }
    }

    fn state() -> ListboxState {
        ListboxState::new(
            ListboxCatalog::new(
                1,
                vec![
                    option("a", "Alpha", false, false),
                    option("b", "Beta", true, false),
                    option("c", "Gamma", false, false),
                ],
            )
            .unwrap(),
            Some("a".into()),
            ListboxPolicy::default(),
        )
        .unwrap()
    }

    #[test]
    fn traversal_skips_disabled_and_wraps() {
        let mut state = state();
        let _ = reduce_listbox(&mut state, ListboxMessage::Previous);
        assert_eq!(state.active(), Some(&ListboxOptionId::new("c")));
    }

    #[test]
    fn typeahead_moves_to_the_next_matching_eligible_option_and_wraps() {
        let mut state = state();
        let _ = reduce_listbox(&mut state, ListboxMessage::First);

        let transition = reduce_listbox(&mut state, ListboxMessage::Typeahead('g'));

        assert_eq!(transition.kind, ListboxTransitionKind::Accepted);
        assert_eq!(state.active(), Some(&ListboxOptionId::new("c")));
        let wrapped = reduce_listbox(&mut state, ListboxMessage::Typeahead('a'));
        assert_eq!(wrapped.kind, ListboxTransitionKind::Accepted);
        assert_eq!(wrapped.events, [ListboxEvent::ActiveChanged("a".into())]);
        assert_eq!(state.active(), Some(&ListboxOptionId::new("a")));
        // A disabled option is not a typeahead target.
        let disabled = reduce_listbox(&mut state, ListboxMessage::Typeahead('b'));
        assert_eq!(disabled.kind, ListboxTransitionKind::Ignored);
        assert_eq!(state.active(), Some(&ListboxOptionId::new("a")));
    }

    #[test]
    fn implicit_popup_open_is_accepted_and_precedes_navigation_focus_or_query_events() {
        let mut navigation = state();
        let initial_generation = navigation.generation();
        let still_first = reduce_listbox(&mut navigation, ListboxMessage::First);
        assert_eq!(still_first.kind, ListboxTransitionKind::Accepted);
        assert_eq!(still_first.events, [ListboxEvent::Opened]);
        assert!(navigation.is_open());
        assert_eq!(navigation.generation(), initial_generation + 1);

        let mut focus = state();
        let focused = reduce_listbox(&mut focus, ListboxMessage::FocusOption("a".into()));
        assert_eq!(focused.kind, ListboxTransitionKind::Accepted);
        assert_eq!(focused.events, [ListboxEvent::Opened]);
        let generation = focus.generation();
        let repeated = reduce_listbox(&mut focus, ListboxMessage::FocusOption("a".into()));
        assert_eq!(repeated.kind, ListboxTransitionKind::Ignored);
        assert_eq!(focus.generation(), generation);

        let mut moved = state();
        let previous = reduce_listbox(&mut moved, ListboxMessage::Previous);
        assert_eq!(previous.kind, ListboxTransitionKind::Accepted);
        assert_eq!(
            previous.events,
            [
                ListboxEvent::Opened,
                ListboxEvent::ActiveChanged("c".into())
            ]
        );

        let mut queried = state();
        let changed = reduce_listbox(&mut queried, ListboxMessage::ReplaceQuery("gam".into()));
        assert_eq!(changed.kind, ListboxTransitionKind::Accepted);
        assert_eq!(
            changed.events,
            [
                ListboxEvent::Opened,
                ListboxEvent::QueryChanged,
                ListboxEvent::ActiveChanged("c".into()),
            ]
        );
        assert!(queried.is_open());
        assert_eq!(queried.generation(), initial_generation + 1);
    }

    #[test]
    fn proposal_precedes_caller_commit_and_does_not_mutate_selection() {
        let mut state = state();
        let _ = reduce_listbox(&mut state, ListboxMessage::Next);
        let proposal = reduce_listbox(&mut state, ListboxMessage::Activate);
        assert_eq!(state.selected(), Some(&ListboxOptionId::new("a")));
        assert_eq!(
            proposal.intents,
            vec![
                ListboxIntent::SelectionProposed("c".into()),
                ListboxIntent::Closed
            ]
        );
        assert_eq!(
            proposal.events,
            vec![
                ListboxEvent::SelectionProposed("c".into()),
                ListboxEvent::Closed
            ]
        );
        let commit = reduce_listbox(&mut state, ListboxMessage::CommitSelection("c".into()));
        assert_eq!(state.selected(), Some(&ListboxOptionId::new("c")));
        assert_eq!(
            commit.events,
            vec![ListboxEvent::SelectionCommitted("c".into())]
        );
    }

    #[test]
    fn query_filters_and_exact_match_is_first() {
        let mut state = ListboxState::new(
            ListboxCatalog::new(
                1,
                vec![
                    option("ab", "Alphabet", false, false),
                    option("a", "Alpha", false, false),
                ],
            )
            .unwrap(),
            None,
            ListboxPolicy::default(),
        )
        .unwrap();
        let _ = reduce_listbox(&mut state, ListboxMessage::ReplaceQuery("alpha".into()));
        let projection = project_listbox(&state);
        assert_eq!(
            projection
                .options
                .iter()
                .map(|part| part.id.as_str())
                .collect::<Vec<_>>(),
            vec!["a", "ab"]
        );
        assert_eq!(state.active(), Some(&ListboxOptionId::new("a")));
    }

    #[test]
    fn direct_focus_rejects_disabled_missing_and_filtered_out_options() {
        let mut state = state();
        let before = state.clone();
        for id in ["b", "missing"] {
            let transition = reduce_listbox(&mut state, ListboxMessage::FocusOption(id.into()));
            assert_eq!(transition.kind, ListboxTransitionKind::Rejected);
            assert_eq!(
                transition.diagnostics[0].code,
                ListboxDiagnosticCode::IneligibleTarget
            );
            assert_eq!(state, before);
        }

        let _ = reduce_listbox(&mut state, ListboxMessage::ReplaceQuery("gam".into()));
        let before = state.clone();
        let transition = reduce_listbox(&mut state, ListboxMessage::FocusOption("a".into()));
        assert_eq!(transition.kind, ListboxTransitionKind::Rejected);
        assert_eq!(state, before);
    }

    #[test]
    fn rejected_catalog_replacement_preserves_state() {
        let mut state = state();
        let before = state.clone();
        let transition = reduce_listbox(
            &mut state,
            ListboxMessage::ReplaceCatalog {
                catalog: ListboxCatalog::new(2, vec![option("c", "Gamma", false, false)]).unwrap(),
                selected: Some("missing".into()),
            },
        );
        assert_eq!(transition.kind, ListboxTransitionKind::Rejected);
        assert_eq!(state, before);
    }

    #[test]
    fn cancellation_closes_and_resets_query_without_selection_change() {
        let mut state = state();
        let _ = reduce_listbox(&mut state, ListboxMessage::ReplaceQuery("gam".into()));
        let transition = reduce_listbox(&mut state, ListboxMessage::Cancel);
        assert!(!state.is_open());
        assert_eq!(state.query(), "");
        assert_eq!(state.selected(), Some(&ListboxOptionId::new("a")));
        assert_eq!(
            transition.intents,
            vec![ListboxIntent::Cancelled, ListboxIntent::Closed]
        );
    }

    #[test]
    fn cancelling_a_filter_returns_the_active_option_to_the_selection() {
        let mut state = state();
        let _ = reduce_listbox(&mut state, ListboxMessage::Open);
        let _ = reduce_listbox(&mut state, ListboxMessage::ReplaceQuery("gam".into()));
        assert_eq!(state.active(), Some(&ListboxOptionId::new("c")));
        let _ = reduce_listbox(&mut state, ListboxMessage::Cancel);

        // The filtered option the user abandoned must not stay highlighted: Enter would commit it.
        assert_eq!(state.active(), Some(&ListboxOptionId::new("a")));
        let transition = reduce_listbox(&mut state, ListboxMessage::Activate);
        assert_eq!(
            transition.intents,
            vec![ListboxIntent::SelectionProposed("a".into())]
        );
    }

    #[test]
    fn projection_aligns_visual_and_semantic_identity() {
        let mut state = state();
        let _ = reduce_listbox(&mut state, ListboxMessage::Open);
        let projection = project_listbox(&state);
        assert_eq!(
            projection.options[0].semantic_id,
            "semantic.headless-listbox.option.a"
        );
        assert_eq!(
            projection.semantics.generation,
            crate::attention_core::SemanticGeneration::new(2)
        );
        assert_eq!(projection.semantics.focus_links.len(), 2);
    }

    #[test]
    fn oversized_query_is_rejected_without_mutation() {
        let mut state = state();
        let before = state.clone();
        let transition = reduce_listbox(
            &mut state,
            ListboxMessage::ReplaceQuery("x".repeat(MAX_QUERY_BYTES + 1)),
        );
        assert_eq!(transition.kind, ListboxTransitionKind::Rejected);
        assert_eq!(state, before);
    }

    #[test]
    fn empty_and_disabled_catalogs_have_explicit_empty_state() {
        let empty = ListboxState::new(
            ListboxCatalog::new(1, vec![]).unwrap(),
            None,
            ListboxPolicy::default(),
        )
        .unwrap();
        assert!(project_listbox(&empty).options.is_empty());
        let mut disabled = ListboxState::new(
            ListboxCatalog::new(1, vec![option("d", "Disabled", true, false)]).unwrap(),
            None,
            ListboxPolicy::default(),
        )
        .unwrap();
        let _ = reduce_listbox(&mut disabled, ListboxMessage::Open);
        let projection = project_listbox(&disabled);
        assert_eq!(projection.options.len(), 1);
        assert!(projection.options[0].is_disabled);
        assert!(disabled.active().is_none());
    }

    #[test]
    fn catalog_validation_covers_duplicates_bounds_and_ineligible_selection() {
        let duplicate = ListboxCatalog::new(
            1,
            vec![
                option("same", "First", false, false),
                option("same", "Second", false, false),
            ],
        )
        .unwrap_err();
        assert!(
            duplicate
                .iter()
                .any(|issue| issue.code == ListboxDiagnosticCode::DuplicateOption)
        );

        let oversized = (0..=MAX_OPTIONS)
            .map(|index| option(&format!("id-{index}"), "Label", false, false))
            .collect();
        assert!(
            ListboxCatalog::new(1, oversized)
                .unwrap_err()
                .iter()
                .any(|issue| issue.code == ListboxDiagnosticCode::CatalogTooLarge)
        );

        for ineligible in [
            option("d", "Disabled", true, false),
            option("h", "Hidden", false, true),
        ] {
            let catalog = ListboxCatalog::new(1, vec![ineligible.clone()]).unwrap();
            let diagnostic =
                ListboxState::new(catalog, Some(ineligible.id), ListboxPolicy::default())
                    .unwrap_err();
            assert_eq!(diagnostic.code, ListboxDiagnosticCode::IneligibleSelection);
        }
    }

    #[test]
    fn stale_catalog_replacement_is_rejected_without_repairs() {
        let mut state = state();
        let before = state.clone();
        let transition = reduce_listbox(
            &mut state,
            ListboxMessage::ReplaceCatalog {
                catalog: ListboxCatalog::new(1, vec![option("x", "Other", false, false)]).unwrap(),
                selected: None,
            },
        );
        assert_eq!(
            transition.diagnostics[0].code,
            ListboxDiagnosticCode::StaleGeneration
        );
        assert_eq!(state, before);
    }

    #[test]
    fn catalog_replacement_event_precedes_active_repair() {
        let mut state = state();
        let transition = reduce_listbox(
            &mut state,
            ListboxMessage::ReplaceCatalog {
                catalog: ListboxCatalog::new(2, vec![option("z", "Zeta", false, false)]).unwrap(),
                selected: None,
            },
        );
        assert_eq!(
            transition.events,
            vec![
                ListboxEvent::CatalogReplaced,
                ListboxEvent::ActiveChanged("z".into())
            ]
        );
    }

    #[test]
    fn semantic_snapshot_passes_shared_validation() {
        let mut state = state();
        let _ = reduce_listbox(&mut state, ListboxMessage::Open);
        let projection = project_listbox(&state);
        let validation =
            crate::attention_core::validate_semantic_snapshot(&projection.semantics, None);
        assert!(validation.is_valid(), "{:#?}", validation.issues);
    }
}
