//! Ratzilla entry and mount for the Workbench surface.
//!
//! The mount holds no model: its draw callback reads the caller-owned
//! [`Shell`] every animation frame and feeds normalized input back into it.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;

use ratzilla::event::{KeyCode, KeyEvent};
use ratzilla::ratatui::Terminal;
use ratzilla::{DomBackend, WebRenderer};
use rats_workbench::message::{
    KeyModifier, SurfaceInput, SurfaceKey, SurfaceKeyCode,
};

use crate::app::{Shell, ShellMessage};
use crate::view;

/// Maximum queued key inputs buffered during a re-entrant callback.
const MAX_PENDING_INPUTS: usize = 256;

/// Bounded non-re-entrant FIFO queue guarding `Rc<RefCell<...>>` callback dispatch.
struct NonReentrantInputQueue {
    pending: RefCell<VecDeque<SurfaceInput>>,
    is_pumping: Cell<bool>,
}

struct PumpGuard<'a>(&'a Cell<bool>);

impl Drop for PumpGuard<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

impl NonReentrantInputQueue {
    fn new() -> Self {
        Self {
            pending: RefCell::new(VecDeque::with_capacity(16)),
            is_pumping: Cell::new(false),
        }
    }

    fn dispatch(&self, input: SurfaceInput, mut handle: impl FnMut(SurfaceInput)) {
        {
            let mut pending = self.pending.borrow_mut();
            if pending.len() >= MAX_PENDING_INPUTS {
                pending.pop_front();
            }
            pending.push_back(input);
        }
        if self.is_pumping.replace(true) {
            return;
        }
        let _guard = PumpGuard(&self.is_pumping);
        loop {
            let next = self.pending.borrow_mut().pop_front();
            let Some(item) = next else {
                break;
            };
            handle(item);
        }
    }
}

/// Input callback shared with an external host-owned model.
pub type InputCallback = Rc<RefCell<Option<Box<dyn FnMut(SurfaceInput)>>>>;

/// Projection cell shared with an external host-owned model.
pub type ProjectionCell = Rc<RefCell<rats_workbench::projection::WorkbenchView>>;

/// Runs the standalone Workbench Ratzilla application.
///
/// # Errors
///
/// Returns an error when the DOM backend cannot initialize.
pub fn run_standalone() -> io::Result<()> {
    mount(None)
}

/// Mounts a Workbench Ratzilla pane in `host_id` (or the whole body when
/// `None`) over a caller-owned shell.
///
/// # Errors
///
/// Returns an error when the DOM backend or event handlers cannot attach.
pub fn mount(host_id: Option<&str>) -> io::Result<()> {
    let shell = Rc::new(RefCell::new(Shell::new()));
    mount_shared(shell, host_id)
}

/// Mounts a Workbench pane over an existing shared shell.
///
/// The portal host owns the only `Shell`; this mount only reads projections and
/// forwards normalized input.
///
/// # Errors
///
/// Returns an error when the backend or event handlers cannot attach.
pub fn mount_shared(shell: Rc<RefCell<Shell>>, host_id: Option<&str>) -> io::Result<()> {
    let backend = match host_id {
        Some(id) => DomBackend::new_by_id(id),
        None => DomBackend::new(),
    }
    .map_err(io::Error::other)?;
    let mut terminal = Terminal::new(backend)?;
    let input_shell = Rc::clone(&shell);
    let key_host = host_id.map(str::to_string);
    let input_queue = Rc::new(NonReentrantInputQueue::new());
    terminal
        .on_key_event(move |event| {
            let Some(input) = normalize_key(event) else {
                if let Ok(shell_ref) = input_shell.try_borrow() {
                    let view = shell_ref.view();
                    drop(shell_ref);
                    tag_surface(key_host.as_deref(), &view, STANDALONE_BINDING);
                }
                return;
            };
            input_queue.dispatch(input, |queued| {
                let update = input_shell
                    .borrow_mut()
                    .update(ShellMessage::Input(queued));
                for effect in update.effects {
                    let _ = input_shell
                        .borrow_mut()
                        .complete_effect(effect, rats_workbench::message::EffectOutcome::Ok);
                }
                let view = input_shell.borrow().view();
                tag_surface(key_host.as_deref(), &view, STANDALONE_BINDING);
            });
        })
        .map_err(io::Error::other)?;
    let draw_host = host_id.map(str::to_string);
    terminal.draw_web(move |frame| {
        let area = frame.area();
        let Ok(mut shell_ref) = shell.try_borrow_mut() else {
            return;
        };
        shell_ref.resize_if_changed(area.width, area.height);
        let view = shell_ref.view();
        drop(shell_ref);
        view::draw(frame, &view);
        tag_surface(draw_host.as_deref(), &view, STANDALONE_BINDING);
    });
    Ok(())
}

/// Mounts a display-only Workbench pane for a host that owns the model.
///
/// The external host stores the only model and supplies every projection
/// through `projection`; this mount forwards normalized input through
/// `on_input` and never stores model state.
///
/// # Errors
///
/// Returns an error when the backend or event handlers cannot attach.
pub fn mount_external(
    host_id: &str,
    projection: ProjectionCell,
    on_input: InputCallback,
) -> io::Result<()> {
    let backend = DomBackend::new_by_id(host_id).map_err(io::Error::other)?;
    let mut terminal = Terminal::new(backend)?;
    if let Some(host) = host_element(Some(host_id)) {
        let _ = host.set_attribute(
            "data-workbench-host-size",
            &format!("{}x{}", host.client_width(), host.client_height()),
        );
    }
    let callback = Rc::clone(&on_input);
    let host = host_id.to_string();
    let tag_projection = Rc::clone(&projection);
    let input_queue = Rc::new(NonReentrantInputQueue::new());
    terminal
        .on_key_event(move |event| {
            if let Some(input) = normalize_key(event) {
                input_queue.dispatch(input, |queued| {
                    if let Ok(mut cb_ref) = callback.try_borrow_mut() {
                        if let Some(cb) = cb_ref.as_mut() {
                            cb(queued);
                        }
                    }
                    if let Ok(proj_ref) = tag_projection.try_borrow() {
                        let snapshot = proj_ref.clone();
                        drop(proj_ref);
                        tag_surface(Some(&host), &snapshot, SINK_BINDING);
                    }
                });
            }
        })
        .map_err(io::Error::other)?;
    let host = host_id.to_string();
    terminal.draw_web(move |frame| {
        let Ok(proj_ref) = projection.try_borrow() else {
            return;
        };
        let view = proj_ref.clone();
        drop(proj_ref);
        view::draw(frame, &view);
        tag_surface(Some(&host), &view, SINK_BINDING);
        let area = frame.area();
        tag_backend_size(Some(&host), area.width, area.height);
    });
    Ok(())
}

/// Binding a mount reports as its bounded surface fact.
const SINK_BINDING: &str = "portal-embedded";

/// Binding a self-owned mount reports as its bounded surface fact.
const STANDALONE_BINDING: &str = "standalone";

/// Returns the mount host element, or the document body when `None`.
fn host_element(host_id: Option<&str>) -> Option<web_sys::Element> {
    let document = web_sys::window()?.document()?;
    match host_id {
        Some(id) => document.get_element_by_id(id),
        None => document.body().map(Into::into),
    }
}

/// Publishes the live ratatui buffer area.
///
/// The exact-Chromium harness compares this with the number of cells the DOM
/// backend allocated; a stale buffer and a re-measured grid differ here.
fn tag_backend_size(host_id: Option<&str>, width: u16, height: u16) {
    let Some(host) = host_element(host_id) else {
        return;
    };
    let _ = host.set_attribute("data-workbench-backend-size", &format!("{width}x{height}"));
}

/// Publishes the shared model facts a host can read without a second model.
fn tag_surface(
    host_id: Option<&str>,
    view: &rats_workbench::projection::WorkbenchView,
    binding: &str,
) {
    let Some(host) = host_element(host_id) else {
        return;
    };
    let _ = host.set_attribute("data-workbench-surface", "rat-workbench");
    let _ = host.set_attribute("data-workbench-binding", binding);
    let _ = host.set_attribute("data-workbench-revision", &view.revision.to_string());
    let _ = host.set_attribute(
        "data-workbench-tree-selected",
        &view
            .tree
            .selected
            .map_or_else(|| "none".to_string(), |node| node.to_string()),
    );
    let _ = host.set_attribute(
        "data-workbench-table-selected",
        &view
            .table
            .selected
            .map_or_else(|| "none".to_string(), |id| id.to_string()),
    );
}

/// Normalizes a Ratzilla key event to model input.
#[must_use]
pub fn normalize_key(event: KeyEvent) -> Option<SurfaceInput> {
    let mut modifiers = Vec::new();
    if event.ctrl {
        modifiers.push(KeyModifier::Control);
    }
    if event.alt {
        modifiers.push(KeyModifier::Alt);
    }
    if event.shift {
        modifiers.push(KeyModifier::Shift);
    }
    let code = match event.code {
        KeyCode::Char(character) => {
            let character = character.to_ascii_lowercase();
            if modifiers.is_empty() && !matches!(character, ' ' | '/') {
                return Some(SurfaceInput::Text(character.to_string()));
            }
            SurfaceKeyCode::Character(character)
        }
        KeyCode::Enter => SurfaceKeyCode::Enter,
        KeyCode::Esc => SurfaceKeyCode::Escape,
        KeyCode::Tab => SurfaceKeyCode::Tab,
        KeyCode::Up => SurfaceKeyCode::Up,
        KeyCode::Down => SurfaceKeyCode::Down,
        KeyCode::Left => SurfaceKeyCode::Left,
        KeyCode::Right => SurfaceKeyCode::Right,
        KeyCode::Home => SurfaceKeyCode::Home,
        KeyCode::End => SurfaceKeyCode::End,
        KeyCode::PageUp => SurfaceKeyCode::PageUp,
        KeyCode::PageDown => SurfaceKeyCode::PageDown,
        KeyCode::Backspace => SurfaceKeyCode::Backspace,
        KeyCode::Delete => SurfaceKeyCode::Delete,
        KeyCode::F(_) | KeyCode::Unidentified => return None,
    };
    Some(SurfaceInput::Key(SurfaceKey::new(code, &modifiers)))
}
