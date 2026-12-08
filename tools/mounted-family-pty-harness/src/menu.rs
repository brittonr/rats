//! Menu/ContextMenu mounted fixture over `rat-chrome`'s production context menu.

use crossterm::event::KeyCode;
use rat_chrome::context_menu::{ContextMenuAnchor, ContextMenuModel, render_context_menu};
use rat_chrome::menu_item::MenuItem;
use rat_chrome::DropdownStyle;
use ratatui::widgets::Paragraph;
use ratcore::hash::blake3_hex;
use ratcore::headless_components::{CoreTenFamily, MountedFamilyPtyReceipt};

use crate::harness;

const FACTS: &[&str] = &[
    "mounted",
    "disabled-focus-refused",
    "disabled-skipped",
    "submenu-entered",
    "activation-committed",
];
const MAX_EVENTS: usize = 8;
const DISABLED_INDEX: usize = 1;
const SUBMENU_INDEX: usize = 3;

struct Fixture {
    model: ContextMenuModel,
    disabled_focus_refused: bool,
    disabled_skipped: bool,
    submenu_entered: bool,
    activated: Option<String>,
    frames: usize,
}

impl Fixture {
    fn new() -> Self {
        let items = vec![
            MenuItem::action_with_accel("Open", "Ctrl+O"),
            MenuItem::disabled_action("Delete"),
            MenuItem::separator(),
            MenuItem::submenu(
                "More",
                vec![MenuItem::action("Rename"), MenuItem::action("Share")],
            ),
        ];
        let mut model = ContextMenuModel::new(items).with_anchor(ContextMenuAnchor::new(4, 2));
        model.show(ContextMenuAnchor::new(4, 2));
        Self {
            model,
            disabled_focus_refused: false,
            disabled_skipped: false,
            submenu_entered: false,
            activated: None,
            frames: 0,
        }
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        self.frames = self.frames.saturating_add(1);
        if self.model.visible {
            let _ = render_context_menu(
                frame,
                frame.area(),
                &self.model,
                &DropdownStyle::default(),
            );
        } else {
            frame.render_widget(Paragraph::new("menu dismissed"), frame.area());
        }
    }

    fn handle(&mut self, key: KeyCode) -> Result<(), &'static str> {
        match key {
            KeyCode::Char('d') => {
                let focused_before = self.model.nav.focused();
                let accepted = {
                    let items = &self.model.items;
                    self.model.nav.set_focus(items, DISABLED_INDEX)
                };
                self.disabled_focus_refused =
                    !accepted && self.model.nav.focused() == focused_before;
            }
            KeyCode::Down => {
                let focused = self.model.move_down();
                if focused == Some(SUBMENU_INDEX) {
                    self.disabled_skipped = true;
                }
            }
            KeyCode::Right => {
                if self.model.enter_submenu() {
                    self.submenu_entered = true;
                }
            }
            KeyCode::Enter => {
                if self.activated.is_some() {
                    return Ok(());
                }
                self.activated = self.model.activate();
            }
            _ => {}
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), &'static str> {
        if !self.disabled_focus_refused
            || !self.disabled_skipped
            || !self.submenu_entered
            || self.activated.as_deref() != Some("Share")
            || self.model.visible
            || self.frames < 4
        {
            return Err("final-state-mismatch");
        }
        Ok(())
    }

    fn receipt(&self) -> Result<MountedFamilyPtyReceipt, &'static str> {
        self.validate()?;
        let observation = format!(
            "menu|disabled_refused={}|disabled_skipped={}|submenu_entered={}|action={}|visible={}",
            self.disabled_focus_refused,
            self.disabled_skipped,
            self.submenu_entered,
            self.activated.as_deref().unwrap_or("none"),
            self.model.visible,
        );
        MountedFamilyPtyReceipt::new(
            CoreTenFamily::MenuContextMenuPopover,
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
    if !fixture.model.visible || fixture.model.nav.focused() != Some(0) {
        return Err("self-test-fixture");
    }
    Ok(())
}
