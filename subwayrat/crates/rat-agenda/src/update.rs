//! Pure bounded agenda update model, messages, intents, and projection.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::filter::FilterSpec;
use crate::state::ViewMode;
use crate::types::{AgendaItem, AgendaItemId, Date, DateRange};

// r[impl agenda_update.model]
// r[impl agenda_update.reducer]
// r[impl agenda_update.projection]
// r[impl agenda_update.load_boundary]
// r[impl agenda_update.selection_authority]
// r[impl agenda_update.boundary]

const DEFAULT_MAX_ITEMS: usize = 2_048;
const DEFAULT_MAX_TEXT_BYTES: usize = 1_024;
const DEFAULT_MAX_TAGS_PER_ITEM: usize = 64;
const MAX_DIAGNOSTIC_SUBJECT_BYTES: usize = 256;

/// Generation of one atomically accepted agenda catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AgendaGeneration(u64);

impl AgendaGeneration {
    /// Initial empty-catalog generation.
    pub const INITIAL: Self = Self(0);

    /// Constructs a generation from a caller-owned durable value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the backing generation value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Identity of one generation-bound agenda load request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AgendaRequestId(u64);

impl AgendaRequestId {
    /// Constructs a request identity from a caller-owned durable value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the backing request value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Valid weekday used as the first day of an agenda week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekStart(u8);

impl WeekStart {
    /// Monday, which matches `Date::weekday()` value zero.
    pub const MONDAY: Self = Self(0);

    /// Validates a weekday in the inclusive range `0..=6`.
    pub fn new(day: u8) -> Result<Self, AgendaDiagnostic> {
        if day <= 6 {
            Ok(Self(day))
        } else {
            Err(AgendaDiagnostic::new(
                AgendaDiagnosticCode::InvalidWeekStart,
                "week-start",
            ))
        }
    }

    /// Returns `0` for Monday through `6` for Sunday.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.0
    }
}

/// Fixed admission bounds for one agenda model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgendaBounds {
    max_items: usize,
    max_text_bytes: usize,
    max_tags_per_item: usize,
}

impl Default for AgendaBounds {
    fn default() -> Self {
        Self {
            max_items: DEFAULT_MAX_ITEMS,
            max_text_bytes: DEFAULT_MAX_TEXT_BYTES,
            max_tags_per_item: DEFAULT_MAX_TAGS_PER_ITEM,
        }
    }
}

impl AgendaBounds {
    /// Validates nonzero finite admission bounds.
    pub fn new(
        max_items: usize,
        max_text_bytes: usize,
        max_tags_per_item: usize,
    ) -> Result<Self, AgendaDiagnostic> {
        if max_items == 0 || max_text_bytes == 0 || max_tags_per_item == 0 {
            return Err(AgendaDiagnostic::new(
                AgendaDiagnosticCode::InvalidBounds,
                "bounds",
            ));
        }
        Ok(Self {
            max_items,
            max_text_bytes,
            max_tags_per_item,
        })
    }

    /// Returns the maximum number of items in one accepted catalog.
    #[must_use]
    pub const fn max_items(self) -> usize {
        self.max_items
    }

    /// Returns the maximum UTF-8 byte length for one bounded text field.
    #[must_use]
    pub const fn max_text_bytes(self) -> usize {
        self.max_text_bytes
    }

    /// Returns the maximum number of tags on one item.
    #[must_use]
    pub const fn max_tags_per_item(self) -> usize {
        self.max_tags_per_item
    }
}

/// Current bounded load state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgendaLoadState {
    /// No request is pending.
    Idle,
    /// The caller owns execution of this request.
    Loading(AgendaLoadRequest),
    /// The current request failed without replacing accepted items.
    Failed {
        /// Request that failed.
        request: AgendaLoadRequest,
        /// Bounded caller-supplied failure summary.
        message: String,
    },
    /// The current request was canceled without replacing accepted items.
    Canceled(AgendaLoadRequest),
}

/// Pure accepted agenda state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaModel {
    today: Date,
    selected_date: Date,
    view_mode: ViewMode,
    week_start: WeekStart,
    filter: FilterSpec,
    selected_item: Option<AgendaItemId>,
    generation: AgendaGeneration,
    items: Vec<AgendaItem>,
    load_state: AgendaLoadState,
    next_request_id: u64,
    bounds: AgendaBounds,
}

impl AgendaModel {
    /// Constructs an empty accepted agenda model from supplied date facts.
    #[must_use]
    pub fn new(today: Date, week_start: WeekStart, bounds: AgendaBounds) -> Self {
        Self {
            today,
            selected_date: today,
            view_mode: ViewMode::Day,
            week_start,
            filter: FilterSpec::default(),
            selected_item: None,
            generation: AgendaGeneration::INITIAL,
            items: Vec::new(),
            load_state: AgendaLoadState::Idle,
            next_request_id: 1,
            bounds,
        }
    }

    /// Returns the caller-supplied current date.
    pub const fn today(&self) -> Date {
        self.today
    }

    /// Returns the accepted focused date.
    pub const fn selected_date(&self) -> Date {
        self.selected_date
    }

    /// Returns the accepted view mode.
    #[must_use]
    pub const fn view_mode(&self) -> ViewMode {
        self.view_mode
    }

    /// Returns the explicit week-start policy.
    #[must_use]
    pub const fn week_start(&self) -> WeekStart {
        self.week_start
    }

    /// Returns the accepted filter facts.
    #[must_use]
    pub const fn filter(&self) -> &FilterSpec {
        &self.filter
    }

    /// Returns the selected stable item identity.
    #[must_use]
    pub const fn selected_item(&self) -> Option<&AgendaItemId> {
        self.selected_item.as_ref()
    }

    /// Returns the accepted catalog generation.
    #[must_use]
    pub const fn generation(&self) -> AgendaGeneration {
        self.generation
    }

    /// Returns the complete accepted catalog.
    #[must_use]
    pub fn items(&self) -> &[AgendaItem] {
        &self.items
    }

    /// Returns the explicit load state.
    #[must_use]
    pub const fn load_state(&self) -> &AgendaLoadState {
        &self.load_state
    }

    /// Returns fixed admission bounds.
    #[must_use]
    pub const fn bounds(&self) -> AgendaBounds {
        self.bounds
    }

    /// Derives the current inclusive-start, exclusive-end visible range.
    pub fn visible_range(&self) -> Result<DateRange, AgendaDiagnostic> {
        visible_range(self.selected_date, self.view_mode, self.week_start)
    }

    /// Returns filtered accepted items for one date in deterministic order.
    #[must_use]
    pub fn items_for_date(&self, date: Date) -> Vec<&AgendaItem> {
        let range = self.visible_range().ok();
        let mut items: Vec<_> = self
            .items
            .iter()
            .filter(|item| {
                range.and_then(|range| item.display_date_in(range)) == Some(date)
                    && self.filter.matches(item)
            })
            .collect();
        items.sort_by(|left, right| compare_items(left, right, range));
        items
    }
}

/// Semantic navigation command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgendaNavigation {
    /// Move one day toward the future.
    NextDay,
    /// Move one day toward the past.
    PreviousDay,
    /// Move seven days toward the future.
    NextWeek,
    /// Move seven days toward the past.
    PreviousWeek,
    /// Move one calendar month toward the future.
    NextMonth,
    /// Move one calendar month toward the past.
    PreviousMonth,
}

/// Stable item traversal command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgendaSelectionMove {
    /// Select the previous item in projected order.
    Previous,
    /// Select the next item in projected order.
    Next,
    /// Select the first item in projected order.
    First,
    /// Select the last item in projected order.
    Last,
}

/// Renderer-neutral agenda message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgendaMessage {
    /// Move the focused date by a semantic calendar unit.
    Navigate(AgendaNavigation),
    /// Replace the agenda view mode.
    SetView(ViewMode),
    /// Traverse projected items by stable identity.
    MoveSelection(AgendaSelectionMove),
    /// Select one currently projected item identity.
    SelectItem(AgendaItemId),
    /// Replace bounded filter facts and request a new snapshot.
    SetFilter(FilterSpec),
    /// Clear filter facts and request a new snapshot.
    ClearFilter,
    /// Request a fresh snapshot for current accepted facts.
    Refresh,
    /// Supply one atomic load result.
    ItemsLoaded {
        /// Request identity returned by the caller.
        request_id: AgendaRequestId,
        /// Catalog generation observed when the request started.
        expected_generation: AgendaGeneration,
        /// Candidate replacement catalog.
        items: Vec<AgendaItem>,
    },
    /// Report one bounded load failure.
    LoadFailed {
        /// Request identity returned by the caller.
        request_id: AgendaRequestId,
        /// Catalog generation observed when the request started.
        expected_generation: AgendaGeneration,
        /// Bounded failure summary without raw provider output.
        message: String,
    },
    /// Report cancellation of one request.
    LoadCanceled {
        /// Request identity returned by the caller.
        request_id: AgendaRequestId,
        /// Catalog generation observed when the request started.
        expected_generation: AgendaGeneration,
    },
    /// Replace the supplied current date without reading a clock.
    ReplaceToday(Date),
    /// Propose the selected identity to the application owner.
    ActivateSelected,
}

/// Generation-bound caller-owned load request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaLoadRequest {
    /// Stable request identity.
    pub request_id: AgendaRequestId,
    /// Catalog generation that the result must still match.
    pub expected_generation: AgendaGeneration,
    /// Visible range requested from the data owner.
    pub range: DateRange,
    /// Immutable filter facts observed when the request started.
    pub filter: FilterSpec,
}

/// Typed output that cannot execute an effect by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgendaIntent {
    /// Ask the caller to acquire and return an agenda snapshot.
    LoadRequested(AgendaLoadRequest),
    /// Ask the caller to resolve current payload and authority for one identity.
    ItemActivationProposed(AgendaItemId),
}

/// Accepted agenda event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgendaEvent {
    /// Focused date changed.
    DateChanged(Date),
    /// View mode changed.
    ViewChanged(ViewMode),
    /// Filter facts changed.
    FilterChanged,
    /// Stable selection changed.
    SelectionChanged(Option<AgendaItemId>),
    /// A load request became current.
    LoadRequested(AgendaRequestId),
    /// A catalog replaced the previous catalog atomically.
    CatalogReplaced(AgendaGeneration),
    /// A current request failed.
    LoadFailed(AgendaRequestId),
    /// A current request was canceled.
    LoadCanceled(AgendaRequestId),
    /// The supplied current date changed.
    TodayChanged(Date),
    /// Activation was proposed without executing it.
    ActivationProposed(AgendaItemId),
}

/// Logical invalidation emitted by a transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AgendaInvalidation {
    /// Accepted semantic projection changed.
    Projection,
    /// Renderer output must be recomputed.
    Render,
    /// A caller-owned load operation changed.
    Load,
}

/// Transition classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgendaTransitionKind {
    /// State or an accepted caller proposal changed.
    Accepted,
    /// The valid message changed no state.
    Ignored,
    /// The message was rejected and accepted state stayed unchanged.
    Rejected,
}

/// Stable agenda diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AgendaDiagnosticCode {
    /// Fixed model bounds contain zero.
    InvalidBounds,
    /// Week-start value is outside `0..=6`.
    InvalidWeekStart,
    /// Current date and view cannot form a non-empty range.
    InvalidRange,
    /// Request identity space is exhausted.
    RequestIdExhausted,
    /// Result does not match the current request.
    StaleRequest,
    /// Result does not match the current generation.
    StaleGeneration,
    /// Catalog has more items than policy permits.
    CatalogTooLarge,
    /// One stable identity occurs more than once.
    DuplicateItem,
    /// An item field is empty, oversized, or inconsistent.
    InvalidItem,
    /// Filter facts exceed fixed text or list bounds.
    InvalidFilter,
    /// Target identity is not in current projection.
    UnknownItem,
    /// Selection traversal has no eligible item.
    NoEligibleItem,
    /// Caller failure text exceeds the model text bound.
    FailureMessageTooLong,
    /// A current caller-owned load failed.
    LoadFailed,
}

/// One deterministic bounded diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AgendaDiagnostic {
    /// Stable machine-readable code.
    pub code: AgendaDiagnosticCode,
    /// Bounded identity or field subject.
    pub subject: String,
}

impl AgendaDiagnostic {
    fn new(code: AgendaDiagnosticCode, subject: &str) -> Self {
        Self {
            code,
            subject: subject.chars().take(MAX_DIAGNOSTIC_SUBJECT_BYTES).collect(),
        }
    }
}

/// Complete deterministic update result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaTransition {
    /// Accepted, ignored, or rejected classification.
    pub kind: AgendaTransitionKind,
    /// Caller-owned work or authority proposals.
    pub intents: Vec<AgendaIntent>,
    /// Ordered accepted events.
    pub events: Vec<AgendaEvent>,
    /// Stable diagnostics.
    pub diagnostics: Vec<AgendaDiagnostic>,
    /// Logical recomputation requests.
    pub invalidations: Vec<AgendaInvalidation>,
}

/// Applies one pure message while preserving accepted state on rejection.
#[must_use]
pub fn reduce_agenda(state: &mut AgendaModel, message: AgendaMessage) -> AgendaTransition {
    match message {
        AgendaMessage::Navigate(navigation) => navigate(state, navigation),
        AgendaMessage::SetView(view_mode) => set_view(state, view_mode),
        AgendaMessage::MoveSelection(direction) => move_selection(state, direction),
        AgendaMessage::SelectItem(id) => select_item(state, id),
        AgendaMessage::SetFilter(filter) => set_filter(state, filter),
        AgendaMessage::ClearFilter => set_filter(state, FilterSpec::default()),
        AgendaMessage::Refresh => request_refresh(state),
        AgendaMessage::ItemsLoaded {
            request_id,
            expected_generation,
            items,
        } => items_loaded(state, request_id, expected_generation, items),
        AgendaMessage::LoadFailed {
            request_id,
            expected_generation,
            message,
        } => load_failed(state, request_id, expected_generation, message),
        AgendaMessage::LoadCanceled {
            request_id,
            expected_generation,
        } => load_canceled(state, request_id, expected_generation),
        AgendaMessage::ReplaceToday(today) => replace_today(state, today),
        AgendaMessage::ActivateSelected => activate_selected(state),
    }
}

fn navigate(state: &mut AgendaModel, navigation: AgendaNavigation) -> AgendaTransition {
    let selected_date = match navigation {
        AgendaNavigation::NextDay => state.selected_date.next_day(),
        AgendaNavigation::PreviousDay => state.selected_date.prev_day(),
        AgendaNavigation::NextWeek => state.selected_date.add_days(7),
        AgendaNavigation::PreviousWeek => state.selected_date.add_days(-7),
        AgendaNavigation::NextMonth => state.selected_date.next_month(),
        AgendaNavigation::PreviousMonth => state.selected_date.prev_month(),
    };
    if selected_date == state.selected_date {
        return ignored();
    }
    update_and_request(state, |candidate| {
        candidate.selected_date = selected_date;
        vec![AgendaEvent::DateChanged(selected_date)]
    })
}

fn set_view(state: &mut AgendaModel, view_mode: ViewMode) -> AgendaTransition {
    if state.view_mode == view_mode {
        return ignored();
    }
    update_and_request(state, |candidate| {
        candidate.view_mode = view_mode;
        vec![AgendaEvent::ViewChanged(view_mode)]
    })
}

fn set_filter(state: &mut AgendaModel, filter: FilterSpec) -> AgendaTransition {
    if let Err(diagnostic) = validate_filter(&filter, state.bounds) {
        return rejected(vec![diagnostic]);
    }
    if state.filter == filter {
        return ignored();
    }
    update_and_request(state, move |candidate| {
        candidate.filter = filter;
        vec![AgendaEvent::FilterChanged]
    })
}

fn request_refresh(state: &mut AgendaModel) -> AgendaTransition {
    update_and_request(state, |_| Vec::new())
}

fn update_and_request(
    state: &mut AgendaModel,
    update: impl FnOnce(&mut AgendaModel) -> Vec<AgendaEvent>,
) -> AgendaTransition {
    let mut candidate = state.clone();
    let mut events = update(&mut candidate);
    let request = match begin_load(&mut candidate) {
        Ok(request) => request,
        Err(diagnostic) => return rejected(vec![diagnostic]),
    };
    events.push(AgendaEvent::LoadRequested(request.request_id));
    *state = candidate;
    accepted(
        vec![AgendaIntent::LoadRequested(request)],
        events,
        Vec::new(),
        vec![
            AgendaInvalidation::Projection,
            AgendaInvalidation::Render,
            AgendaInvalidation::Load,
        ],
    )
}

fn begin_load(state: &mut AgendaModel) -> Result<AgendaLoadRequest, AgendaDiagnostic> {
    let range = state.visible_range()?;
    let next_request_id = state.next_request_id.checked_add(1).ok_or_else(|| {
        AgendaDiagnostic::new(AgendaDiagnosticCode::RequestIdExhausted, "request")
    })?;
    let request = AgendaLoadRequest {
        request_id: AgendaRequestId(state.next_request_id),
        expected_generation: state.generation,
        range,
        filter: state.filter.clone(),
    };
    state.next_request_id = next_request_id;
    state.load_state = AgendaLoadState::Loading(request.clone());
    Ok(request)
}

fn move_selection(state: &mut AgendaModel, direction: AgendaSelectionMove) -> AgendaTransition {
    let ids = projected_ids(state);
    if ids.is_empty() {
        return rejected(vec![AgendaDiagnostic::new(
            AgendaDiagnosticCode::NoEligibleItem,
            "selection",
        )]);
    }
    let current = state
        .selected_item
        .as_ref()
        .and_then(|selected| ids.iter().position(|id| id == selected));
    let index = match direction {
        AgendaSelectionMove::First => 0,
        AgendaSelectionMove::Last => ids.len().saturating_sub(1),
        AgendaSelectionMove::Previous => current.unwrap_or(0).saturating_sub(1),
        AgendaSelectionMove::Next => current
            .map(|index| index.saturating_add(1).min(ids.len().saturating_sub(1)))
            .unwrap_or(0),
    };
    let selected = ids[index].clone();
    if state.selected_item.as_ref() == Some(&selected) {
        return ignored();
    }
    state.selected_item = Some(selected.clone());
    accepted(
        Vec::new(),
        vec![AgendaEvent::SelectionChanged(Some(selected))],
        Vec::new(),
        vec![AgendaInvalidation::Projection, AgendaInvalidation::Render],
    )
}

fn select_item(state: &mut AgendaModel, id: AgendaItemId) -> AgendaTransition {
    if !projected_ids(state).contains(&id) {
        return rejected(vec![AgendaDiagnostic::new(
            AgendaDiagnosticCode::UnknownItem,
            id.as_str(),
        )]);
    }
    if state.selected_item.as_ref() == Some(&id) {
        return ignored();
    }
    state.selected_item = Some(id.clone());
    accepted(
        Vec::new(),
        vec![AgendaEvent::SelectionChanged(Some(id))],
        Vec::new(),
        vec![AgendaInvalidation::Projection, AgendaInvalidation::Render],
    )
}

fn items_loaded(
    state: &mut AgendaModel,
    request_id: AgendaRequestId,
    expected_generation: AgendaGeneration,
    items: Vec<AgendaItem>,
) -> AgendaTransition {
    let request = match current_request(state, request_id, expected_generation) {
        Ok(request) => request.clone(),
        Err(diagnostic) => return rejected(vec![diagnostic]),
    };
    let next_generation = match state.generation.0.checked_add(1) {
        Some(generation) => AgendaGeneration(generation),
        None => {
            return rejected(vec![AgendaDiagnostic::new(
                AgendaDiagnosticCode::StaleGeneration,
                "generation-exhausted",
            )]);
        }
    };
    if let Err(diagnostics) = validate_items(&items, &request, state.bounds) {
        return rejected(diagnostics);
    }

    let old_ids = projected_ids(state);
    let old_position = state
        .selected_item
        .as_ref()
        .and_then(|selected| old_ids.iter().position(|id| id == selected));
    let previous_selection = state.selected_item.clone();

    state.items = items;
    state.generation = next_generation;
    state.load_state = AgendaLoadState::Idle;
    repair_selection(state, old_position);

    let mut events = vec![AgendaEvent::CatalogReplaced(next_generation)];
    if state.selected_item != previous_selection {
        events.push(AgendaEvent::SelectionChanged(state.selected_item.clone()));
    }
    accepted(
        Vec::new(),
        events,
        Vec::new(),
        vec![AgendaInvalidation::Projection, AgendaInvalidation::Render],
    )
}

fn load_failed(
    state: &mut AgendaModel,
    request_id: AgendaRequestId,
    expected_generation: AgendaGeneration,
    message: String,
) -> AgendaTransition {
    let request = match current_request(state, request_id, expected_generation) {
        Ok(request) => request.clone(),
        Err(diagnostic) => return rejected(vec![diagnostic]),
    };
    if message.len() > state.bounds.max_text_bytes {
        return rejected(vec![AgendaDiagnostic::new(
            AgendaDiagnosticCode::FailureMessageTooLong,
            "load-failure",
        )]);
    }
    state.load_state = AgendaLoadState::Failed {
        request,
        message: message.clone(),
    };
    accepted(
        Vec::new(),
        vec![AgendaEvent::LoadFailed(request_id)],
        vec![AgendaDiagnostic::new(
            AgendaDiagnosticCode::LoadFailed,
            &message,
        )],
        vec![AgendaInvalidation::Projection, AgendaInvalidation::Render],
    )
}

fn load_canceled(
    state: &mut AgendaModel,
    request_id: AgendaRequestId,
    expected_generation: AgendaGeneration,
) -> AgendaTransition {
    let request = match current_request(state, request_id, expected_generation) {
        Ok(request) => request.clone(),
        Err(diagnostic) => return rejected(vec![diagnostic]),
    };
    state.load_state = AgendaLoadState::Canceled(request);
    accepted(
        Vec::new(),
        vec![AgendaEvent::LoadCanceled(request_id)],
        Vec::new(),
        vec![AgendaInvalidation::Projection, AgendaInvalidation::Render],
    )
}

fn current_request(
    state: &AgendaModel,
    request_id: AgendaRequestId,
    expected_generation: AgendaGeneration,
) -> Result<&AgendaLoadRequest, AgendaDiagnostic> {
    let AgendaLoadState::Loading(request) = &state.load_state else {
        return Err(AgendaDiagnostic::new(
            AgendaDiagnosticCode::StaleRequest,
            "no-current-request",
        ));
    };
    if request.request_id != request_id {
        return Err(AgendaDiagnostic::new(
            AgendaDiagnosticCode::StaleRequest,
            "request-id",
        ));
    }
    if request.expected_generation != expected_generation || expected_generation != state.generation
    {
        return Err(AgendaDiagnostic::new(
            AgendaDiagnosticCode::StaleGeneration,
            "generation",
        ));
    }
    Ok(request)
}

fn replace_today(state: &mut AgendaModel, today: Date) -> AgendaTransition {
    if state.today == today {
        return ignored();
    }
    state.today = today;
    accepted(
        Vec::new(),
        vec![AgendaEvent::TodayChanged(today)],
        Vec::new(),
        vec![AgendaInvalidation::Projection, AgendaInvalidation::Render],
    )
}

fn activate_selected(state: &mut AgendaModel) -> AgendaTransition {
    let Some(selected) = state.selected_item.clone() else {
        return rejected(vec![AgendaDiagnostic::new(
            AgendaDiagnosticCode::NoEligibleItem,
            "activation",
        )]);
    };
    if !projected_ids(state).contains(&selected) {
        return rejected(vec![AgendaDiagnostic::new(
            AgendaDiagnosticCode::UnknownItem,
            selected.as_str(),
        )]);
    }
    accepted(
        vec![AgendaIntent::ItemActivationProposed(selected.clone())],
        vec![AgendaEvent::ActivationProposed(selected)],
        Vec::new(),
        Vec::new(),
    )
}

fn validate_filter(filter: &FilterSpec, bounds: AgendaBounds) -> Result<(), AgendaDiagnostic> {
    let lists = [
        filter.statuses.as_slice(),
        filter.include_tags.as_slice(),
        filter.exclude_tags.as_slice(),
    ];
    if filter.text_query.len() > bounds.max_text_bytes
        || filter.priorities.len() > bounds.max_tags_per_item
        || lists.iter().any(|values| {
            values.len() > bounds.max_tags_per_item
                || values
                    .iter()
                    .any(|value| value.is_empty() || value.len() > bounds.max_text_bytes)
        })
    {
        Err(AgendaDiagnostic::new(
            AgendaDiagnosticCode::InvalidFilter,
            "filter",
        ))
    } else {
        Ok(())
    }
}

fn validate_items(
    items: &[AgendaItem],
    request: &AgendaLoadRequest,
    bounds: AgendaBounds,
) -> Result<(), Vec<AgendaDiagnostic>> {
    let mut diagnostics = Vec::new();
    if items.len() > bounds.max_items {
        diagnostics.push(AgendaDiagnostic::new(
            AgendaDiagnosticCode::CatalogTooLarge,
            "catalog",
        ));
    }
    let mut ids = BTreeSet::new();
    for item in items {
        if !ids.insert(item.id.clone()) {
            diagnostics.push(AgendaDiagnostic::new(
                AgendaDiagnosticCode::DuplicateItem,
                item.id.as_str(),
            ));
        }
        let strings_valid = !item.id.as_str().is_empty()
            && item.id.as_str().len() <= bounds.max_text_bytes
            && !item.title.is_empty()
            && item.title.len() <= bounds.max_text_bytes
            && item
                .status
                .as_ref()
                .is_none_or(|value| !value.is_empty() && value.len() <= bounds.max_text_bytes)
            && item
                .source_file
                .as_ref()
                .is_none_or(|value| !value.is_empty() && value.len() <= bounds.max_text_bytes)
            && item.tags.len() <= bounds.max_tags_per_item
            && item
                .tags
                .iter()
                .all(|tag| !tag.is_empty() && tag.len() <= bounds.max_text_bytes);
        let dates_valid = item.scheduled.is_some() || item.deadline.is_some();
        let in_range = item
            .scheduled
            .is_some_and(|date| request.range.contains(&date))
            || item
                .deadline
                .is_some_and(|date| request.range.contains(&date));
        let time_valid = match (item.time_start, item.time_end) {
            (Some(start), Some(end)) => start <= end,
            (None, Some(_)) => false,
            _ => true,
        };
        if !strings_valid || !dates_valid || !in_range || !time_valid {
            diagnostics.push(AgendaDiagnostic::new(
                AgendaDiagnosticCode::InvalidItem,
                item.id.as_str(),
            ));
        }
    }
    diagnostics.sort();
    diagnostics.dedup();
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}

fn repair_selection(state: &mut AgendaModel, old_position: Option<usize>) {
    let ids = projected_ids(state);
    if ids.is_empty() {
        state.selected_item = None;
        return;
    }
    if state
        .selected_item
        .as_ref()
        .is_some_and(|selected| ids.contains(selected))
    {
        return;
    }
    let index = old_position.unwrap_or(0).min(ids.len().saturating_sub(1));
    state.selected_item = Some(ids[index].clone());
}

fn projected_items(state: &AgendaModel) -> Vec<&AgendaItem> {
    let range = state.visible_range().ok();
    let mut items: Vec<_> = state
        .items
        .iter()
        .filter(|item| {
            range
                .and_then(|range| item.display_date_in(range))
                .is_some()
                && state.filter.matches(item)
        })
        .collect();
    items.sort_by(|left, right| compare_items(left, right, range));
    items
}

fn projected_ids(state: &AgendaModel) -> Vec<AgendaItemId> {
    projected_items(state)
        .into_iter()
        .map(|item| item.id.clone())
        .collect()
}

/// Orders items by the date they show on in `range` (see [`AgendaItem::display_date_in`]), then
/// by start time, priority and id.
fn compare_items(left: &AgendaItem, right: &AgendaItem, range: Option<DateRange>) -> Ordering {
    let shown_on = |item: &AgendaItem| {
        range
            .and_then(|range| item.display_date_in(range))
            .or_else(|| item.display_date())
    };
    shown_on(left)
        .cmp(&shown_on(right))
        .then_with(|| match (left.time_start, right.time_start) {
            (Some(left), Some(right)) => left.cmp(&right),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        })
        .then_with(|| match (left.priority, right.priority) {
            (Some(left), Some(right)) => left.cmp(&right),
            // An item without a priority ranks below every prioritized one (`Option`
            // would order `None` first).
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        })
        .then_with(|| left.id.cmp(&right.id))
}

fn visible_range(
    selected_date: Date,
    view_mode: ViewMode,
    week_start: WeekStart,
) -> Result<DateRange, AgendaDiagnostic> {
    let (start, end) = match view_mode {
        ViewMode::Day => (selected_date, selected_date.next_day()),
        ViewMode::Week => {
            let weekday = selected_date.weekday();
            let start_day = u32::from(week_start.day());
            let offset = (weekday + 7 - start_day) % 7;
            let start = selected_date.add_days(-i32::try_from(offset).expect("weekday fits i32"));
            (start, start.add_days(7))
        }
        ViewMode::Month => {
            let start = selected_date.first_of_month();
            (start, start.next_month().first_of_month())
        }
    };
    DateRange::new(start, end)
        .map_err(|_| AgendaDiagnostic::new(AgendaDiagnosticCode::InvalidRange, "visible-range"))
}

fn accepted(
    intents: Vec<AgendaIntent>,
    events: Vec<AgendaEvent>,
    mut diagnostics: Vec<AgendaDiagnostic>,
    mut invalidations: Vec<AgendaInvalidation>,
) -> AgendaTransition {
    diagnostics.sort();
    diagnostics.dedup();
    invalidations.sort();
    invalidations.dedup();
    AgendaTransition {
        kind: AgendaTransitionKind::Accepted,
        intents,
        events,
        diagnostics,
        invalidations,
    }
}

fn ignored() -> AgendaTransition {
    AgendaTransition {
        kind: AgendaTransitionKind::Ignored,
        intents: Vec::new(),
        events: Vec::new(),
        diagnostics: Vec::new(),
        invalidations: Vec::new(),
    }
}

fn rejected(mut diagnostics: Vec<AgendaDiagnostic>) -> AgendaTransition {
    diagnostics.sort();
    diagnostics.dedup();
    AgendaTransition {
        kind: AgendaTransitionKind::Rejected,
        intents: Vec::new(),
        events: Vec::new(),
        diagnostics,
        invalidations: Vec::new(),
    }
}

/// One projected agenda item without renderer geometry or application payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaItemProjection {
    /// Stable identity.
    pub id: AgendaItemId,
    /// Display date.
    pub date: Date,
    /// Bounded label.
    pub label: String,
    /// Optional start time.
    pub time_start: Option<crate::types::Time>,
    /// Whether this identity is selected.
    pub selected: bool,
    /// One-based position in the filtered visible set.
    pub position: usize,
    /// Total filtered visible set size.
    pub set_size: usize,
}

/// One date group in the immutable agenda projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaDayProjection {
    /// Group date.
    pub date: Date,
    /// Stable item identities in deterministic row order.
    pub item_ids: Vec<AgendaItemId>,
}

/// Semantic action exposed by the pure projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgendaAvailableAction {
    /// Move date focus toward the past.
    NavigatePrevious,
    /// Move date focus toward the future.
    NavigateNext,
    /// Refresh the current range.
    Refresh,
    /// Move stable item selection.
    MoveSelection,
    /// Propose activation of the selected identity.
    ActivateSelected,
}

/// Immutable agenda meaning consumed by renderers and accessibility adapters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaProjection {
    /// Current visible date range.
    pub range: DateRange,
    /// Caller-supplied current date.
    pub today: Date,
    /// Focused date.
    pub selected_date: Date,
    /// Current view mode.
    pub view_mode: ViewMode,
    /// Current catalog generation.
    pub generation: AgendaGeneration,
    /// Current load state.
    pub load_state: AgendaLoadState,
    /// Accepted filter facts.
    pub filter: FilterSpec,
    /// Stable selected identity.
    pub selected_item: Option<AgendaItemId>,
    /// One-based selected position in `items`.
    pub selected_position: Option<usize>,
    /// Grouped visible dates.
    pub days: Vec<AgendaDayProjection>,
    /// Deterministic filtered item rows and semantic collection facts.
    pub items: Vec<AgendaItemProjection>,
    /// Eligible semantic actions.
    pub actions: Vec<AgendaAvailableAction>,
    /// Stable diagnostics derived from accepted load state.
    pub diagnostics: Vec<AgendaDiagnostic>,
    /// Current caller or renderer work derived from accepted load state.
    pub invalidations: Vec<AgendaInvalidation>,
}

/// Builds immutable agenda meaning without renderer or application state.
pub fn project_agenda(state: &AgendaModel) -> Result<AgendaProjection, AgendaDiagnostic> {
    let range = state.visible_range()?;
    let projected = projected_items(state);
    let set_size = projected.len();
    let items: Vec<_> = projected
        .iter()
        .enumerate()
        .map(|(index, item)| AgendaItemProjection {
            id: item.id.clone(),
            date: item
                .display_date_in(range)
                .expect("accepted projected item has a display date"),
            label: item.title.clone(),
            time_start: item.time_start,
            selected: state.selected_item.as_ref() == Some(&item.id),
            position: index + 1,
            set_size,
        })
        .collect();
    let selected_position = items
        .iter()
        .position(|item| item.selected)
        .map(|index| index + 1);

    let mut days = Vec::new();
    let mut date = range.start();
    while date < range.end() {
        days.push(AgendaDayProjection {
            date,
            item_ids: items
                .iter()
                .filter(|item| item.date == date)
                .map(|item| item.id.clone())
                .collect(),
        });
        let next = date.next_day();
        if next == date {
            break;
        }
        date = next;
    }

    let mut actions = vec![
        AgendaAvailableAction::NavigatePrevious,
        AgendaAvailableAction::NavigateNext,
        AgendaAvailableAction::Refresh,
    ];
    if !items.is_empty() {
        actions.push(AgendaAvailableAction::MoveSelection);
    }
    if selected_position.is_some() {
        actions.push(AgendaAvailableAction::ActivateSelected);
    }
    let (diagnostics, invalidations) = match &state.load_state {
        AgendaLoadState::Idle => (Vec::new(), Vec::new()),
        AgendaLoadState::Loading(_) => (Vec::new(), vec![AgendaInvalidation::Load]),
        AgendaLoadState::Failed { message, .. } => (
            vec![AgendaDiagnostic::new(
                AgendaDiagnosticCode::LoadFailed,
                message,
            )],
            vec![AgendaInvalidation::Projection, AgendaInvalidation::Render],
        ),
        AgendaLoadState::Canceled(_) => (
            Vec::new(),
            vec![AgendaInvalidation::Projection, AgendaInvalidation::Render],
        ),
    };

    Ok(AgendaProjection {
        range,
        today: state.today,
        selected_date: state.selected_date,
        view_mode: state.view_mode,
        generation: state.generation,
        load_state: state.load_state.clone(),
        filter: state.filter.clone(),
        selected_item: state.selected_item.clone(),
        selected_position,
        days,
        items,
        actions,
        diagnostics,
        invalidations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Priority, Time};

    fn date(year: i32, month: u32, day: u32) -> Date {
        Date::new(year, month, day).unwrap()
    }

    fn item(id: &str, date: Date) -> AgendaItem {
        AgendaItem {
            id: AgendaItemId::new(id.into()).unwrap(),
            title: id.into(),
            status: Some("TODO".into()),
            priority: Some(Priority::new_unchecked('B')),
            tags: vec!["work".into()],
            scheduled: Some(date),
            deadline: None,
            time_start: Some(Time::new(9, 0).unwrap()),
            time_end: Some(Time::new(10, 0).unwrap()),
            source_file: None,
            source_line: None,
        }
    }

    fn model() -> AgendaModel {
        AgendaModel::new(
            date(2026, 3, 26),
            WeekStart::MONDAY,
            AgendaBounds::default(),
        )
    }

    fn request(model: &mut AgendaModel) -> AgendaLoadRequest {
        let transition = reduce_agenda(model, AgendaMessage::Refresh);
        assert_eq!(transition.kind, AgendaTransitionKind::Accepted);
        match &transition.intents[0] {
            AgendaIntent::LoadRequested(request) => request.clone(),
            AgendaIntent::ItemActivationProposed(_) => panic!("expected load request"),
        }
    }

    fn load(model: &mut AgendaModel, items: Vec<AgendaItem>) -> AgendaTransition {
        let request = request(model);
        reduce_agenda(
            model,
            AgendaMessage::ItemsLoaded {
                request_id: request.request_id,
                expected_generation: request.expected_generation,
                items,
            },
        )
    }

    // r[verify agenda_update.model.scenario]
    #[test]
    fn invalid_and_duplicate_catalogs_preserve_accepted_state() {
        let mut model = model();
        assert_eq!(
            load(&mut model, vec![item("one", date(2026, 3, 26))]).kind,
            AgendaTransitionKind::Accepted
        );
        let accepted = model.clone();
        let request = request(&mut model);
        let loading = model.clone();
        let transition = reduce_agenda(
            &mut model,
            AgendaMessage::ItemsLoaded {
                request_id: request.request_id,
                expected_generation: request.expected_generation,
                items: vec![
                    item("duplicate", date(2026, 3, 26)),
                    item("duplicate", date(2026, 3, 26)),
                ],
            },
        );
        assert_eq!(transition.kind, AgendaTransitionKind::Rejected);
        assert_eq!(model, loading);
        assert_eq!(model.items, accepted.items);
        assert_eq!(model.selected_item, accepted.selected_item);
    }

    #[test]
    fn item_and_filter_bounds_reject_without_partial_mutation() {
        let bounds = AgendaBounds::new(1, 8, 1).unwrap();
        let mut model = AgendaModel::new(date(2026, 3, 26), WeekStart::MONDAY, bounds);
        let request = request(&mut model);
        let loading = model.clone();
        let transition = reduce_agenda(
            &mut model,
            AgendaMessage::ItemsLoaded {
                request_id: request.request_id,
                expected_generation: request.expected_generation,
                items: vec![
                    item("one", date(2026, 3, 26)),
                    item("two", date(2026, 3, 26)),
                ],
            },
        );
        assert_eq!(transition.kind, AgendaTransitionKind::Rejected);
        assert_eq!(model, loading);

        let oversized_filter = FilterSpec {
            text_query: "more-than-eight".into(),
            ..FilterSpec::default()
        };
        let transition = reduce_agenda(&mut model, AgendaMessage::SetFilter(oversized_filter));
        assert_eq!(transition.kind, AgendaTransitionKind::Rejected);
        assert_eq!(model, loading);
    }

    // r[verify agenda_update.reducer.scenario]
    #[test]
    fn navigation_returns_generation_bound_load_request() {
        let mut model = model();
        let transition = reduce_agenda(
            &mut model,
            AgendaMessage::Navigate(AgendaNavigation::NextDay),
        );
        let AgendaIntent::LoadRequested(request) = &transition.intents[0] else {
            panic!("expected load request");
        };
        assert_eq!(request.expected_generation, AgendaGeneration::INITIAL);
        assert_eq!(request.range.start(), date(2026, 3, 27));
        assert_eq!(model.selected_date(), date(2026, 3, 27));
    }

    // r[verify agenda_update.load_boundary.scenario]
    #[test]
    fn stale_canceled_and_out_of_order_results_do_not_replace_catalog() {
        let mut model = model();
        load(&mut model, vec![item("accepted", date(2026, 3, 26))]);
        let request = request(&mut model);
        let loading = model.clone();
        let stale = reduce_agenda(
            &mut model,
            AgendaMessage::ItemsLoaded {
                request_id: AgendaRequestId::new(request.request_id.get() + 1),
                expected_generation: request.expected_generation,
                items: vec![item("stale", date(2026, 3, 26))],
            },
        );
        assert_eq!(stale.kind, AgendaTransitionKind::Rejected);
        assert_eq!(model, loading);
        let canceled = reduce_agenda(
            &mut model,
            AgendaMessage::LoadCanceled {
                request_id: request.request_id,
                expected_generation: request.expected_generation,
            },
        );
        assert_eq!(canceled.kind, AgendaTransitionKind::Accepted);
        let after_cancel = model.clone();
        let late = reduce_agenda(
            &mut model,
            AgendaMessage::ItemsLoaded {
                request_id: request.request_id,
                expected_generation: request.expected_generation,
                items: vec![item("late", date(2026, 3, 26))],
            },
        );
        assert_eq!(late.kind, AgendaTransitionKind::Rejected);
        assert_eq!(model, after_cancel);
        assert_eq!(model.items()[0].id.as_str(), "accepted");
    }

    // r[verify agenda_update.projection.scenario]
    #[test]
    fn selection_follows_identity_across_filter_and_reorder() {
        let mut model = model();
        let mut first = item("first", date(2026, 3, 26));
        first.time_start = Some(Time::new(11, 0).unwrap());
        first.time_end = Some(Time::new(12, 0).unwrap());
        let second = item("second", date(2026, 3, 26));
        load(&mut model, vec![first.clone(), second.clone()]);
        let _ = reduce_agenda(&mut model, AgendaMessage::SelectItem(first.id.clone()));
        load(&mut model, vec![second, first]);
        let projection = project_agenda(&model).unwrap();
        assert_eq!(
            projection.selected_item,
            Some(AgendaItemId::new("first".into()).unwrap())
        );
        assert_eq!(projection.selected_position, Some(2));
    }

    #[test]
    fn projection_reports_filter_empty_loading_and_failure_facts() {
        let mut model = model();
        load(
            &mut model,
            vec![
                item("visible", date(2026, 3, 26)),
                item("hidden", date(2026, 3, 26)),
            ],
        );
        let transition = reduce_agenda(
            &mut model,
            AgendaMessage::SetFilter(FilterSpec {
                text_query: "visible".into(),
                ..FilterSpec::default()
            }),
        );
        let AgendaIntent::LoadRequested(request) = &transition.intents[0] else {
            panic!("expected load request");
        };
        let loading = project_agenda(&model).unwrap();
        assert_eq!(loading.items.len(), 1);
        assert_eq!(loading.items[0].id.as_str(), "visible");
        assert_eq!(loading.invalidations, vec![AgendaInvalidation::Load]);

        let request = request.clone();
        let _ = reduce_agenda(
            &mut model,
            AgendaMessage::LoadFailed {
                request_id: request.request_id,
                expected_generation: request.expected_generation,
                message: "offline".into(),
            },
        );
        let failed = project_agenda(&model).unwrap();
        assert_eq!(failed.diagnostics[0].code, AgendaDiagnosticCode::LoadFailed);

        let empty = AgendaModel::new(
            date(2026, 3, 26),
            WeekStart::MONDAY,
            AgendaBounds::default(),
        );
        assert!(project_agenda(&empty).unwrap().items.is_empty());
    }

    // r[verify agenda_update.selection_authority.scenario]
    // r[verify agenda_update.boundary.scenario]
    #[test]
    fn activation_returns_identity_only_and_never_mutates_catalog() {
        let mut model = model();
        load(&mut model, vec![item("open-me", date(2026, 3, 26))]);
        let accepted = model.clone();
        let transition = reduce_agenda(&mut model, AgendaMessage::ActivateSelected);
        assert_eq!(transition.kind, AgendaTransitionKind::Accepted);
        assert_eq!(
            transition.intents,
            vec![AgendaIntent::ItemActivationProposed(
                AgendaItemId::new("open-me".into()).unwrap()
            )]
        );
        assert_eq!(model, accepted);
    }

    #[test]
    fn failure_and_malformed_items_preserve_catalog() {
        let mut model = model();
        load(&mut model, vec![item("accepted", date(2026, 3, 26))]);
        let failed_request = request(&mut model);
        let transition = reduce_agenda(
            &mut model,
            AgendaMessage::LoadFailed {
                request_id: failed_request.request_id,
                expected_generation: failed_request.expected_generation,
                message: "offline".into(),
            },
        );
        assert_eq!(transition.kind, AgendaTransitionKind::Accepted);
        assert_eq!(model.items()[0].id.as_str(), "accepted");

        let request = request(&mut model);
        let mut malformed = item("malformed", date(2026, 3, 26));
        malformed.time_start = None;
        malformed.time_end = Some(Time::new(10, 0).unwrap());
        let transition = reduce_agenda(
            &mut model,
            AgendaMessage::ItemsLoaded {
                request_id: request.request_id,
                expected_generation: request.expected_generation,
                items: vec![malformed],
            },
        );
        assert_eq!(transition.kind, AgendaTransitionKind::Rejected);
        assert_eq!(model.items()[0].id.as_str(), "accepted");
    }

    #[test]
    fn week_start_and_date_limits_are_explicit() {
        let sunday = WeekStart::new(6).unwrap();
        let mut model = AgendaModel::new(date(2026, 3, 26), sunday, AgendaBounds::default());
        let _ = reduce_agenda(&mut model, AgendaMessage::SetView(ViewMode::Week));
        assert_eq!(model.visible_range().unwrap().start(), date(2026, 3, 22));
        assert!(WeekStart::new(7).is_err());

        let mut maximum = AgendaModel::new(
            date(9_999, 12, 31),
            WeekStart::MONDAY,
            AgendaBounds::default(),
        );
        let before = maximum.clone();
        let transition = reduce_agenda(&mut maximum, AgendaMessage::Refresh);
        assert_eq!(transition.kind, AgendaTransitionKind::Rejected);
        assert_eq!(maximum, before);
    }

    #[test]
    fn an_item_accepted_for_its_deadline_alone_is_projected_on_that_date() {
        let today = date(2026, 3, 26);
        let mut model = model();
        // Scheduled last week, due today: the load contract accepts it for either date.
        let mut due = item("due", date(2026, 3, 20));
        due.deadline = Some(today);
        let earlier = item("earlier", today);
        assert_eq!(
            load(&mut model, vec![due, earlier]).kind,
            AgendaTransitionKind::Accepted
        );

        assert_eq!(model.items().len(), 2);
        let ids: Vec<&str> = model
            .items_for_date(today)
            .iter()
            .map(|item| item.id.as_str())
            .collect();
        assert_eq!(ids, ["due", "earlier"], "ordered by id on the shared date");
        let projection = project_agenda(&model).expect("valid day range");
        assert_eq!(projection.items.len(), 2);
        assert!(model.selected_item().is_some());
        assert!(projection.items.iter().all(|shown| shown.date == today));
    }
}
