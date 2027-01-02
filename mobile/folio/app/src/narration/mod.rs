//! Folio's pure narration decision model.
//!
//! The model consumes user intents, platform facts, and typed player results.
//! It owns every narration decision: audio focus and route, seeks and retries,
//! voice switches, sleep timers, buffering and media buttons, and chapter
//! rollover. The Android service forwards facts and executes the returned
//! commands; it holds no duplicate decision branch.
//!
//! Nothing here reads a clock, thread, filesystem, process counter, or
//! `cfg!(target_os)`. Request identities and playback capability are inputs.
//!
//! Lifecycle state is encoded as mutually exclusive Rust ADTs ([`Transport`],
//! [`FocusState`], [`VoiceSwitchState`], [`SleepState`]) so invalid flag
//! combinations—such as an inactive session that is focus-paused, a playing
//! session with an in-flight load or seek, or a deferred voice switch with no
//! switch target—are unrepresentable at compile time.

pub mod focus;
pub mod media;
pub mod rollover;
pub mod route;
pub mod seek;
pub mod sleep;
pub mod voice;


mod effects;
mod events;
mod state;
mod transitions;
mod transport;
mod types;

pub use state::Narration;
pub use transport::{
    Bug, Command, Fact, FocusPauseOrigin, FocusPausedState, INVARIANTS, IdleState, LoadingState,
    LoadingWork, Message, Outcome, PausedOp, PlayerFact, SeekPauseKind, SeekPausedState,
    Transition, TransitionPulses, Transport, UnderlyingPause, UserPauseOrigin, UserPausedState,
    invariant,
};
pub use types::{
    Anchor, ArmedSleep, Chapter, FailedSeek, Focus, FocusState, Load, LoadReason, PendingLoad,
    Phase, Rollover, SUBJECT_ID, SUBJECT_VERSION, Seek, Session, SleepState, SleepTimer, Switch,
    SwitchDeferral, Timeline, VoiceSwitchState,
};

#[cfg(test)]
mod sim;
#[cfg(test)]
mod tests;
