use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, VecDeque};

use ratcore::subwayrat_web_renderer::WebGridBounds;

const MAX_HOST_PIXELS: f64 = 32_768.0;
const MAX_GRID_AXIS: u16 = 512;
const MAX_CELL_PIXELS: f64 = 512.0;
const MAX_EVENT_IDS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrowserGeometryFacts {
    pub generation: u64,
    pub host_width_pixels: f64,
    pub host_height_pixels: f64,
    pub cell_width_pixels: f64,
    pub cell_height_pixels: f64,
    pub grid_columns: u16,
    pub grid_rows: u16,
    pub device_scale: f64,
    pub attached: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserGeometryDiagnostic {
    DetachedHost,
    ZeroSized,
    NonFinite,
    Overflowing,
    StaleGeneration,
    FrameGenerationMismatch,
    CoordinateOutOfBounds,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BrowserGeometryState {
    accepted: Option<BrowserGeometryFacts>,
    visible_frame_generation: u64,
}

impl BrowserGeometryState {
    pub fn accept(&mut self, facts: BrowserGeometryFacts) -> Result<(), BrowserGeometryDiagnostic> {
        validate_geometry(facts)?;
        if self
            .accepted
            .is_some_and(|accepted| facts.generation <= accepted.generation)
        {
            return Err(BrowserGeometryDiagnostic::StaleGeneration);
        }
        self.accepted = Some(facts);
        Ok(())
    }

    pub fn mark_visible_frame(&mut self, generation: u64) -> Result<(), BrowserGeometryDiagnostic> {
        let Some(accepted) = self.accepted else {
            return Err(BrowserGeometryDiagnostic::FrameGenerationMismatch);
        };
        if accepted.generation != generation {
            return Err(BrowserGeometryDiagnostic::FrameGenerationMismatch);
        }
        self.visible_frame_generation = generation;
        Ok(())
    }

    pub fn route_bounds(
        &self,
        generation: u64,
        column: i32,
        row: i32,
    ) -> Result<WebGridBounds, BrowserGeometryDiagnostic> {
        let Some(accepted) = self.accepted else {
            return Err(BrowserGeometryDiagnostic::FrameGenerationMismatch);
        };
        if accepted.generation != generation || self.visible_frame_generation != generation {
            return Err(BrowserGeometryDiagnostic::FrameGenerationMismatch);
        }
        if column < 0
            || row < 0
            || column >= i32::from(accepted.grid_columns)
            || row >= i32::from(accepted.grid_rows)
        {
            return Err(BrowserGeometryDiagnostic::CoordinateOutOfBounds);
        }
        Ok(WebGridBounds::new(
            i32::from(accepted.grid_columns),
            i32::from(accepted.grid_rows),
        ))
    }

    #[must_use]
    pub fn accepted(&self) -> Option<BrowserGeometryFacts> {
        self.accepted
    }

    #[must_use]
    pub const fn visible_frame_generation(&self) -> u64 {
        self.visible_frame_generation
    }
}

fn validate_geometry(facts: BrowserGeometryFacts) -> Result<(), BrowserGeometryDiagnostic> {
    if !facts.attached {
        return Err(BrowserGeometryDiagnostic::DetachedHost);
    }
    let finite = facts.host_width_pixels.is_finite()
        && facts.host_height_pixels.is_finite()
        && facts.cell_width_pixels.is_finite()
        && facts.cell_height_pixels.is_finite()
        && facts.device_scale.is_finite();
    if !finite {
        return Err(BrowserGeometryDiagnostic::NonFinite);
    }
    let positive = facts.host_width_pixels > 0.0
        && facts.host_height_pixels > 0.0
        && facts.cell_width_pixels > 0.0
        && facts.cell_height_pixels > 0.0
        && facts.grid_columns > 0
        && facts.grid_rows > 0
        && facts.device_scale > 0.0;
    if !positive {
        return Err(BrowserGeometryDiagnostic::ZeroSized);
    }
    let overflowing = facts.host_width_pixels > MAX_HOST_PIXELS
        || facts.host_height_pixels > MAX_HOST_PIXELS
        || facts.cell_width_pixels > MAX_CELL_PIXELS
        || facts.cell_height_pixels > MAX_CELL_PIXELS
        || facts.grid_columns > MAX_GRID_AXIS
        || facts.grid_rows > MAX_GRID_AXIS;
    if overflowing {
        return Err(BrowserGeometryDiagnostic::Overflowing);
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserCapabilityStatus {
    Complete,
    Partial,
    Unsupported,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserEvidenceGrade {
    MountedDirect,
    SimulatedFallback,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserInputCapability {
    pub capability_id: &'static str,
    pub owner: &'static str,
    pub status: BrowserCapabilityStatus,
    pub evidence: BrowserEvidenceGrade,
    pub reason: &'static str,
    pub next_action: &'static str,
}

#[must_use]
pub fn browser_input_capabilities() -> Vec<BrowserInputCapability> {
    vec![
        capability(
            "keyboard.basic",
            "ratzilla",
            BrowserCapabilityStatus::Complete,
            BrowserEvidenceGrade::MountedDirect,
            "Enter and Escape accepted state is mounted",
            "keep exact-browser regression",
        ),
        capability(
            "pointer.primary",
            "ratzilla",
            BrowserCapabilityStatus::Complete,
            BrowserEvidenceGrade::MountedDirect,
            "measured primary click route is mounted",
            "keep measured hit geometry current",
        ),
        capability(
            "resize.measured",
            "dom-resize",
            BrowserCapabilityStatus::Complete,
            BrowserEvidenceGrade::MountedDirect,
            "host and cell geometry redraw is mounted",
            "keep generation and cleanup negative",
        ),
        capability(
            "wheel.vertical",
            "dom-wheel",
            BrowserCapabilityStatus::Complete,
            BrowserEvidenceGrade::MountedDirect,
            "Ratzilla omits wheel and the bounded DOM owner is mounted",
            "add horizontal policy only with a consumer",
        ),
        capability(
            "drag.capture",
            "dom-pointer",
            BrowserCapabilityStatus::Partial,
            BrowserEvidenceGrade::SimulatedFallback,
            "capture transitions are modeled but trusted mounted capture is not proven",
            "add trusted pointer capture evidence",
        ),
        capability(
            "modifier.meta-key",
            "dom-key-capture",
            BrowserCapabilityStatus::Complete,
            BrowserEvidenceGrade::MountedDirect,
            "Ratzilla drops Meta and capture-phase key ownership is mounted",
            "keep duplicate route counter at one",
        ),
        capability(
            "modifier.meta-pointer",
            "dom-mouse-capture",
            BrowserCapabilityStatus::Partial,
            BrowserEvidenceGrade::SimulatedFallback,
            "synthetic Meta pointer evidence cannot prove compatibility mouse suppression",
            "add trusted Meta pointer evidence",
        ),
        capability(
            "touch.single",
            "dom-touch",
            BrowserCapabilityStatus::Partial,
            BrowserEvidenceGrade::SimulatedFallback,
            "single-touch normalization is pure and synthetic only",
            "add a stable trusted touch runner",
        ),
        capability(
            "focus.surface",
            "dom-focus",
            BrowserCapabilityStatus::Complete,
            BrowserEvidenceGrade::MountedDirect,
            "focus transfer and blur are mounted",
            "retain detached-host negative",
        ),
        capability(
            "composition.commit",
            "dom-composition",
            BrowserCapabilityStatus::Partial,
            BrowserEvidenceGrade::MountedDirect,
            "composition event commit is mounted but IME correctness is unclaimed",
            "add physical IME evidence before promotion",
        ),
        capability(
            "keyboard.repeat",
            "dom-key-capture",
            BrowserCapabilityStatus::Complete,
            BrowserEvidenceGrade::MountedDirect,
            "repeat is mounted and deterministically rejected",
            "keep repeat non-activation evidence",
        ),
        capability(
            "keyboard.location",
            "ratzilla",
            BrowserCapabilityStatus::Unsupported,
            BrowserEvidenceGrade::Missing,
            "Ratzilla 0.3.1 drops physical location",
            "adopt only when the backend exposes location",
        ),
    ]
}

const fn capability(
    capability_id: &'static str,
    owner: &'static str,
    status: BrowserCapabilityStatus,
    evidence: BrowserEvidenceGrade,
    reason: &'static str,
    next_action: &'static str,
) -> BrowserInputCapability {
    BrowserInputCapability {
        capability_id,
        owner,
        status,
        evidence,
        reason,
        next_action,
    }
}

#[must_use]
pub fn render_capability_tsv(rows: &[BrowserInputCapability]) -> String {
    let mut rows = rows.to_vec();
    rows.sort_by_key(|row| row.capability_id);
    let mut output =
        String::from("capability_id\towner\tstatus\tevidence_grade\treason\tnext_action\n");
    for row in rows {
        output.push_str(row.capability_id);
        output.push('\t');
        output.push_str(row.owner);
        output.push('\t');
        output.push_str(capability_status_label(row.status));
        output.push('\t');
        output.push_str(evidence_grade_label(row.evidence));
        output.push('\t');
        output.push_str(row.reason);
        output.push('\t');
        output.push_str(row.next_action);
        output.push('\n');
    }
    output
}

const fn capability_status_label(status: BrowserCapabilityStatus) -> &'static str {
    match status {
        BrowserCapabilityStatus::Complete => "complete",
        BrowserCapabilityStatus::Partial => "partial",
        BrowserCapabilityStatus::Unsupported => "unsupported",
        BrowserCapabilityStatus::Blocked => "blocked",
    }
}

const fn evidence_grade_label(grade: BrowserEvidenceGrade) -> &'static str {
    match grade {
        BrowserEvidenceGrade::MountedDirect => "mounted-direct",
        BrowserEvidenceGrade::SimulatedFallback => "simulated-fallback",
        BrowserEvidenceGrade::Missing => "missing",
    }
}

#[must_use]
pub fn capability_inventory_issues(rows: &[BrowserInputCapability]) -> Vec<String> {
    let mut issues = Vec::new();
    let mut ids = BTreeSet::new();
    let mut owners = BTreeSet::new();
    for row in rows {
        if !ids.insert(row.capability_id) {
            issues.push(format!(
                "duplicate browser capability: {}",
                row.capability_id
            ));
        }
        if row.owner.is_empty() || !owners.insert((row.capability_id, row.owner)) {
            issues.push(format!(
                "missing or duplicate capability owner: {}",
                row.capability_id
            ));
        }
        if row.reason.is_empty() || row.next_action.is_empty() {
            issues.push(format!(
                "capability lacks reason or next action: {}",
                row.capability_id
            ));
        }
        if row.status == BrowserCapabilityStatus::Complete
            && row.evidence != BrowserEvidenceGrade::MountedDirect
        {
            issues.push(format!(
                "complete capability lacks mounted evidence: {}",
                row.capability_id
            ));
        }
    }
    issues.sort();
    issues
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserInputSource {
    Ratzilla,
    DomWheel,
    DomPointer,
    DomKeyCapture,
    DomTouch,
    DomFocus,
    DomComposition,
    Unknown,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExtendedBrowserInput {
    Wheel { delta_rows: f64 },
    DragStart { pointer_id: i32 },
    DragUpdate { pointer_id: i32 },
    DragCommit { pointer_id: i32 },
    DragCancel { pointer_id: i32 },
    CaptureLost { pointer_id: i32 },
    MetaKey,
    MetaPointer,
    TouchStart { touches: u32 },
    Focus { focused: bool },
    CompositionCommit { text: String },
    RepeatKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedInputDiagnostic {
    DuplicateEvent,
    UnknownSource,
    NonFiniteWheel,
    WheelOutOfRange,
    StaleCapture,
    CaptureUnavailable,
    UnsupportedTouchCount,
    EmptyComposition,
    RepeatRejected,
    PostUnmount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedInputOutcome {
    Accepted { route_count: u64 },
    Rejected(ExtendedInputDiagnostic),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtendedInputState {
    pub mounted: bool,
    pub route_count: u64,
    pub active_capture: Option<i32>,
    pub focused: bool,
    pub committed_text: String,
    pub last_route: Option<&'static str>,
    seen_event_ids: BTreeSet<u64>,
}

impl Default for ExtendedInputState {
    fn default() -> Self {
        Self {
            mounted: true,
            route_count: 0,
            active_capture: None,
            focused: false,
            committed_text: String::new(),
            last_route: None,
            seen_event_ids: BTreeSet::new(),
        }
    }
}

impl ExtendedInputState {
    pub fn apply(
        &mut self,
        event_id: u64,
        source: BrowserInputSource,
        input: ExtendedBrowserInput,
    ) -> ExtendedInputOutcome {
        if !self.mounted {
            return ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::PostUnmount);
        }
        if source == BrowserInputSource::Unknown {
            return ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::UnknownSource);
        }
        if self.seen_event_ids.contains(&event_id) {
            return ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::DuplicateEvent);
        }
        let route = match input {
            ExtendedBrowserInput::Wheel { delta_rows } => {
                if !delta_rows.is_finite() {
                    return ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::NonFiniteWheel);
                }
                if delta_rows.abs() > 120.0 {
                    return ExtendedInputOutcome::Rejected(
                        ExtendedInputDiagnostic::WheelOutOfRange,
                    );
                }
                "wheel"
            }
            ExtendedBrowserInput::DragStart { pointer_id } => {
                if pointer_id < 0 || self.active_capture.is_some() {
                    return ExtendedInputOutcome::Rejected(
                        ExtendedInputDiagnostic::CaptureUnavailable,
                    );
                }
                self.active_capture = Some(pointer_id);
                "drag-start"
            }
            ExtendedBrowserInput::DragUpdate { pointer_id } => {
                if self.active_capture != Some(pointer_id) {
                    return ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::StaleCapture);
                }
                "drag-update"
            }
            ExtendedBrowserInput::DragCommit { pointer_id } => {
                if self.active_capture != Some(pointer_id) {
                    return ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::StaleCapture);
                }
                self.active_capture = None;
                "drag-commit"
            }
            ExtendedBrowserInput::DragCancel { pointer_id }
            | ExtendedBrowserInput::CaptureLost { pointer_id } => {
                if self.active_capture != Some(pointer_id) {
                    return ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::StaleCapture);
                }
                self.active_capture = None;
                "drag-cancel"
            }
            ExtendedBrowserInput::MetaKey => "meta-key",
            ExtendedBrowserInput::MetaPointer => "meta-pointer",
            ExtendedBrowserInput::TouchStart { touches: 1 } => "touch",
            ExtendedBrowserInput::TouchStart { .. } => {
                return ExtendedInputOutcome::Rejected(
                    ExtendedInputDiagnostic::UnsupportedTouchCount,
                );
            }
            ExtendedBrowserInput::Focus { focused } => {
                self.focused = focused;
                if focused { "focus" } else { "blur" }
            }
            ExtendedBrowserInput::CompositionCommit { text } => {
                if text.is_empty() {
                    return ExtendedInputOutcome::Rejected(
                        ExtendedInputDiagnostic::EmptyComposition,
                    );
                }
                self.committed_text = text;
                "composition"
            }
            ExtendedBrowserInput::RepeatKey => {
                return ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::RepeatRejected);
            }
        };
        // Only an accepted input may make room: a rejected one must leave the state
        // (including the deduplication set) exactly as it was.
        if self.seen_event_ids.len() >= MAX_EVENT_IDS
            && let Some(first) = self.seen_event_ids.first().copied()
        {
            self.seen_event_ids.remove(&first);
        }
        self.seen_event_ids.insert(event_id);
        self.route_count = self.route_count.saturating_add(1);
        self.last_route = Some(route);
        ExtendedInputOutcome::Accepted {
            route_count: self.route_count,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserLifecycleDiagnostic {
    AlreadyMounted,
    RegistrationFailed,
    BackendFailed,
    DetachedHost,
    PostUnmount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserHostAttachment {
    Attached,
    Detached,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserLifecyclePhase {
    Unmounted,
    Mounted {
        host: BrowserHostAttachment,
        listener_count: u16,
        capture: Option<i32>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserLifecycleState {
    pub phase: BrowserLifecyclePhase,
    pub cleanup_count: u64,
    pub mutation_count: u64,
}

impl Default for BrowserLifecycleState {
    fn default() -> Self {
        Self {
            phase: BrowserLifecyclePhase::Unmounted,
            cleanup_count: 0,
            mutation_count: 0,
        }
    }
}

impl BrowserLifecycleState {
    #[must_use]
    pub const fn is_mounted(&self) -> bool {
        matches!(self.phase, BrowserLifecyclePhase::Mounted { .. })
    }

    #[must_use]
    pub const fn is_host_attached(&self) -> bool {
        matches!(
            self.phase,
            BrowserLifecyclePhase::Mounted {
                host: BrowserHostAttachment::Attached,
                ..
            }
        )
    }

    #[must_use]
    pub const fn is_observer_registered(&self) -> bool {
        self.is_mounted()
    }

    #[must_use]
    pub const fn is_redraw_registered(&self) -> bool {
        self.is_mounted()
    }

    #[must_use]
    pub const fn listener_count(&self) -> u16 {
        match self.phase {
            BrowserLifecyclePhase::Mounted { listener_count, .. } => listener_count,
            BrowserLifecyclePhase::Unmounted => 0,
        }
    }

    #[must_use]
    pub const fn capture(&self) -> Option<i32> {
        match self.phase {
            BrowserLifecyclePhase::Mounted { capture, .. } => capture,
            BrowserLifecyclePhase::Unmounted => None,
        }
    }

    pub fn mount(
        &mut self,
        host_attached: bool,
        listener_count: u16,
        observer_registered: bool,
        backend_ready: bool,
    ) -> Result<(), BrowserLifecycleDiagnostic> {
        if self.is_mounted() {
            return Err(BrowserLifecycleDiagnostic::AlreadyMounted);
        }
        if !host_attached {
            return Err(BrowserLifecycleDiagnostic::DetachedHost);
        }
        if listener_count == 0 || !observer_registered {
            return Err(BrowserLifecycleDiagnostic::RegistrationFailed);
        }
        if !backend_ready {
            return Err(BrowserLifecycleDiagnostic::BackendFailed);
        }
        self.phase = BrowserLifecyclePhase::Mounted {
            host: BrowserHostAttachment::Attached,
            listener_count,
            capture: None,
        };
        self.mutation_count = self.mutation_count.saturating_add(1);
        Ok(())
    }

    pub fn set_capture(&mut self, pointer_id: i32) -> Result<(), BrowserLifecycleDiagnostic> {
        let BrowserLifecyclePhase::Mounted { capture, .. } = &mut self.phase else {
            return Err(BrowserLifecycleDiagnostic::PostUnmount);
        };
        *capture = Some(pointer_id);
        self.mutation_count = self.mutation_count.saturating_add(1);
        Ok(())
    }

    pub fn clear_capture(&mut self) {
        if let BrowserLifecyclePhase::Mounted { capture, .. } = &mut self.phase {
            *capture = None;
        }
    }

    pub fn detach_host(&mut self) {
        if let BrowserLifecyclePhase::Mounted { host, .. } = &mut self.phase {
            *host = BrowserHostAttachment::Detached;
        }
    }

    pub fn unmount(&mut self) {
        if !self.is_mounted() {
            return;
        }
        self.phase = BrowserLifecyclePhase::Unmounted;
        self.cleanup_count = self.cleanup_count.saturating_add(1);
        self.mutation_count = self.mutation_count.saturating_add(1);
    }

    pub fn callback(&mut self) -> Result<(), BrowserLifecycleDiagnostic> {
        let BrowserLifecyclePhase::Mounted { host, .. } = self.phase else {
            return Err(BrowserLifecycleDiagnostic::PostUnmount);
        };
        if host != BrowserHostAttachment::Attached {
            return Err(BrowserLifecycleDiagnostic::DetachedHost);
        }
        self.mutation_count = self.mutation_count.saturating_add(1);
        Ok(())
    }
}

/// Event-driven dirty flag and `requestAnimationFrame` coalescing state.
#[derive(Debug, Default)]
pub struct DirtyFrameScheduler {
    dirty: Cell<bool>,
    frame_scheduled: Cell<bool>,
}

impl DirtyFrameScheduler {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            dirty: Cell::new(false),
            frame_scheduled: Cell::new(false),
        }
    }

    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.dirty.get()
    }

    #[must_use]
    pub fn is_frame_scheduled(&self) -> bool {
        self.frame_scheduled.get()
    }

    /// Marks the surface dirty and returns `true` when the caller should
    /// request a new animation frame (i.e. none is currently scheduled).
    pub fn mark_dirty(&self) -> bool {
        self.dirty.set(true);
        !self.frame_scheduled.get()
    }

    /// Records whether the animation frame request succeeded.
    pub fn set_frame_scheduled(&self, scheduled: bool) {
        self.frame_scheduled.set(scheduled);
    }

    /// Called at the start of an animation frame callback. Clears the pending
    /// scheduled flag and returns whether a frame actually needs to be drawn.
    pub fn begin_scheduled_frame(&self) -> bool {
        self.frame_scheduled.set(false);
        self.dirty.replace(false)
    }

    /// Clears the dirty flag (e.g. immediately before a synchronous paint).
    pub fn clear_dirty(&self) {
        self.dirty.set(false);
    }
}

/// Bounded non-re-entrant FIFO dispatch mailbox.
///
/// Re-entrant pushes while a pump is active enqueue into the bounded
/// `VecDeque` instead of borrowing the handler state mutably a second time.
#[derive(Debug)]
pub struct BoundedDispatchQueue<T> {
    capacity: usize,
    queue: RefCell<VecDeque<T>>,
    is_pumping: Cell<bool>,
}

struct PumpGuard<'a>(&'a Cell<bool>);

impl Drop for PumpGuard<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

impl<T> BoundedDispatchQueue<T> {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let bounded = capacity.max(1);
        Self {
            capacity: bounded,
            queue: RefCell::new(VecDeque::with_capacity(bounded.min(64))),
            is_pumping: Cell::new(false),
        }
    }

    /// Enqueues `message` and, if no pump is already running on the call stack,
    /// drains all queued messages sequentially through `handle`.
    /// Returns the number of messages drained by this call (`0` on re-entrant
    /// enqueue).
    pub fn dispatch(&self, message: T, mut handle: impl FnMut(T)) -> usize {
        {
            let mut queue = self.queue.borrow_mut();
            if queue.len() >= self.capacity {
                queue.pop_front();
            }
            queue.push_back(message);
        }
        if self.is_pumping.replace(true) {
            return 0;
        }
        let _guard = PumpGuard(&self.is_pumping);
        let mut drained = 0usize;
        loop {
            let next = self.queue.borrow_mut().pop_front();
            let Some(item) = next else {
                break;
            };
            handle(item);
            drained = drained.saturating_add(1);
        }
        drained
    }

    #[must_use]
    pub fn is_pumping(&self) -> bool {
        self.is_pumping.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geometry(generation: u64) -> BrowserGeometryFacts {
        BrowserGeometryFacts {
            generation,
            host_width_pixels: 800.0,
            host_height_pixels: 480.0,
            cell_width_pixels: 10.0,
            cell_height_pixels: 20.0,
            grid_columns: 80,
            grid_rows: 24,
            device_scale: 1.0,
            attached: true,
        }
    }

    #[test]
    fn geometry_requires_current_visible_measurement() {
        let mut state = BrowserGeometryState::default();
        state.accept(geometry(1)).unwrap();
        assert_eq!(
            state.route_bounds(1, 2, 5),
            Err(BrowserGeometryDiagnostic::FrameGenerationMismatch)
        );
        state.mark_visible_frame(1).unwrap();
        assert_eq!(state.route_bounds(1, 2, 5), Ok(WebGridBounds::new(80, 24)));
        assert_eq!(
            state.route_bounds(0, 2, 5),
            Err(BrowserGeometryDiagnostic::FrameGenerationMismatch)
        );
        assert_eq!(
            state.route_bounds(1, 80, 5),
            Err(BrowserGeometryDiagnostic::CoordinateOutOfBounds)
        );
    }

    #[test]
    fn geometry_rejects_zero_detached_non_finite_overflow_and_stale_without_mutation() {
        let mut state = BrowserGeometryState::default();
        state.accept(geometry(2)).unwrap();
        let accepted = state;
        let mut cases = Vec::new();
        let mut zero = geometry(3);
        zero.host_width_pixels = 0.0;
        cases.push((zero, BrowserGeometryDiagnostic::ZeroSized));
        let mut detached = geometry(3);
        detached.attached = false;
        cases.push((detached, BrowserGeometryDiagnostic::DetachedHost));
        let mut non_finite = geometry(3);
        non_finite.cell_width_pixels = f64::NAN;
        cases.push((non_finite, BrowserGeometryDiagnostic::NonFinite));
        let mut overflow = geometry(3);
        overflow.grid_columns = MAX_GRID_AXIS.saturating_add(1);
        cases.push((overflow, BrowserGeometryDiagnostic::Overflowing));
        cases.push((geometry(1), BrowserGeometryDiagnostic::StaleGeneration));
        for (facts, diagnostic) in cases {
            assert_eq!(state.accept(facts), Err(diagnostic));
            assert_eq!(state, accepted);
        }
    }

    #[test]
    fn capability_inventory_rejects_fallback_promotion_and_missing_policy() {
        let rows = browser_input_capabilities();
        assert!(capability_inventory_issues(&rows).is_empty());
        assert_eq!(
            render_capability_tsv(&rows),
            include_str!("../../../../docs/generated/ratzilla-browser-input/capabilities.tsv")
        );
        let mut malformed = rows[0].clone();
        malformed.evidence = BrowserEvidenceGrade::SimulatedFallback;
        malformed.reason = "";
        let issues = capability_inventory_issues(&[malformed.clone(), malformed]);
        assert!(issues.iter().any(|issue| issue.contains("duplicate")));
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("mounted evidence"))
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("reason or next action"))
        );
    }

    #[test]
    fn extended_input_routes_once_and_rejects_invalid_facts() {
        let mut state = ExtendedInputState::default();
        assert_eq!(
            state.apply(
                1,
                BrowserInputSource::DomWheel,
                ExtendedBrowserInput::Wheel { delta_rows: 3.0 }
            ),
            ExtendedInputOutcome::Accepted { route_count: 1 }
        );
        let accepted = state.clone();
        assert_eq!(
            state.apply(
                1,
                BrowserInputSource::DomWheel,
                ExtendedBrowserInput::Wheel { delta_rows: 3.0 }
            ),
            ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::DuplicateEvent)
        );
        assert_eq!(state, accepted);
        assert_eq!(
            state.apply(
                2,
                BrowserInputSource::Unknown,
                ExtendedBrowserInput::MetaKey
            ),
            ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::UnknownSource)
        );
        assert_eq!(state, accepted);
        assert_eq!(
            state.apply(
                3,
                BrowserInputSource::DomWheel,
                ExtendedBrowserInput::Wheel {
                    delta_rows: f64::INFINITY
                }
            ),
            ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::NonFiniteWheel)
        );
        assert_eq!(state, accepted);
        assert_eq!(
            state.apply(
                4,
                BrowserInputSource::DomKeyCapture,
                ExtendedBrowserInput::RepeatKey
            ),
            ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::RepeatRejected)
        );
        assert_eq!(state, accepted);
    }

    #[test]
    fn drag_touch_focus_composition_and_capture_loss_are_bounded() {
        let mut state = ExtendedInputState::default();
        assert!(matches!(
            state.apply(
                1,
                BrowserInputSource::DomPointer,
                ExtendedBrowserInput::DragStart { pointer_id: 7 }
            ),
            ExtendedInputOutcome::Accepted { .. }
        ));
        assert_eq!(
            state.apply(
                2,
                BrowserInputSource::DomPointer,
                ExtendedBrowserInput::DragUpdate { pointer_id: 8 }
            ),
            ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::StaleCapture)
        );
        assert!(matches!(
            state.apply(
                3,
                BrowserInputSource::DomPointer,
                ExtendedBrowserInput::CaptureLost { pointer_id: 7 }
            ),
            ExtendedInputOutcome::Accepted { .. }
        ));
        assert_eq!(state.active_capture, None);
        assert_eq!(
            state.apply(
                4,
                BrowserInputSource::DomTouch,
                ExtendedBrowserInput::TouchStart { touches: 2 }
            ),
            ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::UnsupportedTouchCount)
        );
        assert!(matches!(
            state.apply(
                5,
                BrowserInputSource::DomFocus,
                ExtendedBrowserInput::Focus { focused: true }
            ),
            ExtendedInputOutcome::Accepted { .. }
        ));
        assert_eq!(
            state.apply(
                6,
                BrowserInputSource::DomComposition,
                ExtendedBrowserInput::CompositionCommit {
                    text: String::new()
                }
            ),
            ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::EmptyComposition)
        );
        assert!(matches!(
            state.apply(
                7,
                BrowserInputSource::DomComposition,
                ExtendedBrowserInput::CompositionCommit {
                    text: "é".to_string()
                }
            ),
            ExtendedInputOutcome::Accepted { .. }
        ));
        assert_eq!(state.committed_text, "é");
    }

    #[test]
    fn lifecycle_cleanup_is_idempotent_and_post_unmount_is_inert() {
        let mut lifecycle = BrowserLifecycleState::default();
        assert_eq!(
            lifecycle.mount(false, 4, true, true),
            Err(BrowserLifecycleDiagnostic::DetachedHost)
        );
        assert_eq!(
            lifecycle.mount(true, 0, true, true),
            Err(BrowserLifecycleDiagnostic::RegistrationFailed)
        );
        assert_eq!(
            lifecycle.mount(true, 4, true, false),
            Err(BrowserLifecycleDiagnostic::BackendFailed)
        );
        lifecycle.mount(true, 4, true, true).unwrap();
        assert_eq!(
            lifecycle.mount(true, 4, true, true),
            Err(BrowserLifecycleDiagnostic::AlreadyMounted)
        );
        lifecycle.set_capture(9).unwrap();
        assert_eq!(lifecycle.capture(), Some(9));
        lifecycle.unmount();
        let cleaned = lifecycle.clone();
        lifecycle.unmount();
        assert_eq!(lifecycle, cleaned);
        assert_eq!(lifecycle.capture(), None);
        assert_eq!(lifecycle.listener_count(), 0);
        assert!(!lifecycle.is_redraw_registered());
        assert_eq!(
            lifecycle.callback(),
            Err(BrowserLifecycleDiagnostic::PostUnmount)
        );
        assert_eq!(lifecycle, cleaned);
    }

    #[test]
    fn lifecycle_can_mount_again_after_complete_cleanup() {
        let mut lifecycle = BrowserLifecycleState::default();
        lifecycle.mount(true, 3, true, true).unwrap();
        lifecycle.unmount();
        lifecycle.mount(true, 2, true, true).unwrap();
        assert!(lifecycle.is_mounted());
        assert!(lifecycle.is_host_attached());
        assert!(lifecycle.is_redraw_registered());
        assert_eq!(lifecycle.cleanup_count, 1);
        assert_eq!(lifecycle.listener_count(), 2);
    }

    #[test]
    fn dirty_frame_scheduler_coalesces_requests_and_stays_quiescent_when_clean() {
        let scheduler = DirtyFrameScheduler::new();
        assert!(!scheduler.is_dirty());
        assert!(!scheduler.is_frame_scheduled());

        assert!(scheduler.mark_dirty());
        scheduler.set_frame_scheduled(true);
        assert!(!scheduler.mark_dirty(), "already scheduled frame must coalesce");
        assert!(scheduler.is_dirty());
        assert!(scheduler.is_frame_scheduled());

        assert!(scheduler.begin_scheduled_frame());
        assert!(!scheduler.is_dirty());
        assert!(!scheduler.is_frame_scheduled());

        assert!(
            !scheduler.begin_scheduled_frame(),
            "clean frame must remain quiescent"
        );
    }

    #[test]
    fn bounded_dispatch_queue_handles_reentrant_enqueue_without_panicking() {
        let queue = BoundedDispatchQueue::new(4);
        let state = RefCell::new(Vec::new());

        let drained = queue.dispatch(1, |msg| {
            state.borrow_mut().push(msg);
            if msg == 1 {
                let nested = queue.dispatch(2, |m| state.borrow_mut().push(m));
                assert_eq!(nested, 0, "re-entrant dispatch must enqueue without pumping");
                let nested2 = queue.dispatch(3, |m| state.borrow_mut().push(m));
                assert_eq!(nested2, 0);
            }
        });

        assert_eq!(drained, 3);
        assert_eq!(*state.borrow(), vec![1, 2, 3]);
        assert!(!queue.is_pumping());
    }

    #[test]
    fn a_rejected_input_does_not_evict_a_deduplication_id() {
        let mut state = ExtendedInputState::default();
        for id in 1..=MAX_EVENT_IDS as u64 {
            let wheel = ExtendedBrowserInput::Wheel { delta_rows: 1.0 };
            assert!(matches!(
                state.apply(id, BrowserInputSource::DomWheel, wheel),
                ExtendedInputOutcome::Accepted { .. }
            ));
        }
        let full = state.clone();

        let rejected = state.apply(
            MAX_EVENT_IDS as u64 + 1,
            BrowserInputSource::DomKeyCapture,
            ExtendedBrowserInput::RepeatKey,
        );

        assert_eq!(
            rejected,
            ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::RepeatRejected)
        );
        assert_eq!(
            state, full,
            "a rejected input must leave the state unchanged"
        );
        let replay = state.apply(
            1,
            BrowserInputSource::DomWheel,
            ExtendedBrowserInput::Wheel { delta_rows: 1.0 },
        );
        assert_eq!(
            replay,
            ExtendedInputOutcome::Rejected(ExtendedInputDiagnostic::DuplicateEvent)
        );
    }
}
