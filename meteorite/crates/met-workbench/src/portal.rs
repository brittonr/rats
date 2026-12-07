//! Split-screen portal host with exactly one model.
//!
//! The host owns a [`Session`]; the DOM pane and the embedded Ratzilla pane
//! both read projections of the same value. Time travel replays the log and
//! never executes effects.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::{Key, Modifiers};
use rats_sim::harness::SubjectIdentity;
use rats_sim::replay::ReplayFixture;
use rats_workbench::history::{HistoryError, LogEntry, Session, SessionMode, SessionTransition};
use rats_workbench::message::{KeyModifier, SurfaceInput, SurfaceKey, SurfaceKeyCode};
use rats_workbench::model::AppModel;
use rats_workbench::projection::{WorkbenchView, project};
use rats_workbench::receipt::SurfaceReceipt;
use rats_workbench::{TRACE_SUBJECT, TRACE_VERSION};

/// Embedded pane host identity.
pub const EMBEDDED_HOST_ID: &str = "workbench-embedded-ratzilla";

/// Host-owned portal model.
#[derive(Debug, Clone)]
pub struct PortalHost {
    session: Session,
    projection: Rc<RefCell<WorkbenchView>>,
}

impl PortalHost {
    /// Creates the host with the deterministic initial model.
    #[must_use]
    pub fn new() -> Self {
        let session = Session::new();
        let projection = Rc::new(RefCell::new(project(session.model())));
        Self { session, projection }
    }

    /// Returns the one session.
    #[must_use]
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// Returns the live projection used by both panes.
    #[must_use]
    pub fn view(&self) -> WorkbenchView {
        self.projection.borrow().clone()
    }

    /// Returns the projection cell shared with the embedded pane.
    ///
    /// The host writes this cell after every mutation, so the display-only
    /// pane never holds or replays a second model.
    #[must_use]
    pub fn pane_projection(&self) -> Rc<RefCell<WorkbenchView>> {
        Rc::clone(&self.projection)
    }

    /// Replays the host log into the canonical cross-surface receipt.
    #[must_use]
    pub fn surface_receipt(&self) -> SurfaceReceipt {
        self.session.receipt()
    }

    /// Replays the host log into the canonical cross-surface trace.
    ///
    /// # Errors
    ///
    /// Returns a history error when the recorded log no longer replays to the
    /// same transitions.
    pub fn trace(&self) -> Result<(String, Vec<String>), HistoryError> {
        replay_log(self.session.log())
    }

    /// Dispatches one normalized input in the only model.
    pub fn dispatch(&mut self, input: SurfaceInput) -> SessionTransition {
        let transition = self.session.dispatch(input);
        self.refresh();
        transition
    }

    /// Scrubs both panes to a log position.
    pub fn scrub_to(&mut self, step: usize) -> SessionTransition {
        let transition = self.session.scrub_to(step);
        self.refresh();
        transition
    }

    /// Returns to live from a scrub position.
    pub fn return_to_live(&mut self) -> SessionTransition {
        let transition = self.session.return_to_live();
        self.refresh();
        transition
    }

    /// Branches at the scrub position, truncating the log.
    pub fn branch_here(&mut self) -> SessionTransition {
        let transition = self.session.branch_here();
        self.refresh();
        transition
    }

    /// Exports the append-only log as a `rats-sim` replay fixture.
    ///
    /// # Errors
    ///
    /// Returns a history error when the recorded log no longer replays to the
    /// same transitions or when the fixture identity is invalid.
    pub fn export(&self) -> Result<String, HistoryError> {
        let subject = fixture_subject()?;
        let (initial, steps) = replay_log(self.session.log())?;
        let inputs = self.session.log().iter().map(|entry| entry.input.encode()).collect::<Vec<_>>();
        ReplayFixture::from_observations(subject, inputs, &initial, &steps)
            .map(|fixture| fixture.render())
            .map_err(|error| HistoryError::from_detail(error.to_string()))
    }

    /// Imports and replays a fixture into this host.
    ///
    /// # Errors
    ///
    /// Returns the parser/replay error.
    pub fn import(&mut self, text: &str) -> Result<(), HistoryError> {
        let fixture = ReplayFixture::parse(text).map_err(|error| HistoryError::from_detail(error.to_string()))?;
        let subject = fixture_subject()?;
        let mut session = Session::new();
        let initial = observation(session.model());
        let mut steps = Vec::with_capacity(fixture.inputs().len());
        for (index, encoded) in fixture.inputs().iter().enumerate() {
            let input = SurfaceInput::decode(encoded)
                .map_err(|error| HistoryError::from_detail(format!("step={}: {error}", index + 1)))?;
            let transition = session.dispatch(input.clone());
            steps.push(rats_workbench::step_observation(
                &input,
                &transition.transition(),
                session.model(),
                &painted_rows(session.model()),
            ));
        }
        fixture
            .verify(&subject, &initial, &steps)
            .map_err(|error| HistoryError::from_detail(error.to_string()))?;
        self.session = session;
        self.refresh();
        Ok(())
    }

    fn refresh(&mut self) {
        *self.projection.borrow_mut() = project(self.session.model());
    }

    /// Returns the log position.
    #[must_use]
    pub fn position(&self) -> usize {
        match self.session.mode() {
            SessionMode::Live => self.session.len(),
            SessionMode::Scrubbed(step) => step,
        }
    }

    /// Returns whether new input is accepted.
    #[must_use]
    pub fn is_live(&self) -> bool {
        matches!(self.session.mode(), SessionMode::Live)
    }

    /// Returns the log length.
    #[must_use]
    pub fn len(&self) -> usize {
        self.session.len()
    }

    /// Returns true when nothing was recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.session.is_empty()
    }
}

impl Default for PortalHost {
    fn default() -> Self {
        Self::new()
    }
}

fn fixture_subject() -> Result<SubjectIdentity, HistoryError> {
    SubjectIdentity::new(TRACE_SUBJECT, TRACE_VERSION).map_err(|error| HistoryError::from_detail(error.to_string()))
}

fn observation(model: &AppModel) -> String {
    rats_workbench::observation(model, &painted_rows(model))
}

fn painted_rows(model: &AppModel) -> String {
    crate::surface::painted_record_ids(model).join(",")
}

fn replay_log(log: &[LogEntry]) -> Result<(String, Vec<String>), HistoryError> {
    let mut model = AppModel::new();
    let initial = observation(&model);
    let mut steps = Vec::with_capacity(log.len());
    for (index, entry) in log.iter().enumerate() {
        let transition = rats_workbench::apply_input(&mut model, entry.input.clone());
        if transition.accepted != entry.accepted
            || transition.effects != entry.effects
            || transition.diagnostics != entry.diagnostics
        {
            return Err(HistoryError::from_detail(format!("step={} replay diverged from the recorded log", index + 1)));
        }
        steps.push(rats_workbench::step_observation(&entry.input, &transition, &model, &painted_rows(&model)));
    }
    Ok((initial, steps))
}

/// Normalizes a DOM keyboard event to surface input.
#[must_use]
pub fn normalize_key(key: &Key, modifiers: Modifiers) -> Option<SurfaceInput> {
    let mut mapped = Vec::new();
    if modifiers.ctrl() {
        mapped.push(KeyModifier::Control);
    }
    if modifiers.alt() {
        mapped.push(KeyModifier::Alt);
    }
    if modifiers.shift() {
        mapped.push(KeyModifier::Shift);
    }
    if modifiers.meta() {
        mapped.push(KeyModifier::Meta);
    }
    let code = match key {
        Key::Character(text) => {
            let lower = text.to_ascii_lowercase();
            if mapped.is_empty() && !matches!(lower.as_str(), " " | "/") {
                return Some(SurfaceInput::Text(lower));
            }
            let character = lower.chars().next()?;
            SurfaceKeyCode::Character(character)
        }
        Key::Enter => SurfaceKeyCode::Enter,
        Key::Escape => SurfaceKeyCode::Escape,
        Key::Tab if modifiers.shift() => {
            let mapped = mapped
                .into_iter()
                .filter(|modifier| *modifier != KeyModifier::Shift)
                .collect::<Vec<_>>();
            return Some(SurfaceInput::Key(SurfaceKey::new(
                SurfaceKeyCode::BackTab,
                &mapped,
            )));
        }
        Key::Tab => SurfaceKeyCode::Tab,
        Key::ArrowDown => SurfaceKeyCode::Down,
        Key::ArrowUp => SurfaceKeyCode::Up,
        Key::ArrowLeft => SurfaceKeyCode::Left,
        Key::ArrowRight => SurfaceKeyCode::Right,
        Key::Home => SurfaceKeyCode::Home,
        Key::End => SurfaceKeyCode::End,
        Key::PageDown => SurfaceKeyCode::PageDown,
        Key::PageUp => SurfaceKeyCode::PageUp,
        Key::Backspace => SurfaceKeyCode::Backspace,
        Key::Delete => SurfaceKeyCode::Delete,
        _ => return None,
    };
    Some(SurfaceInput::Key(SurfaceKey::new(code, &mapped)))
}

/// Returns the tree node identities painted by the DOM pane.
#[must_use]
pub fn dom_tree_rows(host: &PortalHost) -> Vec<u32> {
    host.view().tree.rows.iter().map(|row| row.node).collect()
}

/// Returns the tree node identities painted by the embedded pane.
#[must_use]
pub fn embedded_tree_rows(host: &PortalHost) -> Vec<u32> {
    host.pane_projection()
        .borrow()
        .tree
        .rows
        .iter()
        .map(|row| row.node)
        .collect()
}

/// Returns the record identities painted by the embedded pane.
#[must_use]
pub fn pane_record_rows(host: &PortalHost) -> Vec<String> {
    host.pane_projection()
        .borrow()
        .table
        .rows
        .iter()
        .map(|row| row.id.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(code: SurfaceKeyCode) -> SurfaceInput {
        SurfaceInput::Key(SurfaceKey::plain(code))
    }

    #[test]
    fn both_panes_read_the_same_projection() {
        let mut host = PortalHost::new();
        let _ = host.dispatch(press(SurfaceKeyCode::Tab));
        let _ = host.dispatch(press(SurfaceKeyCode::Down));
        let _ = host.dispatch(SurfaceInput::Key(SurfaceKey::character(' ')));
        let view = host.view();
        assert_eq!(dom_tree_rows(&host), embedded_tree_rows(&host));
        assert_eq!(
            pane_record_rows(&host),
            view.table
                .rows
                .iter()
                .map(|row| row.id.to_string())
                .collect::<Vec<_>>()
        );
        assert_eq!(view.revision, host.session().model().revision());
        assert_eq!(
            host.pane_projection().borrow().revision,
            host.session().model().revision()
        );
        assert_eq!(host.len(), 3);
    }

    #[test]
    fn pane_projection_follows_every_host_mutation() {
        let mut host = PortalHost::new();
        for _ in 0..12 {
            let _ = host.dispatch(press(SurfaceKeyCode::Down));
        }
        let live_revision = host.view().revision;
        assert_eq!(host.pane_projection().borrow().revision, live_revision);

        let _ = host.scrub_to(4);
        assert_eq!(host.view().revision, host.pane_projection().borrow().revision);
        assert_ne!(host.view().revision, live_revision);

        let rejected = host.dispatch(press(SurfaceKeyCode::Down));
        assert!(!rejected.accepted);
        assert_eq!(host.view().revision, host.pane_projection().borrow().revision);

        let _ = host.return_to_live();
        assert_eq!(host.view().revision, host.pane_projection().borrow().revision);
        assert_eq!(host.view().revision, live_revision);

        let _ = host.scrub_to(6);
        let _ = host.branch_here();
        assert_eq!(host.view().revision, host.pane_projection().borrow().revision);
        assert_eq!(host.view().revision, 6);

        let exported = host.export().expect("export");
        let mut restored = PortalHost::new();
        restored.import(&exported).expect("import");
        assert_eq!(
            restored.view().revision,
            restored.pane_projection().borrow().revision
        );
        assert_eq!(restored.view(), host.view());
    }

    #[test]
    fn embedded_input_updates_the_one_host_model() {
        let mut host = PortalHost::new();
        let cell = host.pane_projection();
        let before = host.len();
        let transition = host.dispatch(press(SurfaceKeyCode::Down));
        assert!(transition.accepted);
        assert_eq!(host.len(), before + 1);
        assert_eq!(cell.borrow().revision, host.view().revision);
        assert_eq!(cell.borrow().table.cursor, host.view().table.cursor);
    }

    #[test]
    fn portal_receipt_matches_the_model_reference() {
        let mut host = PortalHost::new();
        for input in rats_workbench::fixture_inputs() {
            let _ = host.dispatch(input);
        }
        let receipt = host.surface_receipt();
        assert_eq!(receipt.steps.len(), rats_workbench::fixture_inputs().len());
        if let Err(difference) = rats_workbench::compare_receipts(
            "met-workbench-portal",
            &receipt,
            &rats_workbench::reference_receipt(),
        ) {
            panic!("{difference}");
        }
    }

    #[test]
    fn portal_trace_matches_the_model_reference() {
        let mut host = PortalHost::new();
        for input in rats_workbench::fixture_inputs() {
            let _ = host.dispatch(input);
        }
        let (initial, steps) = host.trace().expect("trace");
        let (reference_initial, reference_steps) = rats_workbench::reference_trace();
        assert_eq!(initial, reference_initial);
        assert_eq!(steps.len(), reference_steps.len());
        for (index, (step, reference)) in steps.iter().zip(&reference_steps).enumerate() {
            assert_eq!(step, reference, "step={:03}", index + 1);
        }
    }

    #[test]
    fn time_travel_never_executes_effects_or_mutates_the_log() {
        let mut host = PortalHost::new();
        for _ in 0..30 {
            let _ = host.dispatch(press(SurfaceKeyCode::Down));
        }
        let length = host.len();
        let transition = host.scrub_to(10);
        assert!(transition.accepted);
        assert!(transition.effects.is_empty());
        assert!(!transition.effects_run);
        assert_eq!(host.len(), length);
        assert_eq!(host.position(), 10);
        assert!(!host.is_live());
        let transition = host.dispatch(press(SurfaceKeyCode::Down));
        assert!(!transition.accepted);
        assert_eq!(host.len(), length);
        let transition = host.return_to_live();
        assert!(transition.accepted);
        assert!(host.is_live());
        assert_eq!(host.position(), length);
    }

    #[test]
    fn two_hundred_message_session_round_trips_through_a_rats_sim_fixture() {
        let mut host = PortalHost::new();
        for index in 0..200_u32 {
            let input = match index % 5 {
                0 => press(SurfaceKeyCode::Down),
                1 => press(SurfaceKeyCode::PageDown),
                2 => press(SurfaceKeyCode::Up),
                3 => SurfaceInput::Key(SurfaceKey::new(
                    SurfaceKeyCode::Character('t'),
                    &[KeyModifier::Control],
                )),
                _ => SurfaceInput::Noop,
            };
            let transition = host.dispatch(input);
            assert!(!transition.effects_run);
        }
        let live_view = host.view();
        let live_receipt = host.surface_receipt().render();
        let transition = host.scrub_to(120);
        assert!(transition.accepted);
        assert!(transition.effects.is_empty());
        let transition = host.scrub_to(200);
        assert!(transition.accepted);
        assert_eq!(host.view(), live_view);

        let exported = host.export().expect("export");
        let mut restored = PortalHost::new();
        restored.import(&exported).expect("import");
        assert_eq!(restored.view(), live_view);
        assert_eq!(restored.surface_receipt().render(), live_receipt);
    }

    #[test]
    fn branch_truncates_and_export_import_round_trips() {
        let mut host = PortalHost::new();
        for _ in 0..12 {
            let _ = host.dispatch(press(SurfaceKeyCode::Down));
        }
        let _ = host.scrub_to(5);
        let transition = host.branch_here();
        assert!(transition.accepted);
        assert_eq!(host.len(), 5);
        assert!(host.is_live());
        let exported = host.export().expect("export");
        let mut restored = PortalHost::new();
        restored.import(&exported).expect("import");
        assert_eq!(restored.view(), host.view());
        assert_eq!(restored.export().expect("export"), exported);
    }

    #[test]
    fn exported_log_is_a_rats_sim_replay_fixture() {
        let mut host = PortalHost::new();
        for input in rats_workbench::fixture_inputs() {
            let _ = host.dispatch(input);
        }
        let exported = host.export().expect("export");
        let fixture = ReplayFixture::parse(&exported).expect("rats-sim fixture");
        assert_eq!(fixture.subject().id(), TRACE_SUBJECT);
        assert_eq!(fixture.subject().version(), TRACE_VERSION);
        assert_eq!(fixture.inputs().len(), host.len());
        assert_eq!(
            fixture.inputs(),
            &rats_workbench::encoded_fixture_inputs()[..]
        );
        let tampered = exported.replacen("input=key:tab", "input=key:down", 1);
        let mut restored = PortalHost::new();
        let error = restored.import(&tampered).expect_err("drift must fail");
        assert!(error.detail().contains("step="), "{error}");
    }

    #[test]
    fn dom_keyboard_normalizes_to_the_canonical_strokes() {
        assert_eq!(
            normalize_key(&Key::Character("p".to_string()), Modifiers::CONTROL),
            Some(SurfaceInput::Key(SurfaceKey::new(
                SurfaceKeyCode::Character('p'),
                &[KeyModifier::Control],
            )))
        );
        assert_eq!(
            normalize_key(&Key::ArrowDown, Modifiers::default()),
            Some(SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Down)))
        );
        assert_eq!(
            normalize_key(&Key::Character("x".to_string()), Modifiers::default()),
            Some(SurfaceInput::Text("x".to_string()))
        );
    }

    #[test]
    fn keyboard_tree_selection_appears_in_both_panes() {
        let mut host = PortalHost::new();
        let start = host.len();
        for (step, (key, modifiers)) in [
            (Key::Tab, Modifiers::default()),
            (Key::ArrowDown, Modifiers::default()),
            (Key::Character(" ".to_string()), Modifiers::default()),
        ]
        .into_iter()
        .enumerate()
        {
            let input = normalize_key(&key, modifiers).expect("DOM key normalizes");
            let transition = host.dispatch(input);
            assert!(transition.accepted, "step {step}");
            assert_eq!(host.len(), start + step + 1, "one log entry per dispatch");
        }
        let view = host.view();
        let selected = view.tree.selected.expect("tree selection");
        assert!(dom_tree_rows(&host).contains(&selected));
        assert_eq!(embedded_tree_rows(&host), dom_tree_rows(&host));
        assert_eq!(host.pane_projection().borrow().tree.selected, Some(selected));
        assert_eq!(view.tree.cursor, 1);
    }

    #[test]
    fn every_fixture_key_survives_dom_normalization() {
        for input in rats_workbench::fixture_inputs() {
            let SurfaceInput::Key(key) = &input else {
                continue;
            };
            let dom_key = match key.code() {
                SurfaceKeyCode::Character(character) => Key::Character(character.to_string()),
                SurfaceKeyCode::Enter => Key::Enter,
                SurfaceKeyCode::Escape => Key::Escape,
                SurfaceKeyCode::Tab | SurfaceKeyCode::BackTab => Key::Tab,
                SurfaceKeyCode::Up => Key::ArrowUp,
                SurfaceKeyCode::Down => Key::ArrowDown,
                SurfaceKeyCode::Left => Key::ArrowLeft,
                SurfaceKeyCode::Right => Key::ArrowRight,
                SurfaceKeyCode::Home => Key::Home,
                SurfaceKeyCode::End => Key::End,
                SurfaceKeyCode::PageUp => Key::PageUp,
                SurfaceKeyCode::PageDown => Key::PageDown,
                SurfaceKeyCode::Backspace => Key::Backspace,
                SurfaceKeyCode::Delete => Key::Delete,
            };
            let mut modifiers = Modifiers::default();
            for modifier in key.modifiers() {
                modifiers |= match modifier {
                    KeyModifier::Control => Modifiers::CONTROL,
                    KeyModifier::Alt => Modifiers::ALT,
                    KeyModifier::Shift => Modifiers::SHIFT,
                    KeyModifier::Meta => Modifiers::META,
                };
            }
            assert_eq!(
                normalize_key(&dom_key, modifiers),
                Some(input.clone()),
                "{}",
                key.encode()
            );
        }
    }
}
