//! Dialog/Sheet mounted fixture over `rat-chrome`'s production dialog frame.

use crossterm::event::KeyCode;
use rat_chrome::dialog::{DialogModel, DialogStyle, render_dialog_frame};
use ratatui::widgets::Paragraph;
use ratcore::hash::blake3_hex;
use ratcore::headless_components::{CoreTenFamily, MountedFamilyPtyReceipt};

use crate::harness;

const FACTS: &[&str] = &[
    "mounted",
    "focus-moved",
    "activation-committed",
    "dismissed",
    "post-dismiss-refused",
];
const MAX_EVENTS: usize = 8;

struct Fixture {
    model: DialogModel,
    initial_focus: usize,
    focus_moved: bool,
    activated: Option<String>,
    dismissed: bool,
    post_dismiss_refused: bool,
    frames: usize,
}

impl Fixture {
    fn new() -> Self {
        let model = DialogModel::new("Remove workspace?", ["Cancel", "Apply"])
            .with_focused_button(0)
            .with_dim(true);
        let initial_focus = model.focused_button;
        Self {
            model,
            initial_focus,
            focus_moved: false,
            activated: None,
            dismissed: false,
            post_dismiss_refused: false,
            frames: 0,
        }
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        self.frames = self.frames.saturating_add(1);
        if self.dismissed {
            frame.render_widget(Paragraph::new("dialog dismissed"), frame.area());
            return;
        }
        render_dialog_frame(frame, frame.area(), &self.model, &DialogStyle::default());
    }

    fn handle(&mut self, key: KeyCode) -> Result<(), &'static str> {
        match key {
            KeyCode::Right => {
                if self.model.move_right() == Some(1) {
                    self.focus_moved = true;
                }
            }
            KeyCode::Enter => {
                if self.dismissed {
                    self.post_dismiss_refused = true;
                    return Ok(());
                }
                let (_, label) = self.model.activate().ok_or("activation-missing")?;
                self.activated = Some(label);
                self.dismissed = true;
            }
            _ => {}
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), &'static str> {
        if self.initial_focus != 0
            || !self.focus_moved
            || self.model.focused_button != 1
            || self.activated.as_deref() != Some("Apply")
            || !self.dismissed
            || !self.post_dismiss_refused
            || self.frames < 3
        {
            return Err("final-state-mismatch");
        }
        Ok(())
    }

    fn receipt(&self) -> Result<MountedFamilyPtyReceipt, &'static str> {
        self.validate()?;
        let observation = format!(
            "dialog|initial_focus={}|focus={}|action={}|dismissed={}|refused={}",
            self.initial_focus,
            self.model.focused_button,
            self.activated.as_deref().unwrap_or("none"),
            self.dismissed,
            self.post_dismiss_refused,
        );
        MountedFamilyPtyReceipt::new(
            CoreTenFamily::DialogSheet,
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
    if fixture.model.buttons.len() != 2
        || fixture.initial_focus != 0
        || fixture.model.activate().is_none()
    {
        return Err("self-test-fixture");
    }
    Ok(())
}
