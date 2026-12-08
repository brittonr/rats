//! Notifications/ActivityCenter mounted fixture over the production toast stack.

use crossterm::event::KeyCode;
use rat_widgets::notification_paint::{
    NotificationStackIntent, NotificationStackWidget, notification_stack_command,
};
use rat_widgets::theme::WidgetTheme;
use ratcore::hash::blake3_hex;
use ratcore::headless_components::{CoreTenFamily, MountedFamilyPtyReceipt};
use ratcore::notification_activity_center::{
    NotificationActivityState, NotificationDiagnosticCode, NotificationId, NotificationLifecycle,
    NotificationRecord, NotificationSeverity, NotificationTime, apply_notification_command,
    project_notification_surfaces,
};

use crate::harness;

const FACTS: &[&str] = &[
    "mounted",
    "status-nodes",
    "dismiss-committed",
    "stale-dismiss-refused",
    "cleanup",
];
const MAX_EVENTS: usize = 8;
const NOW: NotificationTime = NotificationTime::from_timeline_tick(10);
const BUILD: &str = "notification.build";
const DISK: &str = "notification.disk";

struct Fixture {
    state: NotificationActivityState,
    mounted_toasts: usize,
    status_nodes: usize,
    dismiss_committed: bool,
    stale_dismiss_refused: bool,
    frames: usize,
}

impl Fixture {
    fn new() -> Self {
        let state = NotificationActivityState::new(
            vec![
                NotificationRecord::new_at_timeline_tick(
                    BUILD,
                    "Build finished",
                    NotificationSeverity::Success,
                    5,
                ),
                NotificationRecord::new_at_timeline_tick(
                    DISK,
                    "Disk space low",
                    NotificationSeverity::Warning,
                    6,
                ),
            ],
            Vec::new(),
        );
        Self {
            state,
            mounted_toasts: 0,
            status_nodes: 0,
            dismiss_committed: false,
            stale_dismiss_refused: false,
            frames: 0,
        }
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        self.frames = self.frames.saturating_add(1);
        let surfaces = project_notification_surfaces(&self.state, NOW);
        if self.mounted_toasts == 0 {
            self.mounted_toasts = surfaces.toast_stack.len();
            let widget = NotificationStackWidget::new(&surfaces.toast_stack)
                .with_theme(WidgetTheme::default());
            self.status_nodes = widget.status_nodes().len();
        }
        let widget = NotificationStackWidget::new(&surfaces.toast_stack)
            .with_theme(WidgetTheme::default());
        frame.render_widget(&widget, frame.area());
    }

    fn handle(&mut self, key: KeyCode) -> Result<(), &'static str> {
        if key != KeyCode::Char('d') {
            return Ok(());
        }
        let command = notification_stack_command(
            NotificationId::new(DISK),
            NotificationStackIntent::Dismiss,
        );
        let outcome = apply_notification_command(&self.state, command);
        if !self.dismiss_committed {
            if outcome.diagnostic.is_some()
                || !outcome
                    .state
                    .notifications
                    .iter()
                    .any(|record| {
                        record.id.as_str() == DISK
                            && record.lifecycle == NotificationLifecycle::Dismissed
                    })
            {
                return Err("dismiss-not-committed");
            }
            self.state = outcome.state;
            self.dismiss_committed = true;
            return Ok(());
        }
        let Some(diagnostic) = outcome.diagnostic else {
            return Err("stale-dismiss-not-refused");
        };
        let toasts = project_notification_surfaces(&self.state, NOW).toast_stack.len();
        self.stale_dismiss_refused = diagnostic.code == NotificationDiagnosticCode::StaleId
            && toasts == 1
            && outcome.state == self.state;
        Ok(())
    }

    fn validate(&self) -> Result<(), &'static str> {
        if self.mounted_toasts != 2
            || self.status_nodes < 2
            || !self.dismiss_committed
            || !self.stale_dismiss_refused
            || project_notification_surfaces(&self.state, NOW).toast_stack.len() != 1
            || self.frames < 3
        {
            return Err("final-state-mismatch");
        }
        Ok(())
    }

    fn receipt(&self) -> Result<MountedFamilyPtyReceipt, &'static str> {
        self.validate()?;
        let observation = format!(
            "notifications|toasts={}|status_nodes={}|dismissed={}|stale_refused={}",
            self.mounted_toasts,
            self.status_nodes,
            self.dismiss_committed,
            self.stale_dismiss_refused,
        );
        MountedFamilyPtyReceipt::new(
            CoreTenFamily::NotificationsActivityCenter,
            FACTS,
            blake3_hex(observation.as_bytes()),
            &[],
            true,
        )
        .map_err(|_| "receipt-invalid")
    }
}

pub fn run() -> Result<MountedFamilyPtyReceipt, &'static str> {
    let mut fixture = Fixture::new();
    let mut terminal = harness::open_terminal()?;
    let result = drive(&mut terminal, &mut fixture);
    harness::close_terminal(&mut terminal)?;
    result?;
    fixture.receipt()
}

fn drive(
    terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
    fixture: &mut Fixture,
) -> Result<(), &'static str> {
    harness::draw(terminal, |frame| fixture.render(frame))?;
    for _ in 0..MAX_EVENTS {
        let Some(key) = harness::read_key()? else {
            return Err("event-timeout");
        };
        if key == KeyCode::Char('q') {
            fixture.validate()?;
            return Ok(());
        }
        fixture.handle(key)?;
        harness::draw(terminal, |frame| fixture.render(frame))?;
    }
    Err("event-capacity")
}

pub fn self_test() -> Result<(), &'static str> {
    let fixture = Fixture::new();
    if project_notification_surfaces(&fixture.state, NOW)
        .toast_stack
        .len()
        != 2
    {
        return Err("self-test-fixture");
    }
    Ok(())
}
