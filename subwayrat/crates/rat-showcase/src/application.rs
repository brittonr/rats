//! Typed, renderer-independent update boundary for the interactive showcase.
//!
//! This module owns normalized messages and deterministic transition metadata.
//! Crossterm event collection, wall-clock waiting, drawing, and terminal handles
//! remain in `terminal`.

#[path = "application/operation.rs"]
mod operation;

pub(crate) use operation::{
    Completion, DeliveryQueue, FailureCode, StartOutcome, WorkClass, WorkId, WorkOutcome,
    WorkRegistry, WorkRequest, WorkTicket,
};

pub(crate) const FRAME_INTERVAL: std::time::Duration = std::time::Duration::from_millis(50);

/// The app's animation-timer subscription identity.
pub(crate) const ANIMATION_TIMER_SUBSCRIPTION: &str = "subscription.animation-timer";
/// The app's one-shot reduced-motion observation identity.
pub(crate) const MOTION_PREFERENCE_SUBSCRIPTION: &str = "subscription.motion-preference";

/// The runtime's terminal-draw effect identity.
pub(crate) const TERMINAL_DRAW_EFFECT: &str = "effect.terminal-draw";

/// One subscription the model declares for as long as it appears in
/// [`subscriptions`]. The runtime owns the stream; the model owns the set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Subscription {
    pub(crate) id: WorkId,
}

/// Subscriptions the model currently declares.
///
/// This is a projection, not a transition side effect: the runtime diffs it
/// against the work registry after every update, so a frame timer exists exactly
/// while the model says a frame is still due.
#[must_use]
pub(crate) fn subscriptions(app: &crate::App) -> Vec<Subscription> {
    let mut declared = Vec::new();
    if !app.motion_observed {
        declared.push(Subscription {
            id: declared_subscription_id(MOTION_PREFERENCE_SUBSCRIPTION),
        });
    }
    if app.needs_ticks() {
        declared.push(Subscription {
            id: declared_subscription_id(ANIMATION_TIMER_SUBSCRIPTION),
        });
    }
    declared
}

fn declared_subscription_id(value: &str) -> WorkId {
    WorkId::try_new(value).expect("built-in subscription identities are valid")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyCode {
    Backspace,
    Enter,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    BackTab,
    Delete,
    Insert,
    F(u8),
    Char(char),
    Esc,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct KeyModifiers(u8);

impl KeyModifiers {
    const SHIFT_BIT: u8 = 1 << 0;
    const CONTROL_BIT: u8 = 1 << 1;
    const ALT_BIT: u8 = 1 << 2;
    const SUPER_BIT: u8 = 1 << 3;
    const HYPER_BIT: u8 = 1 << 4;
    const META_BIT: u8 = 1 << 5;

    pub(crate) const SHIFT: Self = Self(Self::SHIFT_BIT);
    pub(crate) const CONTROL: Self = Self(Self::CONTROL_BIT);
    pub(crate) const ALT: Self = Self(Self::ALT_BIT);
    pub(crate) const SUPER: Self = Self(Self::SUPER_BIT);
    pub(crate) const HYPER: Self = Self(Self::HYPER_BIT);
    pub(crate) const META: Self = Self(Self::META_BIT);

    pub(crate) const fn empty() -> Self {
        Self(0)
    }

    pub(crate) const fn contains(self, required: Self) -> bool {
        self.0 & required.0 == required.0
    }

    pub(crate) fn insert(&mut self, value: Self) {
        self.0 |= value.0;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeyInput {
    pub(crate) code: KeyCode,
    pub(crate) modifiers: KeyModifiers,
    pub(crate) logical_stroke: ratcore::action_registry::LogicalKeystroke,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputDiagnosticCode {
    ReleaseExcluded,
    RepeatExcluded,
    UnsupportedKey,
    UnsupportedModifier,
    CompositionExcluded,
    MalformedStroke,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct InputDiagnostic {
    pub(crate) code: InputDiagnosticCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PointerInput {
    PrimaryDown { column: u16, row: u16 },
    PrimaryUp { column: u16, row: u16 },
    DragUpdate { column: u16, row: u16 },
    ScrollUp,
    ScrollDown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Input {
    Key(KeyInput),
    Pointer(PointerInput),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Message {
    Input {
        input: Input,
        observed_at: std::time::Instant,
    },
    Resize {
        columns: u16,
        rows: u16,
    },
    TimerElapsed {
        elapsed: std::time::Duration,
        observed_at: std::time::Instant,
    },
    SubscriptionItem {
        id: WorkId,
        sequence: u64,
    },
    MotionPreference(ratcore::animation_parity::AnimationMotionPreference),
    EffectOutcome(WorkOutcome),
    UnsupportedInput(InputDiagnostic),
    IgnoredInput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Invalidation {
    pub(crate) should_redraw: bool,
}

impl Invalidation {
    const fn none() -> Self {
        Self {
            should_redraw: false,
        }
    }

    const fn redraw() -> Self {
        Self {
            should_redraw: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DiagnosticCode {
    IgnoredInput,
    SubscriptionDelivered,
    WorkCompleted,
    WorkFailed,
    WorkCancelled,
    WorkReplaced,
    SourceClosed,
    UnsupportedInput,
    SurfaceCommitRejected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Diagnostic {
    pub(crate) code: DiagnosticCode,
    pub(crate) subject: Option<WorkId>,
}

/// Whether one update consumed the message or refused it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransitionKind {
    /// The reducer ran and the model may have changed.
    Accepted,
    /// The reducer refused the message; the model is exactly as it was.
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Transition {
    pub(crate) kind: TransitionKind,
    pub(crate) effects: Vec<operation::WorkRequest>,
    pub(crate) diagnostics: Vec<Diagnostic>,
    pub(crate) invalidation: Invalidation,
}

impl Transition {
    fn accepted(invalidation: Invalidation) -> Self {
        Self {
            kind: TransitionKind::Accepted,
            effects: Vec::new(),
            diagnostics: Vec::new(),
            invalidation,
        }
    }

    fn diagnostic(code: DiagnosticCode, subject: Option<WorkId>) -> Self {
        Self {
            kind: TransitionKind::Accepted,
            effects: Vec::new(),
            diagnostics: vec![Diagnostic { code, subject }],
            invalidation: Invalidation::none(),
        }
    }

    fn rejected(code: DiagnosticCode, subject: Option<WorkId>) -> Self {
        Self {
            kind: TransitionKind::Rejected,
            effects: Vec::new(),
            diagnostics: vec![Diagnostic { code, subject }],
            invalidation: Invalidation::none(),
        }
    }
}

pub(crate) fn update(app: &mut crate::App, message: Message) -> Transition {
    match message {
        Message::Input { input, observed_at } => update_input(app, input, observed_at),
        Message::Resize { columns, rows } => {
            app.viewport = ratcore::viewport::Viewport::new(columns, rows);
            #[cfg(feature = "typst")]
            app.typst.set_viewport(columns, rows);
            Transition::accepted(Invalidation::redraw())
        }
        Message::TimerElapsed {
            elapsed,
            observed_at,
        } => {
            app.tick(elapsed, observed_at);
            Transition::accepted(Invalidation::redraw())
        }
        Message::SubscriptionItem { id, sequence } => {
            let _ordered_sequence = sequence;
            Transition::diagnostic(DiagnosticCode::SubscriptionDelivered, Some(id))
        }
        Message::MotionPreference(preference) => {
            app.motion = preference;
            app.motion_observed = true;
            Transition::accepted(Invalidation::redraw())
        }
        Message::EffectOutcome(outcome) => transition_for_outcome(outcome),
        Message::UnsupportedInput(_diagnostic) => {
            Transition::rejected(DiagnosticCode::UnsupportedInput, None)
        }
        Message::IgnoredInput => Transition::rejected(DiagnosticCode::IgnoredInput, None),
    }
}

fn update_input(app: &mut crate::App, input: Input, observed_at: std::time::Instant) -> Transition {
    // Key reducers do not report whether they changed the model, so a key is
    // accepted conservatively; pointer reducers report refusal exactly.
    let accepted = match input {
        Input::Key(key) => {
            app.handle_key(key.code, key.modifiers, &key.logical_stroke, observed_at);
            true
        }
        Input::Pointer(PointerInput::PrimaryDown { column, row }) => {
            app.handle_mouse_click(column, row)
        }
        Input::Pointer(PointerInput::PrimaryUp { column, row }) => {
            app.handle_pointer_release(column, row)
        }
        Input::Pointer(PointerInput::DragUpdate { column, row }) => {
            app.handle_pointer_drag(column, row)
        }
        Input::Pointer(PointerInput::ScrollUp) => app.handle_scroll(false),
        Input::Pointer(PointerInput::ScrollDown) => app.handle_scroll(true),
    };
    if !accepted {
        return Transition::rejected(DiagnosticCode::IgnoredInput, None);
    }
    Transition::accepted(Invalidation::redraw())
}

fn transition_for_outcome(outcome: WorkOutcome) -> Transition {
    // The app declares the animation timer, so it re-declares the subscription
    // when the runtime reports that source failed or closed. The draw effect is
    // runtime-owned and is never re-requested from here.
    let re_request_timer = match &outcome {
        WorkOutcome::Failed { id, .. } | WorkOutcome::SourceClosed { id } => {
            id.as_str() == ANIMATION_TIMER_SUBSCRIPTION
        }
        WorkOutcome::Completed { .. }
        | WorkOutcome::Cancelled { .. }
        | WorkOutcome::Replaced { .. } => false,
    };
    let (code, id) = match outcome {
        WorkOutcome::Completed { id } => (DiagnosticCode::WorkCompleted, id),
        WorkOutcome::Failed { id, .. } => (DiagnosticCode::WorkFailed, id),
        WorkOutcome::Cancelled { id } => (DiagnosticCode::WorkCancelled, id),
        WorkOutcome::Replaced { id, .. } => (DiagnosticCode::WorkReplaced, id),
        WorkOutcome::SourceClosed { id } => (DiagnosticCode::SourceClosed, id),
    };
    let mut transition = Transition::diagnostic(code, Some(id.clone()));
    if re_request_timer {
        transition.effects.push(WorkRequest {
            id,
            class: WorkClass::Subscription,
        });
    }
    transition
}

#[cfg(test)]
#[path = "application/tests.rs"]
mod tests;
