//! Renderer-neutral bounded time-input model, reducer, and projection.

use crate::validated_values::ClockTime;

// r[impl time_input_model.model]
// r[impl time_input_model.reducer]
// r[impl time_input_model.policy]
// r[impl time_input_model.projection]
// r[impl time_input_model.boundary]

const MAX_DRAFT_BYTES: usize = 2;
const MAX_DIAGNOSTIC_SUBJECT_BYTES: usize = 64;

/// Stable semantic role of one editable time field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TimeFieldRole {
    /// Hour in the range `0..=23`.
    Hour,
    /// Minute in the range `0..=59`.
    Minute,
}

impl TimeFieldRole {
    const fn next(self) -> Self {
        Self::Minute
    }

    const fn previous(self) -> Self {
        Self::Hour
    }
}

/// Policy for valid candidate reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCommitPolicy {
    /// Report a candidate only after `RequestCommit`.
    Explicit,
    /// Report a candidate after each semantic edit that forms a valid time.
    ProposeWhenValid,
}

/// Explicit shared time-input behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeInputPolicy {
    /// Candidate reporting policy.
    pub commit: TimeCommitPolicy,
}

impl Default for TimeInputPolicy {
    fn default() -> Self {
        Self {
            commit: TimeCommitPolicy::Explicit,
        }
    }
}

/// Accepted time and bounded draft state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeInputModel {
    accepted: ClockTime,
    hour_draft: String,
    minute_draft: String,
    active: TimeFieldRole,
    generation: u64,
    pending_terminal_digit: Option<TimeFieldRole>,
    policy: TimeInputPolicy,
}

impl TimeInputModel {
    /// Constructs a model from one caller-controlled accepted value.
    #[must_use]
    pub fn new(accepted: ClockTime, generation: u64, policy: TimeInputPolicy) -> Self {
        Self {
            accepted,
            hour_draft: format!("{:02}", accepted.hour()),
            minute_draft: format!("{:02}", accepted.minute()),
            active: TimeFieldRole::Hour,
            generation,
            pending_terminal_digit: None,
            policy,
        }
    }

    /// Returns the caller-controlled accepted value.
    pub const fn accepted(&self) -> ClockTime {
        self.accepted
    }

    /// Returns the accepted input generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns the active stable field role.
    #[must_use]
    pub const fn active(&self) -> TimeFieldRole {
        self.active
    }

    /// Returns one bounded draft.
    #[must_use]
    pub fn draft(&self, field: TimeFieldRole) -> &str {
        match field {
            TimeFieldRole::Hour => &self.hour_draft,
            TimeFieldRole::Minute => &self.minute_draft,
        }
    }

    /// Returns explicit candidate reporting policy.
    #[must_use]
    pub const fn policy(&self) -> TimeInputPolicy {
        self.policy
    }

    /// Returns a valid candidate when both drafts parse atomically.
    #[must_use]
    pub fn candidate(&self) -> Option<ClockTime> {
        candidate(&self.hour_draft, &self.minute_draft)
    }
}

/// Semantic field movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeFieldMovement {
    /// Move to the next field in stable order.
    Next,
    /// Move to the previous field in stable order.
    Previous,
}

/// Renderer-neutral time-input message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeInputMessage {
    /// Observe focus on one field.
    Focus {
        /// Stable field role.
        field: TimeFieldRole,
        /// Generation observed by the adapter.
        expected_generation: u64,
    },
    /// Replace one browser or accessibility draft.
    ReplaceDraft {
        /// Stable field role.
        field: TimeFieldRole,
        /// Candidate draft with at most two ASCII digits.
        draft: String,
        /// Generation observed by the adapter.
        expected_generation: u64,
    },
    /// Enter one terminal digit in the active field.
    Digit {
        /// Decimal digit.
        digit: u8,
        /// Generation observed by the adapter.
        expected_generation: u64,
    },
    /// Increment the active field with wrap arithmetic.
    Increment {
        /// Generation observed by the adapter.
        expected_generation: u64,
    },
    /// Decrement the active field with wrap arithmetic.
    Decrement {
        /// Generation observed by the adapter.
        expected_generation: u64,
    },
    /// Move focus in stable field order; a move past either end is ignored
    /// without discarding an unfinished terminal digit sequence.
    MoveField {
        /// Direction in stable field order.
        movement: TimeFieldMovement,
        /// Generation observed by the adapter.
        expected_generation: u64,
    },
    /// Validate both drafts and propose the candidate to the caller.
    RequestCommit {
        /// Generation observed by the adapter.
        expected_generation: u64,
    },
    /// Commit one caller-accepted candidate.
    Commit {
        /// Caller-accepted value, which must match current valid drafts.
        value: ClockTime,
        /// Generation observed by the caller.
        expected_generation: u64,
    },
    /// Restore both drafts from the accepted value.
    Cancel {
        /// Generation observed by the adapter.
        expected_generation: u64,
    },
    /// Atomically replace the controlled value with a newer generation.
    ReplaceExternal {
        /// New caller-controlled accepted value.
        value: ClockTime,
        /// New generation, which must be greater than the current generation.
        generation: u64,
    },
    /// Replace candidate reporting policy against current generation.
    ReplacePolicy {
        /// New explicit policy.
        policy: TimeInputPolicy,
        /// Generation observed by the caller.
        expected_generation: u64,
    },
}

/// Typed output that requires adapter or caller handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInputIntent {
    /// Ask the caller to accept or reject one valid value.
    TimeChangeProposed(ClockTime),
    /// Report that an explicit caller commit changed accepted state.
    TimeCommitted(ClockTime),
    /// Ask a renderer adapter to focus one field.
    FocusRequested(TimeFieldRole),
    /// Report semantic cancellation without executing a callback.
    Cancelled,
}

/// Ordered accepted transition event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeInputEvent {
    /// Active field changed.
    FocusChanged(TimeFieldRole),
    /// One draft changed.
    DraftChanged(TimeFieldRole, String),
    /// A valid candidate was proposed.
    CandidateProposed(ClockTime),
    /// Accepted value changed after explicit caller commit.
    ValueCommitted(ClockTime),
    /// Drafts were restored from accepted state.
    DraftsRestored,
    /// External caller value replaced accepted state.
    ExternalValueReplaced(ClockTime),
    /// Policy changed.
    PolicyChanged,
}

/// Transition classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInputTransitionKind {
    /// State or a typed proposal changed.
    Accepted,
    /// The valid message changed no state.
    Ignored,
    /// The message was rejected and state was preserved.
    Rejected,
}

/// Stable diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TimeInputDiagnosticCode {
    /// Message generation differs from accepted generation.
    StaleGeneration,
    /// External replacement generation is not newer.
    NonMonotonicGeneration,
    /// Draft is oversized or contains a non-ASCII digit.
    MalformedDraft,
    /// Complete numeric draft is outside its field range.
    DraftOutOfRange,
    /// Terminal digit is outside `0..=9`.
    InvalidDigit,
    /// Both drafts do not form a valid candidate.
    InvalidCandidate,
    /// Caller commit value differs from current valid drafts.
    CandidateMismatch,
    /// Accepted generation cannot advance.
    GenerationExhausted,
}

/// One deterministic bounded diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeInputDiagnostic {
    /// Stable machine-readable code.
    pub code: TimeInputDiagnosticCode,
    /// Bounded field or value subject.
    pub subject: String,
}

impl TimeInputDiagnostic {
    fn new(code: TimeInputDiagnosticCode, subject: &str) -> Self {
        Self {
            code,
            subject: subject.chars().take(MAX_DIAGNOSTIC_SUBJECT_BYTES).collect(),
        }
    }
}

/// Complete deterministic time-input transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeInputTransition {
    /// Accepted, ignored, or rejected classification.
    pub kind: TimeInputTransitionKind,
    /// Ordered caller or renderer outputs.
    pub intents: Vec<TimeInputIntent>,
    /// Ordered accepted events.
    pub events: Vec<TimeInputEvent>,
    /// Stable diagnostics.
    pub diagnostics: Vec<TimeInputDiagnostic>,
}

/// Applies one semantic message while preserving state on rejection.
#[must_use]
pub fn reduce_time_input(
    state: &mut TimeInputModel,
    message: TimeInputMessage,
) -> TimeInputTransition {
    match message {
        TimeInputMessage::Focus {
            field,
            expected_generation,
        } => focus(state, field, expected_generation),
        TimeInputMessage::ReplaceDraft {
            field,
            draft,
            expected_generation,
        } => replace_draft(state, field, draft, expected_generation),
        TimeInputMessage::Digit {
            digit,
            expected_generation,
        } => enter_digit(state, digit, expected_generation),
        TimeInputMessage::Increment {
            expected_generation,
        } => arithmetic(state, true, expected_generation),
        TimeInputMessage::Decrement {
            expected_generation,
        } => arithmetic(state, false, expected_generation),
        TimeInputMessage::MoveField {
            movement,
            expected_generation,
        } => move_field(state, movement, expected_generation),
        TimeInputMessage::RequestCommit {
            expected_generation,
        } => request_commit(state, expected_generation),
        TimeInputMessage::Commit {
            value,
            expected_generation,
        } => commit(state, value, expected_generation),
        TimeInputMessage::Cancel {
            expected_generation,
        } => cancel(state, expected_generation),
        TimeInputMessage::ReplaceExternal { value, generation } => {
            replace_external(state, value, generation)
        }
        TimeInputMessage::ReplacePolicy {
            policy,
            expected_generation,
        } => replace_policy(state, policy, expected_generation),
    }
}

fn check_generation(
    state: &TimeInputModel,
    expected_generation: u64,
) -> Result<(), TimeInputTransition> {
    if expected_generation == state.generation {
        Ok(())
    } else {
        Err(rejected(
            TimeInputDiagnosticCode::StaleGeneration,
            "generation",
        ))
    }
}

fn focus(
    state: &mut TimeInputModel,
    field: TimeFieldRole,
    expected_generation: u64,
) -> TimeInputTransition {
    if let Err(transition) = check_generation(state, expected_generation) {
        return transition;
    }
    if state.active == field {
        return ignored();
    }
    state.active = field;
    state.pending_terminal_digit = None;
    accepted(
        Vec::new(),
        vec![TimeInputEvent::FocusChanged(field)],
        Vec::new(),
    )
}

fn replace_draft(
    state: &mut TimeInputModel,
    field: TimeFieldRole,
    draft: String,
    expected_generation: u64,
) -> TimeInputTransition {
    if let Err(transition) = check_generation(state, expected_generation) {
        return transition;
    }
    if !draft_is_bounded(&draft) {
        return rejected(TimeInputDiagnosticCode::MalformedDraft, field_name(field));
    }
    if state.draft(field) == draft {
        return ignored();
    }
    set_draft(state, field, draft.clone());
    state.pending_terminal_digit = None;
    let diagnostics = draft_diagnostics(state, field);
    let (intents, mut events) = proposal_for_policy(state);
    events.insert(0, TimeInputEvent::DraftChanged(field, draft));
    accepted(intents, events, diagnostics)
}

fn enter_digit(
    state: &mut TimeInputModel,
    digit: u8,
    expected_generation: u64,
) -> TimeInputTransition {
    if let Err(transition) = check_generation(state, expected_generation) {
        return transition;
    }
    if digit > 9 {
        return rejected(TimeInputDiagnosticCode::InvalidDigit, "digit");
    }
    let field = state.active;
    let second = state.pending_terminal_digit == Some(field);
    let draft = if second {
        format!("{}{}", state.draft(field), digit)
    } else {
        digit.to_string()
    };
    set_draft(state, field, draft.clone());
    state.pending_terminal_digit = if second { None } else { Some(field) };

    let mut intents = Vec::new();
    let mut events = vec![TimeInputEvent::DraftChanged(field, draft)];
    let diagnostics = draft_diagnostics(state, field);
    if second {
        if field == TimeFieldRole::Hour {
            state.active = TimeFieldRole::Minute;
            intents.push(TimeInputIntent::FocusRequested(TimeFieldRole::Minute));
            events.push(TimeInputEvent::FocusChanged(TimeFieldRole::Minute));
        }
        let (proposal_intents, proposal_events) = proposal_for_policy(state);
        intents.extend(proposal_intents);
        events.extend(proposal_events);
    }
    accepted(intents, events, diagnostics)
}

fn arithmetic(
    state: &mut TimeInputModel,
    increment: bool,
    expected_generation: u64,
) -> TimeInputTransition {
    if let Err(transition) = check_generation(state, expected_generation) {
        return transition;
    }
    let field = state.active;
    let current = parsed_component(state.draft(field), field).unwrap_or_else(|| match field {
        TimeFieldRole::Hour => state.accepted.hour(),
        TimeFieldRole::Minute => state.accepted.minute(),
    });
    let maximum = field_maximum(field);
    let next = if increment {
        if current == maximum { 0 } else { current + 1 }
    } else if current == 0 {
        maximum
    } else {
        current - 1
    };
    let draft = format!("{next:02}");
    set_draft(state, field, draft.clone());
    state.pending_terminal_digit = None;
    let (intents, mut events) = proposal_for_policy(state);
    events.insert(0, TimeInputEvent::DraftChanged(field, draft));
    accepted(intents, events, Vec::new())
}

fn move_field(
    state: &mut TimeInputModel,
    movement: TimeFieldMovement,
    expected_generation: u64,
) -> TimeInputTransition {
    if let Err(transition) = check_generation(state, expected_generation) {
        return transition;
    }
    let field = match movement {
        TimeFieldMovement::Next => state.active.next(),
        TimeFieldMovement::Previous => state.active.previous(),
    };
    if field == state.active {
        return ignored();
    }
    state.pending_terminal_digit = None;
    state.active = field;
    accepted(
        vec![TimeInputIntent::FocusRequested(field)],
        vec![TimeInputEvent::FocusChanged(field)],
        Vec::new(),
    )
}

fn request_commit(state: &TimeInputModel, expected_generation: u64) -> TimeInputTransition {
    if let Err(transition) = check_generation(state, expected_generation) {
        return transition;
    }
    let Some(candidate) = state.candidate() else {
        return rejected(TimeInputDiagnosticCode::InvalidCandidate, "time");
    };
    proposal(candidate)
}

fn commit(
    state: &mut TimeInputModel,
    value: ClockTime,
    expected_generation: u64,
) -> TimeInputTransition {
    if let Err(transition) = check_generation(state, expected_generation) {
        return transition;
    }
    if state.candidate() != Some(value) {
        return rejected(TimeInputDiagnosticCode::CandidateMismatch, "time");
    }
    if state.accepted == value {
        // The value does not change, but committing it still ends the entry: leaving the
        // half-typed "9" and its pending digit made the next key extend it ("9" then "1" gave
        // an out-of-range "91"), unlike committing a different value.
        let mut events = Vec::new();
        for (role, draft, text) in [
            (
                TimeFieldRole::Hour,
                &mut state.hour_draft,
                format!("{:02}", value.hour()),
            ),
            (
                TimeFieldRole::Minute,
                &mut state.minute_draft,
                format!("{:02}", value.minute()),
            ),
        ] {
            if *draft != text {
                draft.clone_from(&text);
                events.push(TimeInputEvent::DraftChanged(role, text));
            }
        }
        let was_pending = state.pending_terminal_digit.take().is_some();
        if events.is_empty() && !was_pending {
            return ignored();
        }
        return accepted(Vec::new(), events, Vec::new());
    }
    let Some(generation) = state.generation.checked_add(1) else {
        return rejected(TimeInputDiagnosticCode::GenerationExhausted, "generation");
    };
    state.accepted = value;
    state.generation = generation;
    state.hour_draft = format!("{:02}", value.hour());
    state.minute_draft = format!("{:02}", value.minute());
    state.pending_terminal_digit = None;
    accepted(
        vec![TimeInputIntent::TimeCommitted(value)],
        vec![TimeInputEvent::ValueCommitted(value)],
        Vec::new(),
    )
}

fn cancel(state: &mut TimeInputModel, expected_generation: u64) -> TimeInputTransition {
    if let Err(transition) = check_generation(state, expected_generation) {
        return transition;
    }
    let hour = format!("{:02}", state.accepted.hour());
    let minute = format!("{:02}", state.accepted.minute());
    let changed = state.hour_draft != hour || state.minute_draft != minute;
    state.hour_draft = hour;
    state.minute_draft = minute;
    state.pending_terminal_digit = None;
    if !changed {
        return accepted(vec![TimeInputIntent::Cancelled], Vec::new(), Vec::new());
    }
    accepted(
        vec![TimeInputIntent::Cancelled],
        vec![TimeInputEvent::DraftsRestored],
        Vec::new(),
    )
}

fn replace_external(
    state: &mut TimeInputModel,
    value: ClockTime,
    generation: u64,
) -> TimeInputTransition {
    if generation <= state.generation {
        return rejected(
            TimeInputDiagnosticCode::NonMonotonicGeneration,
            "generation",
        );
    }
    state.accepted = value;
    state.generation = generation;
    state.hour_draft = format!("{:02}", value.hour());
    state.minute_draft = format!("{:02}", value.minute());
    state.pending_terminal_digit = None;
    accepted(
        Vec::new(),
        vec![TimeInputEvent::ExternalValueReplaced(value)],
        Vec::new(),
    )
}

fn replace_policy(
    state: &mut TimeInputModel,
    policy: TimeInputPolicy,
    expected_generation: u64,
) -> TimeInputTransition {
    if let Err(transition) = check_generation(state, expected_generation) {
        return transition;
    }
    if state.policy == policy {
        return ignored();
    }
    state.policy = policy;
    accepted(Vec::new(), vec![TimeInputEvent::PolicyChanged], Vec::new())
}

fn proposal_for_policy(state: &TimeInputModel) -> (Vec<TimeInputIntent>, Vec<TimeInputEvent>) {
    if state.policy.commit == TimeCommitPolicy::ProposeWhenValid
        && let Some(candidate) = state.candidate()
    {
        return (
            vec![TimeInputIntent::TimeChangeProposed(candidate)],
            vec![TimeInputEvent::CandidateProposed(candidate)],
        );
    }
    (Vec::new(), Vec::new())
}

fn proposal(candidate: ClockTime) -> TimeInputTransition {
    accepted(
        vec![TimeInputIntent::TimeChangeProposed(candidate)],
        vec![TimeInputEvent::CandidateProposed(candidate)],
        Vec::new(),
    )
}

fn draft_diagnostics(state: &TimeInputModel, field: TimeFieldRole) -> Vec<TimeInputDiagnostic> {
    let draft = state.draft(field);
    if draft.is_empty() || parsed_component(draft, field).is_some() {
        Vec::new()
    } else {
        vec![TimeInputDiagnostic::new(
            TimeInputDiagnosticCode::DraftOutOfRange,
            field_name(field),
        )]
    }
}

fn draft_is_bounded(draft: &str) -> bool {
    draft.len() <= MAX_DRAFT_BYTES && draft.bytes().all(|byte| byte.is_ascii_digit())
}

fn parsed_component(draft: &str, field: TimeFieldRole) -> Option<u8> {
    if draft.is_empty() || !draft_is_bounded(draft) {
        return None;
    }
    let value = draft.parse::<u8>().ok()?;
    (value <= field_maximum(field)).then_some(value)
}

fn candidate(hour: &str, minute: &str) -> Option<ClockTime> {
    ClockTime::new(
        parsed_component(hour, TimeFieldRole::Hour)?,
        parsed_component(minute, TimeFieldRole::Minute)?,
    )
    .ok()
}

const fn field_maximum(field: TimeFieldRole) -> u8 {
    match field {
        TimeFieldRole::Hour => 23,
        TimeFieldRole::Minute => 59,
    }
}

const fn field_name(field: TimeFieldRole) -> &'static str {
    match field {
        TimeFieldRole::Hour => "hour",
        TimeFieldRole::Minute => "minute",
    }
}

fn set_draft(state: &mut TimeInputModel, field: TimeFieldRole, draft: String) {
    match field {
        TimeFieldRole::Hour => state.hour_draft = draft,
        TimeFieldRole::Minute => state.minute_draft = draft,
    }
}

fn accepted(
    intents: Vec<TimeInputIntent>,
    events: Vec<TimeInputEvent>,
    mut diagnostics: Vec<TimeInputDiagnostic>,
) -> TimeInputTransition {
    diagnostics.sort();
    diagnostics.dedup();
    TimeInputTransition {
        kind: TimeInputTransitionKind::Accepted,
        intents,
        events,
        diagnostics,
    }
}

fn ignored() -> TimeInputTransition {
    TimeInputTransition {
        kind: TimeInputTransitionKind::Ignored,
        intents: Vec::new(),
        events: Vec::new(),
        diagnostics: Vec::new(),
    }
}

fn rejected(code: TimeInputDiagnosticCode, subject: &str) -> TimeInputTransition {
    TimeInputTransition {
        kind: TimeInputTransitionKind::Rejected,
        intents: Vec::new(),
        events: Vec::new(),
        diagnostics: vec![TimeInputDiagnostic::new(code, subject)],
    }
}

/// Eligible semantic action on one projected field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInputAction {
    /// Replace bounded draft text.
    Edit,
    /// Increment with wrap arithmetic.
    Increment,
    /// Decrement with wrap arithmetic.
    Decrement,
    /// Request atomic candidate validation.
    Commit,
    /// Restore drafts from accepted state.
    Cancel,
    /// Request renderer-owned focus.
    Focus,
}

/// Validation state of one projected draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeDraftValidity {
    /// Empty draft is incomplete but bounded.
    Empty,
    /// Numeric draft is in range.
    Valid,
    /// Numeric draft is outside its field range.
    OutOfRange,
}

/// One named projected part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeInputPart {
    /// Editable hour or minute field.
    Field {
        /// Stable role.
        role: TimeFieldRole,
        /// Current bounded draft label.
        label: String,
        /// Accepted numeric component.
        accepted_value: u8,
        /// Whether this field is active.
        active: bool,
        /// Shared draft validity.
        validity: TimeDraftValidity,
        /// Whether the draft contains a complete numeric candidate.
        complete: bool,
        /// Shared semantic actions.
        actions: Vec<TimeInputAction>,
    },
    /// Stable relationship separator between hour and minute.
    Separator {
        /// Separator label.
        label: &'static str,
        /// Role before the separator.
        before: TimeFieldRole,
        /// Role after the separator.
        after: TimeFieldRole,
    },
}

/// Immutable shared time-input meaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeInputProjection {
    /// Caller-controlled accepted value.
    pub accepted: ClockTime,
    /// Valid atomic draft candidate.
    pub candidate: Option<ClockTime>,
    /// Accepted generation.
    pub generation: u64,
    /// Active stable field role.
    pub active: TimeFieldRole,
    /// Hour, separator, and minute parts in stable order.
    pub parts: Vec<TimeInputPart>,
    /// Control-level actions.
    pub actions: Vec<TimeInputAction>,
}

/// Projects stable parts, validity, actions, focus, and relationships.
#[must_use]
pub fn project_time_input(state: &TimeInputModel) -> TimeInputProjection {
    let candidate = state.candidate();
    let mut actions = vec![TimeInputAction::Cancel];
    if candidate.is_some() {
        actions.push(TimeInputAction::Commit);
    }
    TimeInputProjection {
        accepted: state.accepted,
        candidate,
        generation: state.generation,
        active: state.active,
        parts: vec![
            project_field(state, TimeFieldRole::Hour),
            TimeInputPart::Separator {
                label: ":",
                before: TimeFieldRole::Hour,
                after: TimeFieldRole::Minute,
            },
            project_field(state, TimeFieldRole::Minute),
        ],
        actions,
    }
}

fn project_field(state: &TimeInputModel, role: TimeFieldRole) -> TimeInputPart {
    let draft = state.draft(role);
    let parsed = parsed_component(draft, role);
    let validity = if draft.is_empty() {
        TimeDraftValidity::Empty
    } else if parsed.is_some() {
        TimeDraftValidity::Valid
    } else {
        TimeDraftValidity::OutOfRange
    };
    TimeInputPart::Field {
        role,
        label: draft.to_owned(),
        accepted_value: match role {
            TimeFieldRole::Hour => state.accepted.hour(),
            TimeFieldRole::Minute => state.accepted.minute(),
        },
        active: state.active == role,
        validity,
        complete: parsed.is_some(),
        actions: vec![
            TimeInputAction::Edit,
            TimeInputAction::Increment,
            TimeInputAction::Decrement,
            TimeInputAction::Focus,
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(hour: u8, minute: u8) -> ClockTime {
        ClockTime::new(hour, minute).unwrap()
    }

    fn model(policy: TimeCommitPolicy) -> TimeInputModel {
        TimeInputModel::new(time(14, 30), 7, TimeInputPolicy { commit: policy })
    }

    // r[verify time_input_model.model.scenario]
    #[test]
    fn malformed_and_stale_drafts_preserve_state() {
        let mut state = model(TimeCommitPolicy::ProposeWhenValid);
        let before = state.clone();
        let oversized = reduce_time_input(
            &mut state,
            TimeInputMessage::ReplaceDraft {
                field: TimeFieldRole::Hour,
                draft: "123".into(),
                expected_generation: 7,
            },
        );
        assert_eq!(oversized.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(state, before);
        let stale = reduce_time_input(
            &mut state,
            TimeInputMessage::ReplaceDraft {
                field: TimeFieldRole::Hour,
                draft: "09".into(),
                expected_generation: 6,
            },
        );
        assert_eq!(stale.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(state, before);
    }

    // r[verify time_input_model.reducer.scenario]
    // r[verify time_input_model.boundary.scenario]
    #[test]
    fn valid_drafts_propose_before_explicit_commit() {
        let mut state = model(TimeCommitPolicy::ProposeWhenValid);
        let transition = reduce_time_input(
            &mut state,
            TimeInputMessage::ReplaceDraft {
                field: TimeFieldRole::Hour,
                draft: "09".into(),
                expected_generation: 7,
            },
        );
        assert_eq!(
            transition.intents,
            vec![TimeInputIntent::TimeChangeProposed(time(9, 30))]
        );
        assert_eq!(state.accepted(), time(14, 30));
        let committed = reduce_time_input(
            &mut state,
            TimeInputMessage::Commit {
                value: time(9, 30),
                expected_generation: 7,
            },
        );
        assert_eq!(committed.kind, TimeInputTransitionKind::Accepted);
        assert_eq!(state.accepted(), time(9, 30));
        assert_eq!(state.generation(), 8);
    }

    #[test]
    fn terminal_digits_wrap_arithmetic_and_move_focus() {
        let mut state = model(TimeCommitPolicy::ProposeWhenValid);
        let _ = reduce_time_input(
            &mut state,
            TimeInputMessage::Digit {
                digit: 2,
                expected_generation: 7,
            },
        );
        let transition = reduce_time_input(
            &mut state,
            TimeInputMessage::Digit {
                digit: 3,
                expected_generation: 7,
            },
        );
        assert_eq!(state.draft(TimeFieldRole::Hour), "23");
        assert_eq!(state.active(), TimeFieldRole::Minute);
        assert!(
            transition
                .intents
                .contains(&TimeInputIntent::FocusRequested(TimeFieldRole::Minute))
        );

        let _ = reduce_time_input(
            &mut state,
            TimeInputMessage::Focus {
                field: TimeFieldRole::Hour,
                expected_generation: 7,
            },
        );
        let _ = reduce_time_input(
            &mut state,
            TimeInputMessage::Increment {
                expected_generation: 7,
            },
        );
        assert_eq!(state.draft(TimeFieldRole::Hour), "00");
        let _ = reduce_time_input(
            &mut state,
            TimeInputMessage::Decrement {
                expected_generation: 7,
            },
        );
        assert_eq!(state.draft(TimeFieldRole::Hour), "23");
    }

    #[test]
    fn ignored_boundary_move_preserves_pending_terminal_digit() {
        for (field, movement, first, second, complete) in [
            (TimeFieldRole::Hour, TimeFieldMovement::Previous, 1, 2, "12"),
            (TimeFieldRole::Minute, TimeFieldMovement::Next, 4, 5, "45"),
        ] {
            let mut state = model(TimeCommitPolicy::Explicit);
            if field == TimeFieldRole::Minute {
                let focus = reduce_time_input(
                    &mut state,
                    TimeInputMessage::Focus {
                        field,
                        expected_generation: 7,
                    },
                );
                assert_eq!(focus.kind, TimeInputTransitionKind::Accepted);
            }
            let first_digit = reduce_time_input(
                &mut state,
                TimeInputMessage::Digit {
                    digit: first,
                    expected_generation: 7,
                },
            );
            assert_eq!(first_digit.kind, TimeInputTransitionKind::Accepted);
            let before = state.clone();
            let boundary = reduce_time_input(
                &mut state,
                TimeInputMessage::MoveField {
                    movement,
                    expected_generation: 7,
                },
            );
            assert_eq!(boundary.kind, TimeInputTransitionKind::Ignored);
            assert_eq!(state, before);
            let second_digit = reduce_time_input(
                &mut state,
                TimeInputMessage::Digit {
                    digit: second,
                    expected_generation: 7,
                },
            );
            assert_eq!(second_digit.kind, TimeInputTransitionKind::Accepted);
            assert_eq!(state.draft(field), complete);
        }
    }

    #[test]
    fn committing_the_accepted_value_still_finishes_a_half_typed_entry() {
        let mut state = TimeInputModel::new(
            time(9, 5),
            7,
            TimeInputPolicy {
                commit: TimeCommitPolicy::Explicit,
            },
        );
        let _ = reduce_time_input(
            &mut state,
            TimeInputMessage::Digit {
                digit: 9,
                expected_generation: 7,
            },
        );
        let request = reduce_time_input(
            &mut state,
            TimeInputMessage::RequestCommit {
                expected_generation: 7,
            },
        );
        assert_eq!(
            request.intents,
            vec![TimeInputIntent::TimeChangeProposed(time(9, 5))]
        );

        // The proposal equals the accepted value, so nothing changes - but the entry is over.
        let _ = reduce_time_input(
            &mut state,
            TimeInputMessage::Commit {
                value: time(9, 5),
                expected_generation: 7,
            },
        );
        assert_eq!(state.draft(TimeFieldRole::Hour), "09");

        // The next digit starts a new entry; it used to extend the stale "9" into "91".
        let _ = reduce_time_input(
            &mut state,
            TimeInputMessage::Digit {
                digit: 1,
                expected_generation: 7,
            },
        );
        assert_eq!(state.draft(TimeFieldRole::Hour), "1");
        assert_eq!(state.accepted(), time(9, 5));
        assert_eq!(state.generation(), 7);
    }

    #[test]
    fn invalid_commit_cancel_and_external_replacement_are_atomic() {
        let mut state = model(TimeCommitPolicy::Explicit);
        let _ = reduce_time_input(
            &mut state,
            TimeInputMessage::ReplaceDraft {
                field: TimeFieldRole::Minute,
                draft: "99".into(),
                expected_generation: 7,
            },
        );
        let before = state.clone();
        let commit = reduce_time_input(
            &mut state,
            TimeInputMessage::RequestCommit {
                expected_generation: 7,
            },
        );
        assert_eq!(commit.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(state, before);
        let cancel = reduce_time_input(
            &mut state,
            TimeInputMessage::Cancel {
                expected_generation: 7,
            },
        );
        assert_eq!(cancel.kind, TimeInputTransitionKind::Accepted);
        assert_eq!(state.draft(TimeFieldRole::Minute), "30");

        let stale = state.clone();
        let rejected = reduce_time_input(
            &mut state,
            TimeInputMessage::ReplaceExternal {
                value: time(8, 5),
                generation: 7,
            },
        );
        assert_eq!(rejected.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(state, stale);
        let replaced = reduce_time_input(
            &mut state,
            TimeInputMessage::ReplaceExternal {
                value: time(8, 5),
                generation: 9,
            },
        );
        assert_eq!(replaced.kind, TimeInputTransitionKind::Accepted);
        assert_eq!(state.accepted(), time(8, 5));
        assert_eq!(state.draft(TimeFieldRole::Minute), "05");
    }

    // r[verify time_input_model.projection.scenario]
    #[test]
    fn projection_exposes_stable_roles_validity_and_actions() {
        let mut state = model(TimeCommitPolicy::Explicit);
        let _ = reduce_time_input(
            &mut state,
            TimeInputMessage::ReplaceDraft {
                field: TimeFieldRole::Minute,
                draft: String::new(),
                expected_generation: 7,
            },
        );
        let projection = project_time_input(&state);
        assert_eq!(projection.parts.len(), 3);
        assert_eq!(projection.candidate, None);
        assert!(!projection.actions.contains(&TimeInputAction::Commit));
        assert!(matches!(
            &projection.parts[2],
            TimeInputPart::Field {
                role: TimeFieldRole::Minute,
                validity: TimeDraftValidity::Empty,
                ..
            }
        ));
    }
}
