use std::fs;
use std::io::{self, IsTerminal as _, stdout};
use std::path::Path;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use rat_widgets::{ProjectedTabBar, SubwayTabsAdapter, TerminalTabKey};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratcore::headless_components::{
    MountedTabsDelivery, MountedTabsFocusObservation, MountedTabsReceipt, MountedTabsTarget,
    MountedTabsTransitionClass, TabDescriptor, TabId, TabPanelDescriptor, TabPanelId, TabSlotId,
    TabsActivationPolicy, TabsCatalog, TabsIntent, TabsOrientation, TabsTransition,
    TabsTransitionEvent,
};

const TIMEOUT: Duration = Duration::from_secs(5);
const MAX_EVENTS: usize = 8;

fn main() {
    if let Err(code) = run() {
        eprintln!("mounted tabs PTY harness failed: {code}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), &'static str> {
    let mut args = std::env::args_os();
    let _program = args.next();
    let mode = args.next().ok_or("usage")?;
    if mode == "--self-test" {
        return self_test();
    }
    if mode != "--fixture" {
        return Err("usage");
    }
    let output = args.next().ok_or("usage")?;
    if args.next().is_some() {
        return Err("usage");
    }
    let output = Path::new(&output);
    if output.exists() {
        fs::remove_file(output).map_err(|_| "stale-receipt-remove")?;
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("not-a-pty");
    }
    let receipt = run_fixture()?;
    let pending = output.with_extension("pending");
    fs::write(&pending, receipt.render()).map_err(|_| "receipt-write")?;
    fs::rename(pending, output).map_err(|_| "receipt-publish")
}

fn run_fixture() -> Result<MountedTabsReceipt, &'static str> {
    let mut adapter = fixture_adapter().map_err(|_| "fixture-invalid")?;
    let initial_generation = adapter.projection().generation;
    let mut transitions = Vec::new();
    let mut terminal = open_terminal()?;
    let result = drive_fixture(&mut terminal, &mut adapter, &mut transitions);
    close_terminal(&mut terminal)?;
    result?;
    let projection = adapter.projection();
    let selected = projection
        .tabs
        .iter()
        .find(|tab| tab.is_selected())
        .map(|tab| tab.id.clone())
        .ok_or("selected-missing")?;
    let focused = projection
        .tabs
        .iter()
        .find(|tab| tab.is_focused())
        .map(|tab| tab.id.clone())
        .ok_or("focused-missing")?;
    transitions.push(MountedTabsTransitionClass::Cleaned);
    MountedTabsReceipt::new(
        "tabs.horizontal-manual.v1",
        MountedTabsTarget::SubwayratLinuxPty,
        MountedTabsDelivery::CrosstermPty,
        initial_generation,
        projection.generation,
        selected,
        focused,
        transitions,
        ratcore::focus::semantic_snapshot_hash(&projection.semantics),
        MountedTabsFocusObservation::RatatuiFocusedFrame,
        vec!["none".to_string()],
        true,
    )
    .map_err(|_| "receipt-invalid")
}

fn open_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>, &'static str> {
    enable_raw_mode().map_err(|_| "raw-mode-enable")?;
    let mut output = stdout();
    if execute!(output, EnterAlternateScreen).is_err() {
        let _ = disable_raw_mode();
        return Err("alternate-screen-enter");
    }
    Terminal::new(CrosstermBackend::new(output)).map_err(|_| "terminal-open")
}

fn close_terminal(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), &'static str> {
    let leave = execute!(terminal.backend_mut(), LeaveAlternateScreen)
        .map_err(|_| "alternate-screen-leave");
    let raw = disable_raw_mode().map_err(|_| "raw-mode-disable");
    let cursor = terminal.show_cursor().map_err(|_| "cursor-restore");
    leave?;
    raw?;
    cursor
}

fn drive_fixture(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    adapter: &mut SubwayTabsAdapter,
    transitions: &mut Vec<MountedTabsTransitionClass>,
) -> Result<(), &'static str> {
    draw_frame(terminal, adapter)?;
    transitions.push(MountedTabsTransitionClass::FrameRendered);
    for _ in 0..MAX_EVENTS {
        if !event::poll(TIMEOUT).map_err(|_| "event-poll")? {
            return Err("event-timeout");
        }
        let Event::Key(key) = event::read().map_err(|_| "event-read")? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.code == KeyCode::Char('q') {
            let projection = adapter.projection();
            if !projection.tabs.iter().any(|tab| {
                tab.id.as_str() == "tab.details" && tab.is_selected() && tab.is_focused()
            }) {
                return Err("final-state-mismatch");
            }
            return Ok(());
        }
        let terminal_key = match key.code {
            KeyCode::Right => TerminalTabKey::Right,
            KeyCode::Enter => TerminalTabKey::Enter,
            _ => TerminalTabKey::Other,
        };
        let Some(transition) = adapter.handle_key(terminal_key) else {
            transitions.push(MountedTabsTransitionClass::Rejected);
            continue;
        };
        apply_caller_commit(adapter, transition, transitions);
        draw_frame(terminal, adapter)?;
        transitions.push(MountedTabsTransitionClass::FrameRendered);
    }
    Err("event-capacity")
}

fn draw_frame(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    adapter: &SubwayTabsAdapter,
) -> Result<(), &'static str> {
    let projection = adapter.projection();
    terminal
        .draw(|frame| {
            let area = frame.area();
            let line = Rect::new(area.x, area.y, area.width, area.height.min(3));
            ProjectedTabBar::new(&projection).render(frame, line, None);
        })
        .map(|_| ())
        .map_err(|_| "frame-render")
}

fn apply_caller_commit(
    adapter: &mut SubwayTabsAdapter,
    transition: TabsTransition,
    transitions: &mut Vec<MountedTabsTransitionClass>,
) {
    append_transition(&transition, transitions);
    for intent in transition.intents {
        let TabsIntent::SelectionProposed { tab_id, .. } = intent;
        let committed = adapter.commit_selection(tab_id);
        append_transition(&committed, transitions);
    }
}

fn append_transition(
    transition: &TabsTransition,
    transitions: &mut Vec<MountedTabsTransitionClass>,
) {
    if transition.events.is_empty() && !transition.diagnostics.is_empty() {
        transitions.push(MountedTabsTransitionClass::Rejected);
    }
    transitions.extend(transition.events.iter().filter_map(|event| match event {
        TabsTransitionEvent::FocusChanged(_) => Some(MountedTabsTransitionClass::FocusChanged),
        TabsTransitionEvent::SelectionProposed(_) => {
            Some(MountedTabsTransitionClass::SelectionProposed)
        }
        TabsTransitionEvent::SelectionCommitted(_) => {
            Some(MountedTabsTransitionClass::SelectionCommitted)
        }
        TabsTransitionEvent::CatalogReplaced
        | TabsTransitionEvent::OrientationChanged(_)
        | TabsTransitionEvent::ActivationPolicyChanged(_) => None,
    }));
}

fn fixture_adapter() -> Result<SubwayTabsAdapter, Vec<ratcore::headless_components::TabsDiagnostic>>
{
    SubwayTabsAdapter::new(
        fixture_catalog(),
        TabId::new("tab.overview"),
        TabId::new("tab.overview"),
        TabsOrientation::Horizontal,
        TabsActivationPolicy::Manual,
    )
}

fn fixture_catalog() -> TabsCatalog {
    let rows = [
        ("tab.overview", "Overview", false, false),
        ("tab.disabled", "Disabled", true, false),
        ("tab.hidden", "Hidden", false, true),
        ("tab.details", "Details", false, false),
        ("tab.history", "History", false, false),
    ];
    TabsCatalog {
        tabs: rows
            .iter()
            .map(|(id, label, disabled, hidden)| TabDescriptor {
                id: TabId::new(*id),
                panel_id: TabPanelId::new(id.replacen("tab.", "panel.", 1)),
                label: (*label).to_string(),
                is_disabled: *disabled,
                is_hidden: *hidden,
            })
            .collect(),
        panels: rows
            .iter()
            .map(|(id, _, _, _)| TabPanelDescriptor {
                id: TabPanelId::new(id.replacen("tab.", "panel.", 1)),
                slot_id: TabSlotId::new(id.replacen("tab.", "slot.", 1)),
            })
            .collect(),
    }
}

fn self_test() -> Result<(), &'static str> {
    let adapter = fixture_adapter().map_err(|_| "self-test-fixture")?;
    let projection = adapter.projection();
    if projection.tabs.len() != 5
        || projection
            .tabs
            .iter()
            .filter(|tab| !tab.is_hidden())
            .count()
            != 4
        || !projection.tabs[1].is_disabled()
        || !projection.tabs[2].is_hidden()
    {
        return Err("self-test-projection");
    }
    Ok(())
}
