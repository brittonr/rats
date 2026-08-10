//! Calendar/agenda view widget for ratatui.
//!
//! Renders day, week, and month views of agenda items. Provides filter controls
//! and navigation. Data is supplied through the `AgendaDataSource` trait.

pub mod action;
pub mod filter;
pub mod render;
pub mod state;
pub mod types;
pub mod update;

pub use action::{Action, ActionResult, handle_action};
pub use filter::FilterSpec;
pub use render::{Agenda, AgendaStyle};
pub use state::{AgendaCompatibilityError, AgendaState, ViewMode};
pub use types::{
    AgendaDataSource, AgendaItem, AgendaItemId, Date, DateRange, DateRangeError,
    InvalidPriorityCookie, Priority, SourceLine, Time, TimeError,
};
pub use update::{
    AgendaAvailableAction, AgendaBounds, AgendaDayProjection, AgendaDiagnostic,
    AgendaDiagnosticCode, AgendaEvent, AgendaGeneration, AgendaIntent, AgendaInvalidation,
    AgendaItemProjection, AgendaLoadRequest, AgendaLoadState, AgendaMessage, AgendaModel,
    AgendaNavigation, AgendaProjection, AgendaRequestId, AgendaSelectionMove, AgendaTransition,
    AgendaTransitionKind, WeekStart, project_agenda, reduce_agenda,
};
