//! Listbox/Select mounted fixture over `rat-widgets`' production `SelectList`.

use crossterm::event::KeyCode;
use rat_widgets::select_list::SelectList;
use rat_widgets::theme::WidgetTheme;
use ratatui::widgets::Paragraph;
use ratcore::hash::blake3_hex;
use ratcore::headless_components::{CoreTenFamily, MountedFamilyPtyReceipt};

use crate::harness;

const FACTS: &[&str] = &[
    "mounted",
    "traversal",
    "selection-committed",
    "hidden-selection-refused",
    "selection-preserved",
];
const MAX_EVENTS: usize = 10;
const EXPECTED_SELECTED: usize = 2;

struct Fixture {
    list: SelectList,
    traversal: bool,
    committed: Option<String>,
    hidden_selection_refused: bool,
    selection_preserved: bool,
    frames: usize,
}

impl Fixture {
    fn new() -> Self {
        Self {
            list: SelectList::new(
                "Pick an option",
                vec!["Alpha", "Beta", "Gamma", "Delta"]
                    .into_iter()
                    .map(str::to_string)
                    .collect(),
            ),
            traversal: false,
            committed: None,
            hidden_selection_refused: false,
            selection_preserved: false,
            frames: 0,
        }
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        self.frames = self.frames.saturating_add(1);
        if self.list.model.visible {
            self.list
                .render_themed(frame, frame.area(), &WidgetTheme::default());
        } else {
            frame.render_widget(Paragraph::new("list hidden"), frame.area());
        }
    }

    fn handle(&mut self, key: KeyCode) -> Result<(), &'static str> {
        match key {
            KeyCode::Down => {
                self.list.move_down();
                if self.list.model.selected == EXPECTED_SELECTED {
                    self.traversal = true;
                }
            }
            KeyCode::Enter => {
                if self.list.model.visible {
                    if self.committed.is_none() {
                        self.committed = self.list.select();
                    }
                    return Ok(());
                }
                let selected_before = self.list.model.selected;
                let refused = self.list.select().is_none();
                self.hidden_selection_refused =
                    refused && self.list.model.selected == selected_before;
            }
            KeyCode::Char('h') => {
                self.list.model.visible = false;
            }
            KeyCode::Char('v') => {
                self.list.model.visible = true;
                self.selection_preserved = self.list.model.selected == EXPECTED_SELECTED
                    && self.list.select().as_deref() == Some("Gamma");
            }
            _ => {}
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), &'static str> {
        if !self.traversal
            || self.committed.as_deref() != Some("Gamma")
            || !self.hidden_selection_refused
            || !self.selection_preserved
            || !self.list.model.visible
            || self.frames < 5
        {
            return Err("final-state-mismatch");
        }
        Ok(())
    }

    fn receipt(&self) -> Result<MountedFamilyPtyReceipt, &'static str> {
        self.validate()?;
        let observation = format!(
            "listbox|selected={}|committed={}|hidden_refused={}|preserved={}",
            self.list.model.selected,
            self.committed.as_deref().unwrap_or("none"),
            self.hidden_selection_refused,
            self.selection_preserved,
        );
        MountedFamilyPtyReceipt::new(
            CoreTenFamily::ListboxSelectCombobox,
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
    let mut fixture = Fixture::new();
    fixture.list.move_down();
    if fixture.list.model.selected != 1 || fixture.list.select().as_deref() != Some("Beta") {
        return Err("self-test-fixture");
    }
    Ok(())
}
