//! Legacy action adapter for the typed agenda update model.

use crate::filter::FilterSpec;
use crate::state::{AgendaState, ViewMode};
use crate::update::{
    AgendaIntent, AgendaMessage, AgendaNavigation, AgendaSelectionMove, AgendaTransitionKind,
};

// r[impl agenda_update.compatibility]

/// Actions for the agenda widget compatibility API.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Move one day toward the future.
    NextDay,
    /// Move one day toward the past.
    PrevDay,
    /// Move seven days toward the future.
    NextWeek,
    /// Move seven days toward the past.
    PrevWeek,
    /// Move one calendar month toward the future.
    NextMonth,
    /// Move one calendar month toward the past.
    PrevMonth,
    /// Replace the view mode.
    SwitchView(ViewMode),
    /// Select the next projected stable identity.
    SelectNextItem,
    /// Select the previous projected stable identity.
    SelectPrevItem,
    /// Toggle renderer-owned filter focus.
    ToggleFilter,
    /// Replace filter facts.
    SetFilter(FilterSpec),
    /// Clear filter facts and filter focus.
    ClearFilters,
    /// Request the current range again.
    Refresh,
}

/// Result of handling a compatibility action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionResult {
    /// The action was accepted without a caller-owned load request.
    Handled,
    /// The action returned a load intent for the compatibility shell.
    NeedsRefresh,
    /// The action was ignored or rejected without changing accepted state.
    Noop,
}

/// Converts a compatibility action into one pure update message.
pub fn handle_action(state: &mut AgendaState, action: Action) -> ActionResult {
    if action == Action::ToggleFilter {
        state.filter_active = !state.filter_active;
        return ActionResult::Handled;
    }
    if action == Action::ClearFilters {
        state.filter_active = false;
    }
    let message = match action {
        Action::NextDay => AgendaMessage::Navigate(AgendaNavigation::NextDay),
        Action::PrevDay => AgendaMessage::Navigate(AgendaNavigation::PreviousDay),
        Action::NextWeek => AgendaMessage::Navigate(AgendaNavigation::NextWeek),
        Action::PrevWeek => AgendaMessage::Navigate(AgendaNavigation::PreviousWeek),
        Action::NextMonth => AgendaMessage::Navigate(AgendaNavigation::NextMonth),
        Action::PrevMonth => AgendaMessage::Navigate(AgendaNavigation::PreviousMonth),
        Action::SwitchView(mode) => {
            state.scroll_offset = 0;
            AgendaMessage::SetView(mode)
        }
        Action::SelectNextItem => AgendaMessage::MoveSelection(AgendaSelectionMove::Next),
        Action::SelectPrevItem => AgendaMessage::MoveSelection(AgendaSelectionMove::Previous),
        Action::SetFilter(filter) => AgendaMessage::SetFilter(filter),
        Action::ClearFilters => AgendaMessage::ClearFilter,
        Action::Refresh => AgendaMessage::Refresh,
        Action::ToggleFilter => unreachable!("toggle was handled before message conversion"),
    };
    let transition = state.update(message);
    if transition
        .intents
        .iter()
        .any(|intent| matches!(intent, AgendaIntent::LoadRequested(_)))
    {
        ActionResult::NeedsRefresh
    } else if transition.kind == AgendaTransitionKind::Accepted {
        ActionResult::Handled
    } else {
        ActionResult::Noop
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{AgendaItem, AgendaItemId, Date};

    fn date() -> Date {
        Date::new(2026, 3, 26).unwrap()
    }

    fn item(id: &str) -> AgendaItem {
        AgendaItem {
            id: AgendaItemId::new(id.into()).unwrap(),
            title: id.into(),
            status: None,
            priority: None,
            tags: Vec::new(),
            scheduled: Some(date()),
            deadline: None,
            time_start: None,
            time_end: None,
            source_file: None,
            source_line: None,
        }
    }

    #[test]
    fn compatibility_actions_preserve_typed_load_order() {
        let mut state = AgendaState::new(date());
        state.refresh(&vec![item("one")]).unwrap();
        assert_eq!(
            handle_action(&mut state, Action::NextDay),
            ActionResult::NeedsRefresh
        );
        assert!(state.pending_load().is_some());
        assert_eq!(
            handle_action(&mut state, Action::SelectNextItem),
            ActionResult::Noop
        );
    }
}
