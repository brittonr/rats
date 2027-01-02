use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use crate::browser_runtime::{
    BoundedDispatchQueue, BrowserGeometryFacts, BrowserGeometryState, BrowserInputSource,
    BrowserLifecycleState, DirtyFrameScheduler, ExtendedBrowserInput, ExtendedInputDiagnostic,
    ExtendedInputOutcome, ExtendedInputState,
};
use ratcore::subwayrat_web_renderer::{
    RatzillaKeyInput, RatzillaMouseInput, adapt_ratzilla_key_input, adapt_ratzilla_mouse_input,
};
use ratzilla::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use ratzilla::ratatui::backend::{Backend, ClearType, WindowSize};
use ratzilla::ratatui::buffer::Cell as RatatuiCell;
use ratzilla::ratatui::layout::{Position, Rect, Size};
use ratzilla::ratatui::{Terminal, TerminalOptions, Viewport};
use ratzilla::{CellSized, DomBackend, WebEventHandler, WebRenderer};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Event, EventTarget};

const PRIMARY_BUTTON: i32 = 0;
const SECONDARY_BUTTON: i32 = 1;
const MIDDLE_BUTTON: i32 = 2;
const UNKNOWN_BUTTON: i32 = 7;
const NO_BUTTON: i32 = -1;
const DIRECT_LISTENER_COUNT: u16 = 17;
const PIXELS_PER_WHEEL_ROW: f64 = 16.0;
const PAGE_WHEEL_ROWS: f64 = 24.0;
const MAX_DISPATCH_MAILBOX: usize = 256;

thread_local! {
    static ACTIVE_MOUNT: RefCell<Option<Rc<WasmMount>>> = const { RefCell::new(None) };
    static EMBEDDED_MOUNTS: RefCell<BTreeMap<String, Weak<WasmMount>>> = const { RefCell::new(BTreeMap::new()) };
    static RETIRED_MOUNTS: RefCell<Vec<Rc<WasmMount>>> = const { RefCell::new(Vec::new()) };
}

type WebTerminal = Terminal<MountedBackend>;

pub fn run_standalone() -> std::io::Result<()> {
    let backend = DomBackend::new().map_err(std::io::Error::other)?;
    let mount = WasmMount::create(backend, None, "grid".to_string(), None)?;
    let splat_requested = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|search| crate::splat::requested_in_search(&search));
    if splat_requested {
        mount.state.borrow_mut().splat_visible = true;
    }
    ACTIVE_MOUNT.with(|active| {
        if let Some(previous) = active.borrow_mut().replace(mount.clone()) {
            previous.request_cleanup("replaced");
        }
    });
    mount.start_redraw();
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbeddedMountError {
    PreflightRejected,
    MissingHost,
    DetachedHost,
    ZeroSizedHost,
    DuplicateMount,
    UnsupportedBackend,
    UnsupportedFixture,
    BackendFailure,
}

pub struct EmbeddedMountHandle {
    mount: Rc<WasmMount>,
    mount_key: String,
    generation: u64,
    unmounted: Cell<bool>,
}

impl EmbeddedMountHandle {
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub fn select_fixture(&self, fixture_id: &str) -> Result<(), EmbeddedMountError> {
        let Some(index) = self
            .mount
            .model
            .widget_ids
            .iter()
            .position(|candidate| candidate == fixture_id)
        else {
            return Err(EmbeddedMountError::UnsupportedFixture);
        };
        let generation = self.mount.state.borrow().fixture_generation;
        let fixture_id: &'static str = match fixture_id {
            "chrome.shell" => "chrome.shell",
            "dialog.basic" => "dialog.basic",
            "knowledge.workflow" => "knowledge.workflow",
            "theme.tokens" => "theme.tokens",
            _ => return Err(EmbeddedMountError::UnsupportedFixture),
        };
        self.mount
            .dispatch(crate::Message::Fixture(crate::FixtureMessage::SelectById {
                fixture_id,
                generation,
            }));
        if self.mount.state.borrow().selected_widget != index {
            return Err(EmbeddedMountError::UnsupportedFixture);
        }
        Ok(())
    }

    pub fn unmount(&self) {
        if self.unmounted.replace(true) {
            return;
        }
        self.mount.request_cleanup("embedded-owner");
        if let Some(host_id) = &self.mount.host_id {
            if let Some(host) = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.get_element_by_id(host_id))
            {
                set_element_attribute(&host, "data-ratzilla-runtime", "unmounting");
            }
        }
        RETIRED_MOUNTS.with(|mounts| mounts.borrow_mut().push(self.mount.clone()));
        self.mount.cleanup_now();
        EMBEDDED_MOUNTS.with(|mounts| {
            mounts.borrow_mut().remove(&self.mount_key);
        });
    }
}

impl Drop for EmbeddedMountHandle {
    fn drop(&mut self) {
        self.unmount();
    }
}

pub fn mount_by_id(
    plan: &ratcore::subwayrat_web_renderer::EmbeddedRatzillaMountPlan,
    generation: u64,
) -> Result<EmbeddedMountHandle, EmbeddedMountError> {
    if !plan.is_accepted() {
        return Err(EmbeddedMountError::PreflightRejected);
    }
    if plan.backend != "dom" {
        return Err(EmbeddedMountError::UnsupportedBackend);
    }
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or(EmbeddedMountError::MissingHost)?;
    let host = document
        .get_element_by_id(&plan.host_id)
        .ok_or(EmbeddedMountError::MissingHost)?;
    if !host.is_connected() {
        return Err(EmbeddedMountError::DetachedHost);
    }
    let rect = host.get_bounding_client_rect();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return Err(EmbeddedMountError::ZeroSizedHost);
    }
    let mount_key = format!("{}::{}", plan.host_id, plan.backend);
    let duplicate = EMBEDDED_MOUNTS.with(|mounts| {
        mounts
            .borrow()
            .get(&mount_key)
            .and_then(Weak::upgrade)
            .is_some_and(|mount| mount.is_active())
    });
    if duplicate {
        return Err(EmbeddedMountError::DuplicateMount);
    }
    let model = crate::default_model();
    let Some(selected_widget) = model
        .widget_ids
        .iter()
        .position(|fixture_id| fixture_id == plan.fixture_id.as_str())
    else {
        return Err(EmbeddedMountError::UnsupportedFixture);
    };
    let backend =
        DomBackend::new_by_id(&plan.host_id).map_err(|_| EmbeddedMountError::BackendFailure)?;
    let grid_id = format!("{}_ratzilla_grid", plan.host_id);
    let mount = WasmMount::create(
        backend,
        Some(plan.host_id.clone()),
        grid_id,
        Some(selected_widget),
    )
    .map_err(|_| EmbeddedMountError::BackendFailure)?;
    EMBEDDED_MOUNTS.with(|mounts| {
        mounts
            .borrow_mut()
            .insert(mount_key.clone(), Rc::downgrade(&mount));
    });
    mount.start_redraw();
    set_element_attribute(&host, "data-ratzilla-runtime", "mounted");
    set_element_attribute(&host, "data-ratzilla-generation", &generation.to_string());
    Ok(EmbeddedMountHandle {
        mount,
        mount_key,
        generation,
        unmounted: Cell::new(false),
    })
}

struct WasmMount {
    model: Rc<crate::WebShowcaseModel>,
    host_id: Option<String>,
    grid_id: String,
    state: Rc<RefCell<crate::WebShowcaseState>>,
    runtime: RefCell<RuntimeState>,
    terminal: RefCell<Option<WebTerminal>>,
    listeners: RefCell<Vec<DomListener>>,
    redraw: RefCell<Option<Closure<dyn FnMut()>>>,
    scheduler: DirtyFrameScheduler,
    mailbox: BoundedDispatchQueue<crate::Message>,
    is_drawing: Cell<bool>,
}

struct DrawGuard<'a>(&'a Cell<bool>);

impl Drop for DrawGuard<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

struct RuntimeState {
    geometry: BrowserGeometryState,
    extended: ExtendedInputState,
    lifecycle: BrowserLifecycleState,
    next_event_id: u64,
    next_geometry_generation: u64,
    measurement_dirty: bool,
    cleanup_requested: Option<&'static str>,
    pointer_moved: bool,
    embedded_terminal_size: Option<(u16, u16)>,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            geometry: BrowserGeometryState::default(),
            extended: ExtendedInputState::default(),
            lifecycle: BrowserLifecycleState::default(),
            next_event_id: 1,
            next_geometry_generation: 1,
            measurement_dirty: true,
            cleanup_requested: None,
            pointer_moved: false,
            embedded_terminal_size: None,
        }
    }
}

// `DomBackend::size` reports the browser window even when the backend renders into a host
// element. Keep Ratatui's viewport and every backend operation inside that host's cell bounds.
struct MountedBackend {
    inner: DomBackend,
    embedded_size: Option<Size>,
    cursor_in_bounds: bool,
}

impl MountedBackend {
    fn new(inner: DomBackend, embedded_size: Option<Size>) -> Self {
        Self {
            inner,
            embedded_size,
            cursor_in_bounds: true,
        }
    }

    fn set_embedded_size(&mut self, size: Size) {
        self.embedded_size = Some(size);
    }
}

impl CellSized for MountedBackend {
    fn cell_size_px(&self) -> (f32, f32) {
        self.inner.cell_size_px()
    }

    fn cell_size_css_px(&self) -> (f32, f32) {
        self.inner.cell_size_css_px()
    }
}

impl WebEventHandler for MountedBackend {
    fn on_mouse_event<F>(&mut self, callback: F) -> Result<(), ratzilla::error::Error>
    where
        F: FnMut(MouseEvent) + 'static,
    {
        self.inner.on_mouse_event(callback)
    }

    fn clear_mouse_events(&mut self) {
        self.inner.clear_mouse_events();
    }

    fn on_key_event<F>(&mut self, callback: F) -> Result<(), ratzilla::error::Error>
    where
        F: FnMut(KeyEvent) + 'static,
    {
        self.inner.on_key_event(callback)
    }

    fn clear_key_events(&mut self) {
        self.inner.clear_key_events();
    }
}

impl Backend for MountedBackend {
    type Error = std::io::Error;

    fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
    where
        I: Iterator<Item = (u16, u16, &'a RatatuiCell)>,
    {
        let embedded_size = self.embedded_size;
        self.inner.draw(content.filter(move |(x, y, _)| {
            embedded_size
                .map(|size| *x < size.width && *y < size.height)
                .unwrap_or(true)
        }))
    }

    fn append_lines(&mut self, lines: u16) -> Result<(), Self::Error> {
        self.inner.append_lines(lines)
    }

    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.hide_cursor()
    }

    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        if self.cursor_in_bounds {
            self.inner.show_cursor()
        } else {
            self.inner.hide_cursor()
        }
    }

    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.inner.get_cursor_position()
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        let position = position.into();
        self.cursor_in_bounds = self
            .embedded_size
            .map(|size| position.x < size.width && position.y < size.height)
            .unwrap_or(true);
        if self.cursor_in_bounds {
            self.inner.set_cursor_position(position)
        } else {
            self.inner.hide_cursor()
        }
    }

    fn clear(&mut self) -> Result<(), Self::Error> {
        self.inner.clear()
    }

    fn clear_region(&mut self, _clear_type: ClearType) -> Result<(), Self::Error> {
        // DomBackend only implements ClearType::All. A full host clear preserves the
        // required semantics for Ratatui's fixed viewport during resize.
        self.inner.clear()
    }

    fn size(&self) -> Result<Size, Self::Error> {
        self.embedded_size
            .map(Ok)
            .unwrap_or_else(|| self.inner.size())
    }

    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        let mut window_size = self.inner.window_size()?;
        if let Some(size) = self.embedded_size {
            window_size.columns_rows = size;
        }
        Ok(window_size)
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        self.inner.flush()
    }
}

fn embedded_terminal_area(host_id: &str, backend: &impl CellSized) -> std::io::Result<Rect> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| std::io::Error::other("embedded terminal document unavailable"))?;
    let host = document
        .get_element_by_id(host_id)
        .ok_or_else(|| std::io::Error::other("embedded terminal host unavailable"))?;
    let rect = host.get_bounding_client_rect();
    let (cell_width, cell_height) = backend.cell_size_css_px();
    let columns = embedded_cell_count(rect.width(), f64::from(cell_width))?
        .saturating_sub(1)
        .max(1);
    let rows = embedded_cell_count(rect.height(), f64::from(cell_height))?
        .saturating_sub(1)
        .max(1);
    Ok(Rect::new(0, 0, columns, rows))
}

fn embedded_cell_count(pixels: f64, cell_size: f64) -> std::io::Result<u16> {
    let count = (pixels / cell_size).floor();
    if !pixels.is_finite()
        || !cell_size.is_finite()
        || cell_size <= 0.0
        || count < 1.0
        || count > f64::from(u16::MAX)
    {
        return Err(std::io::Error::other(
            "embedded terminal geometry is invalid",
        ));
    }
    Ok(count as u16)
}

impl WasmMount {
    fn create(
        backend: DomBackend,
        host_id: Option<String>,
        grid_id: String,
        selected_widget: Option<usize>,
    ) -> std::io::Result<Rc<Self>> {
        let model = Rc::new(crate::default_model());
        let state = Rc::new(RefCell::new(crate::WebShowcaseState {
            selected_widget: selected_widget.unwrap_or(0),
            ..crate::WebShowcaseState::default()
        }));
        let embedded_area = host_id
            .as_deref()
            .map(|id| embedded_terminal_area(id, &backend))
            .transpose()?;
        let backend = MountedBackend::new(backend, embedded_area.map(Rect::as_size));
        let terminal = if let Some(area) = embedded_area {
            Terminal::with_options(
                backend,
                TerminalOptions {
                    viewport: Viewport::Fixed(area),
                },
            )?
        } else {
            Terminal::new(backend)?
        };
        let mut runtime = RuntimeState::default();
        runtime.embedded_terminal_size = embedded_area.map(|area| (area.width, area.height));
        let mount = Rc::new(Self {
            model,
            host_id,
            grid_id,
            state,
            runtime: RefCell::new(runtime),
            terminal: RefCell::new(Some(terminal)),
            listeners: RefCell::new(Vec::new()),
            redraw: RefCell::new(None),
            scheduler: DirtyFrameScheduler::new(),
            mailbox: BoundedDispatchQueue::new(MAX_DISPATCH_MAILBOX),
            is_drawing: Cell::new(false),
        });
        mount.install_ratzilla_handlers()?;
        mount.install_dom_handlers()?;
        mount
            .runtime
            .borrow_mut()
            .lifecycle
            .mount(true, DIRECT_LISTENER_COUNT, true, true)
            .map_err(|diagnostic| {
                std::io::Error::other(format!("lifecycle mount failed: {diagnostic:?}"))
            })?;
        set_body_attribute("data-ratzilla-lifecycle", "mounted");
        Ok(mount)
    }

    fn install_ratzilla_handlers(self: &Rc<Self>) -> std::io::Result<()> {
        let mut terminal_ref = self.terminal.borrow_mut();
        let Some(terminal) = terminal_ref.as_mut() else {
            return Err(std::io::Error::other(
                "terminal missing during handler setup",
            ));
        };
        let weak = Rc::downgrade(self);
        terminal
            .on_key_event(move |event| {
                if let Some(mount) = weak.upgrade() {
                    mount.handle_ratzilla_key(event);
                }
            })
            .map_err(std::io::Error::other)?;
        let weak = Rc::downgrade(self);
        terminal
            .on_mouse_event(move |event| {
                if let Some(mount) = weak.upgrade() {
                    mount.handle_ratzilla_mouse(event);
                }
            })
            .map_err(std::io::Error::other)
    }

    fn install_dom_handlers(self: &Rc<Self>) -> std::io::Result<()> {
        let window =
            web_sys::window().ok_or_else(|| std::io::Error::other("window unavailable"))?;
        let target: EventTarget = window.into();
        let mut listeners = self.listeners.borrow_mut();
        listeners.push(DomListener::new(
            &target,
            "resize",
            false,
            self,
            |mount, _| {
                mount.runtime.borrow_mut().measurement_dirty = true;
                set_body_attribute("data-ratzilla-resize", "pending");
                mount.draw_frame();
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "wheel",
            true,
            self,
            |mount, event| {
                if !mount.event_targets_grid(&event) {
                    return;
                }
                let Ok(wheel) = event.dyn_into::<web_sys::WheelEvent>() else {
                    mount.record_diagnostic(ExtendedInputDiagnostic::UnknownSource);
                    return;
                };
                wheel.prevent_default();
                wheel.stop_immediate_propagation();
                let rows = normalize_wheel_rows(&wheel);
                mount.apply_extended(
                    BrowserInputSource::DomWheel,
                    ExtendedBrowserInput::Wheel { delta_rows: rows },
                );
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "keydown",
            true,
            self,
            |mount, event| {
                if !mount.event_targets_grid(&event) {
                    return;
                }
                let Ok(key) = event.dyn_into::<web_sys::KeyboardEvent>() else {
                    mount.record_diagnostic(ExtendedInputDiagnostic::UnknownSource);
                    return;
                };
                if key.repeat() {
                    key.prevent_default();
                    key.stop_immediate_propagation();
                    mount.apply_extended(
                        BrowserInputSource::DomKeyCapture,
                        ExtendedBrowserInput::RepeatKey,
                    );
                } else if key.meta_key() {
                    key.prevent_default();
                    key.stop_immediate_propagation();
                    mount.apply_extended(
                        BrowserInputSource::DomKeyCapture,
                        ExtendedBrowserInput::MetaKey,
                    );
                }
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "mousedown",
            true,
            self,
            |mount, event| {
                if !mount.event_targets_grid(&event) {
                    return;
                }
                let Ok(mouse) = event.dyn_into::<web_sys::MouseEvent>() else {
                    mount.record_diagnostic(ExtendedInputDiagnostic::UnknownSource);
                    return;
                };
                if mouse.meta_key() {
                    mouse.prevent_default();
                    mouse.stop_immediate_propagation();
                    mount.apply_extended(
                        BrowserInputSource::DomKeyCapture,
                        ExtendedBrowserInput::MetaPointer,
                    );
                }
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "touchstart",
            true,
            self,
            |mount, event| {
                if !mount.event_targets_grid(&event) {
                    return;
                }
                let Ok(touch) = event.dyn_into::<web_sys::TouchEvent>() else {
                    mount.record_diagnostic(ExtendedInputDiagnostic::UnknownSource);
                    return;
                };
                touch.prevent_default();
                touch.stop_immediate_propagation();
                mount.apply_extended(
                    BrowserInputSource::DomTouch,
                    ExtendedBrowserInput::TouchStart {
                        touches: touch.touches().length(),
                    },
                );
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "focusin",
            true,
            self,
            |mount, event| {
                if mount.event_targets_grid(&event) {
                    mount.apply_extended(
                        BrowserInputSource::DomFocus,
                        ExtendedBrowserInput::Focus { focused: true },
                    );
                }
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "focusout",
            true,
            self,
            |mount, event| {
                if mount.event_targets_grid(&event) {
                    mount.apply_extended(
                        BrowserInputSource::DomFocus,
                        ExtendedBrowserInput::Focus { focused: false },
                    );
                }
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "compositionend",
            true,
            self,
            |mount, event| {
                if !mount.event_targets_grid(&event) {
                    return;
                }
                let Ok(composition) = event.dyn_into::<web_sys::CompositionEvent>() else {
                    mount.record_diagnostic(ExtendedInputDiagnostic::UnknownSource);
                    return;
                };
                composition.stop_immediate_propagation();
                mount.apply_extended(
                    BrowserInputSource::DomComposition,
                    ExtendedBrowserInput::CompositionCommit {
                        text: composition.data().unwrap_or_default(),
                    },
                );
            },
        )?);
        for event_type in [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "lostpointercapture",
        ] {
            listeners.push(DomListener::new(
                &target,
                event_type,
                true,
                self,
                move |mount, event| {
                    if !mount.event_targets_grid(&event) {
                        return;
                    }
                    let Ok(pointer) = event.dyn_into::<web_sys::PointerEvent>() else {
                        mount.record_diagnostic(ExtendedInputDiagnostic::UnknownSource);
                        return;
                    };
                    mount.handle_pointer_lifecycle(event_type, &pointer);
                },
            )?);
        }
        listeners.push(DomListener::new(
            &target,
            "rats-ratzilla-unmount",
            false,
            self,
            |mount, _| {
                mount.request_cleanup("requested");
                schedule_cleanup_later(mount);
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "rats-ratzilla-remount",
            false,
            self,
            |mount, _| {
                mount.request_cleanup("remount");
                mount.cleanup_now();
                RETIRED_MOUNTS.with(|mounts| mounts.borrow_mut().push(mount.clone()));
                let marker = if run_standalone().is_ok() {
                    "accepted:old-cleanup=1:new-mounted=1"
                } else {
                    "rejected"
                };
                set_body_attribute("data-ratzilla-remount", marker);
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "rats-ratzilla-detach",
            false,
            self,
            |mount, _| {
                mount.runtime.borrow_mut().lifecycle.detach_host();
                mount.request_cleanup("detached");
                schedule_cleanup_later(mount);
            },
        )?);
        listeners.push(DomListener::new(
            &target,
            "rats-ratzilla-observer-failure",
            false,
            self,
            |mount, _| {
                mount.record_runtime_diagnostic("observer-registration-failed");
            },
        )?);
        Ok(())
    }

    fn start_redraw(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let callback = Closure::wrap(Box::new(move || {
            let Some(mount) = weak.upgrade() else {
                return;
            };
            if mount.runtime.borrow().cleanup_requested.is_some() {
                mount.scheduler.set_frame_scheduled(false);
                mount.cleanup_now();
                release_retired_later(&mount);
                return;
            }
            if mount.scheduler.begin_scheduled_frame() {
                mount.draw_frame();
            }
            if (mount.scheduler.is_dirty() || mount.runtime.borrow().cleanup_requested.is_some())
                && mount.runtime.borrow().lifecycle.is_redraw_registered()
            {
                mount.schedule_redraw();
            }
        }) as Box<dyn FnMut()>);
        self.redraw.replace(Some(callback));
        // Paint frame 0 synchronously so initial mount does not stall for a VSync miss.
        self.scheduler.clear_dirty();
        self.draw_frame();
        if (self.scheduler.is_dirty() || self.runtime.borrow().cleanup_requested.is_some())
            && self.runtime.borrow().lifecycle.is_redraw_registered()
        {
            self.schedule_redraw();
        }
    }

    fn mark_dirty_and_schedule(&self) {
        let should_request = self.scheduler.mark_dirty();
        if should_request && !self.is_drawing.get() {
            self.schedule_redraw();
        }
    }

    fn schedule_redraw(&self) {
        if self.scheduler.is_frame_scheduled() {
            return;
        }
        if !self.runtime.borrow().lifecycle.is_redraw_registered() {
            return;
        }
        if self.request_next_frame() {
            self.scheduler.set_frame_scheduled(true);
        }
    }

    fn request_next_frame(&self) -> bool {
        let Some(window) = web_sys::window() else {
            self.record_runtime_diagnostic("window-unavailable");
            return false;
        };
        let redraw = self.redraw.borrow();
        let Some(callback) = redraw.as_ref() else {
            self.record_runtime_diagnostic("redraw-registration-missing");
            return false;
        };
        if window
            .request_animation_frame(callback.as_ref().unchecked_ref())
            .is_err()
        {
            self.record_runtime_diagnostic("redraw-request-failed");
            return false;
        }
        true
    }

    fn draw_frame(&self) {
        if self.is_drawing.replace(true) {
            self.scheduler.mark_dirty();
            return;
        }
        let _draw_guard = DrawGuard(&self.is_drawing);
        #[cfg(feature = "tracing")]
        let _frame_span = tracing::info_span!(
            "web.frame",
            component = "rat-ratzilla",
            embedded = self.host_id.is_some()
        )
        .entered();
        let mut terminal_ref = self.terminal.borrow_mut();
        let Some(terminal) = terminal_ref.as_mut() else {
            drop(terminal_ref);
            self.record_runtime_diagnostic("backend-unavailable");
            return;
        };
        let embedded_size = if let Some(host_id) = self.host_id.as_deref() {
            let Ok(area) = embedded_terminal_area(host_id, terminal.backend()) else {
                drop(terminal_ref);
                self.record_runtime_diagnostic("backend-size-failed");
                return;
            };
            let next_size = (area.width, area.height);
            let needs_resize = self.runtime.borrow().embedded_terminal_size != Some(next_size);
            if needs_resize {
                terminal.backend_mut().set_embedded_size(area.as_size());
                if terminal.resize(area).is_err() {
                    drop(terminal_ref);
                    self.record_runtime_diagnostic("backend-resize-failed");
                    return;
                }
                self.runtime.borrow_mut().embedded_terminal_size = Some(next_size);
            }
            Some(next_size)
        } else {
            if terminal.autoresize().is_err() {
                drop(terminal_ref);
                self.record_runtime_diagnostic("backend-resize-failed");
                return;
            }
            None
        };
        let size = if let Some((columns, rows)) = embedded_size {
            Size::new(columns, rows)
        } else {
            let Ok(size) = terminal.size() else {
                drop(terminal_ref);
                self.record_runtime_diagnostic("backend-size-failed");
                return;
            };
            size
        };
        self.refresh_geometry(size.width, size.height);
        // Clear dirty right before painting so geometry updates applied during
        // refresh_geometry are captured in this frame without scheduling a spare rAF.
        self.scheduler.clear_dirty();
        let model = self.model.clone();
        let state = self.state.clone();
        let draw_result = {
            #[cfg(feature = "tracing")]
            let _draw_span = tracing::info_span!(
                "web.ratatui_draw",
                component = "rat-ratzilla",
                width = size.width,
                height = size.height
            )
            .entered();
            terminal.draw(|frame| crate::render(frame, &model, &state.borrow()))
        };
        if draw_result.is_err() {
            drop(terminal_ref);
            self.record_runtime_diagnostic("backend-draw-failed");
        }
    }

    fn refresh_geometry(&self, columns: u16, rows: u16) {
        {
            let runtime = self.runtime.borrow();
            if !runtime.measurement_dirty && runtime.geometry.accepted().is_some() {
                return;
            }
        }
        #[cfg(feature = "tracing")]
        let _measure_span = tracing::info_span!(
            "web.dom_measure",
            component = "rat-ratzilla",
            columns,
            rows
        )
        .entered();
        let Some((width, height, attached)) = self.host_measurement() else {
            self.record_runtime_diagnostic("host-measurement-unavailable");
            return;
        };
        let cell_width = width / f64::from(columns.max(1));
        let cell_height = height / f64::from(rows.max(1));
        let device_scale = web_sys::window().map_or(1.0, |window| window.device_pixel_ratio());
        let outcome = {
            let mut runtime = self.runtime.borrow_mut();
            let is_resize = runtime.geometry.accepted().is_some();
            let generation = runtime.next_geometry_generation;
            let facts = BrowserGeometryFacts {
                generation,
                host_width_pixels: width,
                host_height_pixels: height,
                cell_width_pixels: cell_width,
                cell_height_pixels: cell_height,
                grid_columns: columns,
                grid_rows: rows,
                device_scale,
                attached,
            };
            match runtime.geometry.accept(facts) {
                Ok(()) => {
                    let _ = runtime.geometry.mark_visible_frame(generation);
                    runtime.next_geometry_generation = generation.saturating_add(1);
                    runtime.measurement_dirty = false;
                    Ok((generation, is_resize))
                }
                Err(diagnostic) => Err(diagnostic),
            }
        };
        match outcome {
            Ok((generation, is_resize)) => {
                let status = format!(
                    "measurement={}x{} gen={} frame={}",
                    columns, rows, generation, generation
                );
                self.dispatch(crate::Message::GeometryStatus {
                    status: status.clone(),
                    next_generation: is_resize.then_some(generation),
                });
                set_body_attribute("data-ratzilla-measurement", &status);
                set_body_attribute(
                    "data-ratzilla-resize",
                    if is_resize { "accepted" } else { "initial" },
                );
            }
            Err(diagnostic) => self.record_runtime_diagnostic(&format!("geometry-{diagnostic:?}")),
        }
    }

    fn handle_ratzilla_key(&self, event: KeyEvent) {
        if !self.is_active() {
            return;
        }
        if self.state.borrow().splat_visible {
            if let Some(input) = crate::splat::map_key_label(&key_label(&event.code)) {
                let changed = self.state.borrow_mut().splat.apply(input).unwrap_or(false);
                if changed {
                    self.mark_dirty_and_schedule();
                }
                return;
            }
        }
        let outcome = adapt_ratzilla_key_input(&RatzillaKeyInput::new(
            key_label(&event.code),
            modifiers(&event),
        ));
        record_core_input(&outcome);
        self.dispatch(crate::Message::Input(outcome));
    }

    fn handle_ratzilla_mouse(&self, event: MouseEvent) {
        if !self.is_active() {
            return;
        }
        let generation = self.runtime.borrow().geometry.visible_frame_generation();
        let bounds = self.runtime.borrow().geometry.route_bounds(
            generation,
            i32::from(event.col),
            i32::from(event.row),
        );
        let Ok(bounds) = bounds else {
            self.record_runtime_diagnostic("pointer-geometry-rejected");
            return;
        };
        let pointer_selection =
            matches!(&event.kind, MouseEventKind::SingleClick(MouseButton::Left))
                .then_some((event.col, event.row));
        let input = RatzillaMouseInput::new(
            i32::from(event.col),
            i32::from(event.row),
            mouse_button_number(&event.kind),
        )
        .with_kind(mouse_kind(&event.kind))
        .with_modifiers(crate::ratzilla_mouse_modifiers(
            event.ctrl,
            event.alt,
            event.shift,
        ));
        let outcome = adapt_ratzilla_mouse_input(input, bounds);
        record_core_input(&outcome);
        self.dispatch(crate::Message::Input(outcome));
        if let Some((column, row)) = pointer_selection {
            self.dispatch(crate::Message::PointerSelect { column, row });
        }
    }

    fn handle_pointer_lifecycle(&self, event_type: &'static str, event: &web_sys::PointerEvent) {
        event.prevent_default();
        event.stop_immediate_propagation();
        let pointer_id = event.pointer_id();
        if event_type == "lostpointercapture"
            && self.runtime.borrow().extended.active_capture.is_none()
        {
            return;
        }
        let should_select = event_type == "pointerup" && !self.runtime.borrow().pointer_moved;
        let input = match event_type {
            "pointerdown" => {
                self.runtime.borrow_mut().pointer_moved = false;
                ExtendedBrowserInput::DragStart { pointer_id }
            }
            "pointermove" => {
                self.runtime.borrow_mut().pointer_moved = true;
                ExtendedBrowserInput::DragUpdate { pointer_id }
            }
            "pointerup" => ExtendedBrowserInput::DragCommit { pointer_id },
            "pointercancel" => ExtendedBrowserInput::DragCancel { pointer_id },
            "lostpointercapture" => ExtendedBrowserInput::CaptureLost { pointer_id },
            _ => return,
        };
        let outcome = self.apply_extended(BrowserInputSource::DomPointer, input);
        if event_type == "pointerdown" && matches!(outcome, ExtendedInputOutcome::Accepted { .. }) {
            let _ = self.runtime.borrow_mut().lifecycle.set_capture(pointer_id);
            if self.set_grid_pointer_capture(pointer_id).is_err() {
                set_body_attribute("data-ratzilla-capture", "unavailable");
            } else {
                set_body_attribute("data-ratzilla-capture", "active");
            }
        }
        if should_select && matches!(outcome, ExtendedInputOutcome::Accepted { .. }) {
            if let Some((column, row)) = pointer_cell(self, event) {
                self.dispatch(crate::Message::PointerSelect { column, row });
            }
        }
        if matches!(
            event_type,
            "pointerup" | "pointercancel" | "lostpointercapture"
        ) {
            self.runtime.borrow_mut().lifecycle.clear_capture();
            let _ = self.release_grid_pointer_capture(pointer_id);
            set_body_attribute("data-ratzilla-capture", "none");
        }
    }

    fn apply_extended(
        &self,
        source: BrowserInputSource,
        input: ExtendedBrowserInput,
    ) -> ExtendedInputOutcome {
        let mut runtime = self.runtime.borrow_mut();
        let event_id = runtime.next_event_id;
        runtime.next_event_id = event_id.saturating_add(1);
        let outcome = runtime.extended.apply(event_id, source, input);
        drop(runtime);
        match outcome {
            ExtendedInputOutcome::Accepted { route_count } => {
                let route = self
                    .runtime
                    .borrow()
                    .extended
                    .last_route
                    .unwrap_or("unknown");
                self.dispatch(crate::Message::RouteAccepted {
                    route: route.to_string(),
                    route_count,
                });
                set_body_attribute("data-ratzilla-input", &format!("{route}:{route_count}"));
            }
            ExtendedInputOutcome::Rejected(diagnostic) => self.record_diagnostic(diagnostic),
        }
        outcome
    }

    fn record_diagnostic(&self, diagnostic: ExtendedInputDiagnostic) {
        let text = format!("extended-{diagnostic:?}");
        self.dispatch(crate::Message::Diagnostic(text.clone()));
        set_body_attribute("data-ratzilla-input-diagnostic", &text);
    }

    fn record_runtime_diagnostic(&self, text: &str) {
        self.dispatch(crate::Message::Diagnostic(text.to_string()));
        set_body_attribute("data-ratzilla-runtime-diagnostic", text);
    }

    /// Applies one message through the pure update and commits the returned
    /// state through a bounded non-re-entrant mailbox pump. Handlers never
    /// mutate the shared state directly and re-entrant DOM callbacks enqueue
    /// instead of panicking on `RefCell::borrow_mut()`.
    fn dispatch(&self, message: crate::Message) {
        let drained = self.mailbox.dispatch(message, |queued| {
            let transition = {
                let current = self.state.borrow();
                crate::update(&self.model, &current, queued)
            };
            let snapshot = transition.state.clone();
            *self.state.borrow_mut() = transition.state;
            record_fixture_state(&snapshot);
        });
        if drained > 0 {
            self.mark_dirty_and_schedule();
        }
    }

    fn is_active(&self) -> bool {
        self.runtime.borrow().lifecycle.is_mounted()
    }

    fn event_targets_grid(&self, event: &Event) -> bool {
        let Some(target) = event.target() else {
            return false;
        };
        let Ok(element) = target.dyn_into::<web_sys::Element>() else {
            return false;
        };
        if element.id() == self.grid_id {
            return true;
        }
        element
            .closest(&format!("#{}", self.grid_id))
            .ok()
            .flatten()
            .is_some()
    }

    fn grid_element(&self) -> Option<web_sys::Element> {
        web_sys::window()?
            .document()?
            .get_element_by_id(&self.grid_id)
    }

    fn host_measurement(&self) -> Option<(f64, f64, bool)> {
        let document = web_sys::window()?.document()?;
        let element = match &self.host_id {
            Some(host_id) => document.get_element_by_id(host_id)?,
            None => document.body()?.into(),
        };
        let rect = element.get_bounding_client_rect();
        Some((rect.width(), rect.height(), element.is_connected()))
    }

    fn set_grid_pointer_capture(&self, pointer_id: i32) -> Result<(), wasm_bindgen::JsValue> {
        self.grid_element()
            .ok_or_else(|| wasm_bindgen::JsValue::from_str("grid unavailable"))?
            .set_pointer_capture(pointer_id)
    }

    fn release_grid_pointer_capture(&self, pointer_id: i32) -> Result<(), wasm_bindgen::JsValue> {
        self.grid_element()
            .ok_or_else(|| wasm_bindgen::JsValue::from_str("grid unavailable"))?
            .release_pointer_capture(pointer_id)
    }

    fn request_cleanup(&self, reason: &'static str) {
        let requested = {
            let mut runtime = self.runtime.borrow_mut();
            if runtime.cleanup_requested.is_none() {
                runtime.cleanup_requested = Some(reason);
                true
            } else {
                false
            }
        };
        if requested {
            self.schedule_redraw();
        }
    }

    fn cleanup_now(&self) {
        if !self.runtime.borrow().lifecycle.is_mounted() {
            return;
        }
        self.scheduler.clear_dirty();
        self.scheduler.set_frame_scheduled(false);
        let reason = self.runtime.borrow().cleanup_requested.unwrap_or("cleanup");
        {
            let mut runtime = self.runtime.borrow_mut();
            runtime.lifecycle.unmount();
            runtime.extended.mounted = false;
        }
        self.terminal.borrow_mut().take();
        self.listeners.borrow_mut().clear();
        if let Some(host_id) = &self.host_id {
            if let Some(host) = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.get_element_by_id(host_id))
            {
                host.set_inner_html("");
                set_element_attribute(&host, "data-ratzilla-runtime", "unmounted");
                set_element_attribute(&host, "data-ratzilla-cleanup", "complete");
            }
        }
        let cleanup_count = self.runtime.borrow().lifecycle.cleanup_count;
        set_body_attribute("data-ratzilla-capture", "none");
        set_body_attribute(
            "data-ratzilla-lifecycle",
            &format!(
                "unmounted:{reason}:cleanup={cleanup_count}:listeners=0:redraw=0:capture=none"
            ),
        );
    }
}

struct DomListener {
    target: EventTarget,
    event_type: &'static str,
    capture: bool,
    callback: Closure<dyn FnMut(Event)>,
}

impl DomListener {
    fn new<F>(
        target: &EventTarget,
        event_type: &'static str,
        capture: bool,
        mount: &Rc<WasmMount>,
        mut handler: F,
    ) -> std::io::Result<Self>
    where
        F: FnMut(Rc<WasmMount>, Event) + 'static,
    {
        let weak: Weak<WasmMount> = Rc::downgrade(mount);
        let callback = Closure::wrap(Box::new(move |event: Event| {
            if let Some(mount) = weak.upgrade() {
                if mount.is_active() {
                    handler(mount, event);
                }
            }
        }) as Box<dyn FnMut(Event)>);
        target
            .add_event_listener_with_callback_and_bool(
                event_type,
                callback.as_ref().unchecked_ref(),
                capture,
            )
            .map_err(|error| {
                std::io::Error::other(format!("listener `{event_type}` failed: {error:?}"))
            })?;
        Ok(Self {
            target: target.clone(),
            event_type,
            capture,
            callback,
        })
    }
}

impl Drop for DomListener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.event_type,
            self.callback.as_ref().unchecked_ref(),
            self.capture,
        );
    }
}

fn schedule_cleanup_later(mount: Rc<WasmMount>) {
    let callback = Closure::once_into_js(move || {
        mount.cleanup_now();
        release_retired_later(&mount);
    });
    let Some(window) = web_sys::window() else {
        return;
    };
    let _ =
        window.set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), 0);
}

fn release_retired_later(mount: &Rc<WasmMount>) {
    let weak = Rc::downgrade(mount);
    let callback = Closure::once_into_js(move || {
        if let Some(target) = weak.upgrade() {
            RETIRED_MOUNTS.with(|mounts| {
                mounts
                    .borrow_mut()
                    .retain(|candidate| !Rc::ptr_eq(candidate, &target));
            });
        }
    });
    let Some(window) = web_sys::window() else {
        return;
    };
    let _ =
        window.set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), 0);
}

fn pointer_cell(mount: &WasmMount, event: &web_sys::PointerEvent) -> Option<(u16, u16)> {
    let runtime = mount.runtime.borrow();
    let facts = runtime.geometry.accepted()?;
    let grid = mount.grid_element()?;
    let rect = grid.get_bounding_client_rect();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return None;
    }
    let column = ((f64::from(event.client_x()) - rect.left())
        / (rect.width() / f64::from(facts.grid_columns)))
    .floor();
    let row = ((f64::from(event.client_y()) - rect.top())
        / (rect.height() / f64::from(facts.grid_rows)))
    .floor();
    if !column.is_finite()
        || !row.is_finite()
        || column < 0.0
        || row < 0.0
        || column >= f64::from(facts.grid_columns)
        || row >= f64::from(facts.grid_rows)
    {
        return None;
    }
    let column = column as u16;
    let row = row as u16;
    runtime
        .geometry
        .route_bounds(
            runtime.geometry.visible_frame_generation(),
            i32::from(column),
            i32::from(row),
        )
        .ok()?;
    Some((column, row))
}

fn record_fixture_state(state: &crate::WebShowcaseState) {
    set_body_attribute(
        "data-ratzilla-fixture-state",
        &format!(
            "selected-index={}:generation={}:accepted={}",
            state.selected_widget, state.fixture_generation, state.accepted_transitions
        ),
    );
    set_body_attribute(
        "data-ratzilla-knowledge",
        &format!(
            "selected={}:intent={}:generation={}:effects={}",
            state
                .knowledge
                .selected_document
                .as_ref()
                .map_or_else(|| "none".to_string(), ToString::to_string),
            state.knowledge.intent_marker(),
            state.knowledge.measurement_generation,
            state.knowledge.authorized_effects
        ),
    );
}

fn record_core_input(outcome: &ratcore::subwayrat_web_renderer::WebInputOutcome) {
    let Some(action_id) = outcome.action_id.as_deref() else {
        return;
    };
    let modifiers = outcome.pointer_modifiers.map_or_else(
        || "none".to_string(),
        |modifiers| {
            let mut labels = Vec::new();
            if modifiers.ctrl {
                labels.push("Ctrl");
            }
            if modifiers.alt {
                labels.push("Alt");
            }
            if modifiers.shift {
                labels.push("Shift");
            }
            if modifiers.meta {
                labels.push("Meta");
            }
            if labels.is_empty() {
                "none".to_string()
            } else {
                labels.join("+")
            }
        },
    );
    set_body_attribute(
        "data-ratzilla-core-input",
        &format!("{action_id}:{modifiers}"),
    );
}

fn set_element_attribute(element: &web_sys::Element, name: &str, value: &str) {
    let _ = element.set_attribute(name, value);
}

fn set_body_attribute(name: &str, value: &str) {
    let Some(body) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
    else {
        return;
    };
    let _ = body.set_attribute(name, value);
}

fn normalize_wheel_rows(event: &web_sys::WheelEvent) -> f64 {
    match event.delta_mode() {
        web_sys::WheelEvent::DOM_DELTA_PIXEL => event.delta_y() / PIXELS_PER_WHEEL_ROW,
        web_sys::WheelEvent::DOM_DELTA_LINE => event.delta_y(),
        web_sys::WheelEvent::DOM_DELTA_PAGE => event.delta_y() * PAGE_WHEEL_ROWS,
        _ => event.delta_y(),
    }
}

fn mouse_kind(kind: &MouseEventKind) -> ratcore::pointer_input_routing::RatzillaMouseKind {
    match kind {
        MouseEventKind::ButtonDown(_) => {
            ratcore::pointer_input_routing::RatzillaMouseKind::ButtonDown
        }
        MouseEventKind::ButtonUp(_) => ratcore::pointer_input_routing::RatzillaMouseKind::ButtonUp,
        MouseEventKind::SingleClick(_) => {
            ratcore::pointer_input_routing::RatzillaMouseKind::SingleClick
        }
        MouseEventKind::DoubleClick(_) => {
            ratcore::pointer_input_routing::RatzillaMouseKind::DoubleClick
        }
        MouseEventKind::Moved => ratcore::pointer_input_routing::RatzillaMouseKind::Moved,
        MouseEventKind::Entered => ratcore::pointer_input_routing::RatzillaMouseKind::Entered,
        MouseEventKind::Exited => ratcore::pointer_input_routing::RatzillaMouseKind::Exited,
        MouseEventKind::Unidentified => {
            ratcore::pointer_input_routing::RatzillaMouseKind::Unidentified(
                "ratzilla-unidentified".to_string(),
            )
        }
    }
}

fn mouse_button_number(kind: &MouseEventKind) -> i32 {
    match kind {
        MouseEventKind::ButtonDown(button)
        | MouseEventKind::ButtonUp(button)
        | MouseEventKind::SingleClick(button)
        | MouseEventKind::DoubleClick(button) => button_number(*button),
        MouseEventKind::Moved | MouseEventKind::Entered | MouseEventKind::Exited => NO_BUTTON,
        MouseEventKind::Unidentified => UNKNOWN_BUTTON,
    }
}

fn modifiers(event: &KeyEvent) -> Vec<String> {
    let mut modifiers = Vec::new();
    if event.ctrl {
        modifiers.push("Control".to_string());
    }
    if event.alt {
        modifiers.push("Alt".to_string());
    }
    if event.shift {
        modifiers.push("Shift".to_string());
    }
    modifiers
}

fn key_label(code: &KeyCode) -> String {
    match code {
        KeyCode::Enter => "Enter".to_string(),
        KeyCode::Esc => "Escape".to_string(),
        KeyCode::Char(value) => value.to_string(),
        KeyCode::F(value) => format!("F{value}"),
        other => format!("{other:?}"),
    }
}

const fn button_number(button: MouseButton) -> i32 {
    match button {
        MouseButton::Left => PRIMARY_BUTTON,
        MouseButton::Right => SECONDARY_BUTTON,
        MouseButton::Middle => MIDDLE_BUTTON,
        MouseButton::Back | MouseButton::Forward | MouseButton::Unidentified => UNKNOWN_BUTTON,
    }
}
