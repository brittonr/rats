//! Agenda compatibility state and synchronous application-shell adapter.

use crate::filter::FilterSpec;
use crate::types::{AgendaDataSource, AgendaItem, AgendaItemId, Date, DateRange};
use crate::update::{
    AgendaBounds, AgendaDiagnostic, AgendaIntent, AgendaLoadRequest, AgendaMessage, AgendaModel,
    AgendaTransition, AgendaTransitionKind, WeekStart, reduce_agenda,
};

// r[impl agenda_update.compatibility]
// r[impl agenda_update.renderer_state]

/// Which view layout to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    /// One selected date.
    Day,
    /// Seven dates under the configured week-start policy.
    Week,
    /// One calendar month.
    Month,
}

/// Error from the synchronous compatibility shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaCompatibilityError {
    /// Deterministic model diagnostics without provider output.
    pub diagnostics: Vec<AgendaDiagnostic>,
}

/// Agenda widget shell over the pure update model.
///
/// The model owns accepted agenda facts. The widget shell owns filter focus,
/// scrolling, and a pending caller-executed load request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaState {
    model: AgendaModel,
    pending_load: Option<AgendaLoadRequest>,
    /// Whether the compatibility filter control is focused.
    pub filter_active: bool,
    /// Caller-owned vertical scroll offset the day view starts from; rendering
    /// derives and never writes a newer one.
    pub scroll_offset: usize,
}

impl AgendaState {
    /// Constructs a Monday-start agenda with default fixed bounds.
    #[must_use]
    pub fn new(today: Date) -> Self {
        Self::from_model(AgendaModel::new(
            today,
            WeekStart::MONDAY,
            AgendaBounds::default(),
        ))
    }

    /// Wraps an accepted pure model in renderer-owned compatibility state.
    #[must_use]
    pub fn from_model(model: AgendaModel) -> Self {
        Self {
            model,
            pending_load: None,
            filter_active: false,
            scroll_offset: 0,
        }
    }

    /// Returns the pure accepted model.
    #[must_use]
    pub const fn model(&self) -> &AgendaModel {
        &self.model
    }

    /// Returns the current view mode.
    #[must_use]
    pub const fn view_mode(&self) -> ViewMode {
        self.model.view_mode()
    }

    /// Returns the selected date.
    pub const fn selected_date(&self) -> Date {
        self.model.selected_date()
    }

    /// Returns the caller-supplied current date.
    pub const fn today(&self) -> Date {
        self.model.today()
    }

    /// Returns the stable selected item identity.
    #[must_use]
    pub const fn selected_item(&self) -> Option<&AgendaItemId> {
        self.model.selected_item()
    }

    /// Returns accepted filter facts.
    #[must_use]
    pub const fn filter(&self) -> &FilterSpec {
        self.model.filter()
    }

    /// Returns the currently pending caller-owned load request.
    #[must_use]
    pub const fn pending_load(&self) -> Option<&AgendaLoadRequest> {
        self.pending_load.as_ref()
    }

    /// Derives the current view range without acquiring data.
    pub fn visible_range(&self) -> Result<DateRange, AgendaCompatibilityError> {
        self.model
            .visible_range()
            .map_err(|diagnostic| AgendaCompatibilityError {
                diagnostics: vec![diagnostic],
            })
    }

    /// Applies one typed message and records any caller-owned load intent.
    pub fn update(&mut self, message: AgendaMessage) -> AgendaTransition {
        let transition = reduce_agenda(&mut self.model, message);
        if transition.kind == AgendaTransitionKind::Accepted {
            let load = transition.intents.iter().find_map(|intent| match intent {
                AgendaIntent::LoadRequested(request) => Some(request.clone()),
                AgendaIntent::ItemActivationProposed(_) => None,
            });
            if let Some(request) = load {
                self.pending_load = Some(request);
            } else if !matches!(
                self.model.load_state(),
                crate::update::AgendaLoadState::Loading(_)
            ) {
                self.pending_load = None;
            }
        }
        transition
    }

    /// Executes the current request through a legacy synchronous data source.
    ///
    /// New applications execute `AgendaIntent::LoadRequested` outside this
    /// shell and return a typed result through `update`.
    pub fn refresh(
        &mut self,
        source: &dyn AgendaDataSource,
    ) -> Result<(), AgendaCompatibilityError> {
        if self.pending_load.is_none() {
            let transition = self.update(AgendaMessage::Refresh);
            if transition.kind == AgendaTransitionKind::Rejected {
                return Err(AgendaCompatibilityError {
                    diagnostics: transition.diagnostics,
                });
            }
        }
        let request = self
            .pending_load
            .clone()
            .expect("accepted refresh records one load request");
        let items = source.items(request.range);
        let transition = self.update(AgendaMessage::ItemsLoaded {
            request_id: request.request_id,
            expected_generation: request.expected_generation,
            items,
        });
        if transition.kind == AgendaTransitionKind::Accepted {
            Ok(())
        } else {
            Err(AgendaCompatibilityError {
                diagnostics: transition.diagnostics,
            })
        }
    }

    /// Returns filtered items for one date in deterministic model order.
    #[must_use]
    pub fn items_for_date(&self, date: Date) -> Vec<&AgendaItem> {
        self.model.items_for_date(date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Priority, Time};
    use crate::update::{AgendaNavigation, AgendaTransitionKind};

    fn date(year: i32, month: u32, day: u32) -> Date {
        Date::new(year, month, day).unwrap()
    }

    fn time(hour: u8, minute: u8) -> Time {
        Time::new(hour, minute).unwrap()
    }

    fn make_item(
        id: &str,
        date: Date,
        time: Option<Time>,
        priority: Option<Priority>,
    ) -> AgendaItem {
        AgendaItem {
            id: AgendaItemId::new(id.into()).unwrap(),
            title: id.into(),
            status: None,
            priority,
            tags: vec![],
            scheduled: Some(date),
            deadline: None,
            time_start: time,
            time_end: None,
            source_file: None,
            source_line: None,
        }
    }

    // r[verify agenda_update.compatibility.scenario]
    #[test]
    fn synchronous_adapter_returns_results_through_update_before_projection() {
        let today = date(2026, 3, 26);
        let mut state = AgendaState::new(today);
        let source = vec![make_item("one", today, None, None)];
        state.refresh(&source).unwrap();
        assert!(state.pending_load().is_none());
        assert_eq!(state.model().items()[0].id.as_str(), "one");
        assert_eq!(state.selected_item().map(AgendaItemId::as_str), Some("one"));
    }

    #[test]
    fn items_for_date_are_sorted_without_renderer_mutation() {
        let today = date(2026, 3, 26);
        let source = vec![
            make_item("untimed-B", today, None, Some(Priority::new_unchecked('B'))),
            make_item("timed-14", today, Some(time(14, 0)), None),
            make_item("untimed-A", today, None, Some(Priority::new_unchecked('A'))),
            make_item("timed-09", today, Some(time(9, 0)), None),
        ];
        let mut state = AgendaState::new(today);
        state.refresh(&source).unwrap();
        let before = state.clone();
        let sorted = state.items_for_date(today);
        assert_eq!(sorted[0].id.as_str(), "timed-09");
        assert_eq!(sorted[1].id.as_str(), "timed-14");
        assert_eq!(sorted[2].id.as_str(), "untimed-A");
        assert_eq!(sorted[3].id.as_str(), "untimed-B");
        assert_eq!(state, before);
    }

    #[test]
    fn unprioritized_items_sort_after_prioritized_ones() {
        let today = date(2026, 3, 26);
        let source = vec![
            make_item("none", today, None, None),
            make_item("low", today, None, Some(Priority::new_unchecked('C'))),
            make_item("urgent", today, None, Some(Priority::new_unchecked('A'))),
        ];
        let mut state = AgendaState::new(today);
        state.refresh(&source).unwrap();

        let ids: Vec<_> = state
            .items_for_date(today)
            .iter()
            .map(|item| item.id.as_str())
            .collect();

        assert_eq!(ids, ["urgent", "low", "none"]);
    }

    #[test]
    fn visible_ranges_follow_model_policy() {
        let mut state = AgendaState::new(date(2026, 3, 26));
        let range = state.visible_range().unwrap();
        assert_eq!(range.start(), date(2026, 3, 26));
        assert_eq!(range.end(), date(2026, 3, 27));

        let transition = state.update(AgendaMessage::SetView(ViewMode::Week));
        assert_eq!(transition.kind, AgendaTransitionKind::Accepted);
        let range = state.visible_range().unwrap();
        assert_eq!(range.start(), date(2026, 3, 23));
        assert_eq!(range.end(), date(2026, 3, 30));
    }

    #[test]
    fn maximum_date_refresh_fails_without_mutating_model() {
        let maximum = date(9_999, 12, 31);
        let mut state = AgendaState::new(maximum);
        let before = state.clone();
        assert!(state.refresh(&Vec::<AgendaItem>::new()).is_err());
        assert_eq!(state, before);
        assert_eq!(
            state
                .update(AgendaMessage::Navigate(AgendaNavigation::NextDay))
                .kind,
            AgendaTransitionKind::Ignored
        );
    }
}
