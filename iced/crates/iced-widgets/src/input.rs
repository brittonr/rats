//! Iced-native event normalization with checked geometry and shared routing.

use iced::{Event, Point, Size, keyboard, mouse, touch, window};
use ratcore::action_registry::{
    KeyAdapterDiagnostic, LogicalKeystroke, RendererKeyCapabilities, RendererKeyInput,
    normalize_renderer_key_input,
};
use ratcore::pointer_input_routing::{
    HitMap, PointerAdapterProjection, PointerButton, PointerButtonSet, PointerCaptureTransition,
    PointerClickCount, PointerCoordinateSpace, PointerEvent, PointerModifiers, PointerPhase,
    PointerPoint, PointerRenderer, PointerRouteOutcome, PointerSource, PointerTargetId,
    PointerWheelDelta, PointerWheelUnit, project_renderer_pointer_route,
};

/// Native coordinate interpretation at the Iced package boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedCoordinateKind {
    /// Iced logical window coordinates; scale is validated but not reapplied.
    Logical,
    /// Physical coordinates that must be divided by the supplied scale.
    Physical,
}

/// Geometry metadata used while normalizing Iced positions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IcedGeometryContext {
    /// Whether supplied coordinates are logical or physical.
    pub coordinate_kind: IcedCoordinateKind,
    /// Native scale factor. It must be finite and greater than zero.
    pub scale_factor: f64,
    /// Logical surface width.
    pub logical_width: f64,
    /// Logical surface height.
    pub logical_height: f64,
}

impl IcedGeometryContext {
    /// Creates logical-coordinate geometry for an Iced window.
    #[must_use]
    pub const fn logical(width: f64, height: f64, scale_factor: f64) -> Self {
        Self {
            coordinate_kind: IcedCoordinateKind::Logical,
            scale_factor,
            logical_width: width,
            logical_height: height,
        }
    }

    /// Creates physical-coordinate geometry for an adapter boundary.
    #[must_use]
    pub const fn physical(width: f64, height: f64, scale_factor: f64) -> Self {
        Self {
            coordinate_kind: IcedCoordinateKind::Physical,
            scale_factor,
            logical_width: width,
            logical_height: height,
        }
    }
}

/// Stable Iced input adapter diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IcedInputIssueCode {
    /// Coordinate or size is NaN or infinite.
    NonFiniteGeometry,
    /// Coordinate is negative.
    NegativeCoordinate,
    /// Coordinate cannot fit shared integer space.
    CoordinateOverflow,
    /// Scale is zero, negative, NaN, or infinite.
    InvalidScale,
    /// Position is outside or surface dimensions are impossible.
    ImpossibleGeometry,
    /// A position-dependent event arrived before cursor position.
    MissingPointerPosition,
    /// Iced reported an unsupported mouse button.
    UnsupportedButton,
    /// Iced reported an event class or phase outside the supported set.
    UnsupportedEvent,
}

/// Deterministic Iced input adapter diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedInputIssue {
    /// Stable diagnostic code.
    pub code: IcedInputIssueCode,
    /// Event or field associated with the failure.
    pub subject: String,
    /// Human-readable explanation.
    pub message: String,
}

impl IcedInputIssue {
    fn new(
        code: IcedInputIssueCode,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Logical keyboard phase supplied to the Iced shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedKeyPhase {
    /// Key press.
    Pressed,
    /// Key release.
    Released,
}

/// Renderer-neutral keyboard input extracted from Iced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedKeyInput {
    /// Stable logical key label.
    pub key: String,
    /// Press or release.
    pub phase: IcedKeyPhase,
    /// Active modifiers.
    pub modifiers: PointerModifiers,
    /// Renderer-owned physical key location label.
    pub location: String,
    /// Shared Ratcore logical stroke for accepted key presses.
    pub stroke: Option<LogicalKeystroke>,
    /// Shared deterministic key-normalization diagnostics.
    pub diagnostics: Vec<KeyAdapterDiagnostic>,
}

/// Iced window lifecycle input retained in the Iced shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedWindowInput {
    /// Logical window dimensions.
    Resized { width: u32, height: u32 },
    /// Window gained focus.
    Focused,
    /// Window lost focus.
    Unfocused,
    /// Native close was requested.
    CloseRequested,
    /// Runtime requested a redraw; ambient timestamp is intentionally dropped.
    RedrawRequested,
    /// Native window opened.
    Opened { width: u32, height: u32 },
    /// Native window closed.
    Closed,
}

/// Normalized input delivered by the Iced package boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedNormalizedInput {
    /// Shared pointer input.
    Pointer(PointerEvent),
    /// Logical keyboard input.
    Key(IcedKeyInput),
    /// Committed text carried by an Iced key press.
    Text(String),
    /// Iced-owned window lifecycle input.
    Window(IcedWindowInput),
}

/// Stateful native event adapter. Cursor/button/modifier/capture state is
/// renderer-local and is never inserted into Ratcore domain state.
#[derive(Debug, Clone, PartialEq)]
pub struct IcedInputAdapter {
    geometry: IcedGeometryContext,
    cursor: Option<PointerPoint>,
    modifiers: PointerModifiers,
    buttons: PointerButtonSet,
    captured_target: Option<PointerTargetId>,
    /// A drag was cancelled (the pointer left the window) and its button has not been released.
    gesture_cancelled: bool,
    /// Wheel travel below one unit that has not been emitted yet, with the unit it is in.
    wheel_remainder: WheelRemainder,
}

/// Fractional wheel travel carried between events. High-resolution wheels and touchpads report
/// fractions of a line (or pixel) per event; rounding each event on its own drops them all.
#[derive(Debug, Clone, PartialEq, Default)]
struct WheelRemainder {
    unit: Option<PointerWheelUnit>,
    x: f32,
    y: f32,
}

impl IcedInputAdapter {
    /// Creates an adapter for one Iced window.
    #[must_use]
    pub fn new(geometry: IcedGeometryContext) -> Self {
        Self {
            geometry,
            cursor: None,
            modifiers: PointerModifiers::default(),
            buttons: PointerButtonSet::none(),
            captured_target: None,
            gesture_cancelled: false,
            wheel_remainder: WheelRemainder::default(),
        }
    }

    /// Returns renderer-local capture metadata for tests and shell bridging.
    #[must_use]
    pub fn captured_target(&self) -> Option<&PointerTargetId> {
        self.captured_target.as_ref()
    }

    /// Updates the checked geometry after an accepted native resize.
    pub fn set_geometry(&mut self, geometry: IcedGeometryContext) {
        self.geometry = geometry;
    }

    /// Applies a routed capture transition to renderer-local adapter state.
    pub fn accept_route(&mut self, outcome: &PointerRouteOutcome) {
        let PointerRouteOutcome::Routed(route) = outcome else {
            return;
        };
        match route.capture {
            PointerCaptureTransition::Start | PointerCaptureTransition::Update => {
                self.captured_target = Some(route.target_id.clone());
            }
            PointerCaptureTransition::Release | PointerCaptureTransition::Cancel => {
                self.captured_target = None;
            }
            PointerCaptureTransition::None | PointerCaptureTransition::Modal => {}
        }
    }

    /// Normalizes one actual Iced event. Failed input restores all previously
    /// accepted adapter state.
    ///
    /// # Errors
    ///
    /// Returns a stable diagnostic for malformed geometry, unsupported buttons,
    /// missing cursor state, or unsupported native event classes.
    pub fn normalize_event(
        &mut self,
        event: Event,
    ) -> Result<Vec<IcedNormalizedInput>, IcedInputIssue> {
        let accepted = self.clone();
        match self.normalize_event_inner(event) {
            Ok(inputs) => Ok(inputs),
            Err(issue) => {
                *self = accepted;
                Err(issue)
            }
        }
    }

    /// Routes one normalized pointer input through the shared hit map and
    /// applies only accepted shared capture metadata locally.
    #[must_use]
    pub fn route_pointer(
        &mut self,
        event: &PointerEvent,
        hit_map: &HitMap,
    ) -> PointerAdapterProjection {
        let projection = project_renderer_pointer_route(PointerRenderer::Iced, event, hit_map);
        self.accept_route(&projection.outcome);
        projection
    }

    fn normalize_event_inner(
        &mut self,
        event: Event,
    ) -> Result<Vec<IcedNormalizedInput>, IcedInputIssue> {
        match event {
            Event::Mouse(event) => self.normalize_mouse(event),
            Event::Keyboard(event) => self.normalize_keyboard(event),
            Event::Touch(event) => self.normalize_touch(event),
            Event::Window(event) => self.normalize_window(event),
            Event::InputMethod(_) => Err(IcedInputIssue::new(
                IcedInputIssueCode::UnsupportedEvent,
                "input-method",
                "Iced does not normalize input method events",
            )),
        }
    }

    fn normalize_mouse(
        &mut self,
        event: mouse::Event,
    ) -> Result<Vec<IcedNormalizedInput>, IcedInputIssue> {
        match event {
            mouse::Event::CursorEntered => {
                self.pointer_at_cursor(PointerButton::None, PointerPhase::Enter)
            }
            mouse::Event::CursorLeft => {
                let phase = if self.captured_target.is_some() {
                    PointerPhase::DragCancel
                } else {
                    PointerPhase::Leave
                };
                let output = self.pointer_at_cursor(PointerButton::None, phase)?;
                if self.captured_target.is_some() {
                    self.captured_target = None;
                    self.buttons = PointerButtonSet::none();
                    // The release that ends this gesture is not a click on whatever is under the
                    // pointer: the gesture was cancelled before the button came up.
                    self.gesture_cancelled = true;
                }
                Ok(output)
            }
            mouse::Event::CursorMoved { position } => {
                let cursor = normalize_iced_position(position, self.geometry)?;
                self.cursor = Some(cursor);
                let phase = if self.buttons.is_empty() {
                    PointerPhase::Move
                } else if self.captured_target.is_some() {
                    PointerPhase::DragUpdate
                } else {
                    PointerPhase::DragStart
                };
                self.pointer_at_cursor(PointerButton::None, phase)
            }
            mouse::Event::ButtonPressed(button) => {
                let button = normalize_button(button)?;
                self.gesture_cancelled = false;
                self.buttons = button_set_with(&self.buttons, &button, true);
                self.pointer_at_cursor(button, PointerPhase::Down)
            }
            mouse::Event::ButtonReleased(button) => {
                let button = normalize_button(button)?;
                if self.gesture_cancelled {
                    self.gesture_cancelled = false;
                    self.buttons = button_set_with(&self.buttons, &button, false);
                    return Ok(Vec::new());
                }
                let phase = if self.captured_target.is_some() {
                    PointerPhase::DragCommit
                } else {
                    PointerPhase::Up
                };
                let output = self.pointer_at_cursor(button.clone(), phase)?;
                self.buttons = button_set_with(&self.buttons, &button, false);
                if self.captured_target.is_some() {
                    self.captured_target = None;
                }
                Ok(output)
            }
            mouse::Event::WheelScrolled { delta } => {
                let wheel = self.normalize_wheel(delta)?;
                let mut event = self.pointer_event(PointerButton::None, PointerPhase::Wheel)?;
                // Travel that has not added up to a whole unit yet emits nothing.
                if wheel.horizontal == 0 && wheel.vertical == 0 {
                    return Ok(Vec::new());
                }
                event.wheel_delta = Some(wheel);
                Ok(vec![IcedNormalizedInput::Pointer(event)])
            }
        }
    }

    /// The whole units of `delta` plus the remainder carried from earlier events; the new
    /// remainder stays in the adapter. A change of unit starts a fresh remainder.
    fn normalize_wheel(
        &mut self,
        delta: mouse::ScrollDelta,
    ) -> Result<PointerWheelDelta, IcedInputIssue> {
        let (x, y, unit) = checked_wheel(delta)?;
        let carried = &mut self.wheel_remainder;
        if carried.unit.as_ref() != Some(&unit) {
            *carried = WheelRemainder {
                unit: Some(unit.clone()),
                x: 0.0,
                y: 0.0,
            };
        }
        // winit reports a tilt to the left as +x, while the shared wheel delta (and the terminal
        // bridge, which maps ScrollLeft to -1) counts rightwards as positive.
        let total_x = carried.x - x;
        let total_y = carried.y + y;
        let whole_x = total_x.trunc();
        let whole_y = total_y.trunc();
        carried.x = total_x - whole_x;
        carried.y = total_y - whole_y;
        // The checked inputs are within i32 range; the carried fraction is below one unit.
        #[allow(clippy::cast_possible_truncation)]
        Ok(PointerWheelDelta::new(whole_x as i32, whole_y as i32, unit))
    }

    fn normalize_keyboard(
        &mut self,
        event: keyboard::Event,
    ) -> Result<Vec<IcedNormalizedInput>, IcedInputIssue> {
        match event {
            keyboard::Event::KeyPressed {
                key,
                location,
                modifiers,
                text,
                repeat,
                ..
            } => {
                self.modifiers = normalize_modifiers(modifiers);
                let key = key_label(&key);
                let (stroke, diagnostics) =
                    normalize_logical_key(&key, self.modifiers, &location, repeat);
                let mut output = vec![IcedNormalizedInput::Key(IcedKeyInput {
                    key,
                    phase: IcedKeyPhase::Pressed,
                    modifiers: self.modifiers,
                    location: format!("{location:?}"),
                    stroke,
                    diagnostics,
                })];
                // Committed text never contains control characters. A key's text can carry its
                // control character (Enter, Tab, Backspace, Escape, Ctrl chords), which is the
                // key's business (reported above), not typed text; Iced's own `text_input`
                // filters `is_control` characters out of key text for the same reason.
                if let Some(text) =
                    text.filter(|text| !text.is_empty() && !text.chars().any(char::is_control))
                {
                    output.push(IcedNormalizedInput::Text(text.to_string()));
                }
                Ok(output)
            }
            keyboard::Event::KeyReleased {
                key,
                location,
                modifiers,
                ..
            } => {
                self.modifiers = normalize_modifiers(modifiers);
                Ok(vec![IcedNormalizedInput::Key(IcedKeyInput {
                    key: key_label(&key),
                    phase: IcedKeyPhase::Released,
                    modifiers: self.modifiers,
                    location: format!("{location:?}"),
                    stroke: None,
                    diagnostics: Vec::new(),
                })])
            }
            keyboard::Event::ModifiersChanged(modifiers) => {
                self.modifiers = normalize_modifiers(modifiers);
                Ok(Vec::new())
            }
        }
    }

    fn normalize_touch(
        &mut self,
        event: touch::Event,
    ) -> Result<Vec<IcedNormalizedInput>, IcedInputIssue> {
        let (position, phase) = match event {
            touch::Event::FingerPressed { position, .. } => (position, PointerPhase::Down),
            touch::Event::FingerMoved { position, .. } => (position, PointerPhase::DragUpdate),
            touch::Event::FingerLifted { position, .. } => (position, PointerPhase::DragCommit),
            touch::Event::FingerLost { position, .. } => (position, PointerPhase::DragCancel),
        };
        let point = normalize_iced_position(position, self.geometry)?;
        self.cursor = Some(point);
        let ends_gesture = matches!(phase, PointerPhase::DragCommit | PointerPhase::DragCancel);
        let mut pointer =
            PointerEvent::new(point, PointerButton::Primary, phase, PointerSource::Touch)
                .with_buttons(PointerButtonSet::from_button(&PointerButton::Primary))
                .with_modifiers(self.modifiers);
        if let Some(target) = &self.captured_target {
            pointer.captured_target = Some(target.clone());
        }
        // A finger that lifts or is lost ends its gesture whatever the route decides
        // (the mouse release path does the same), or a stale capture would swallow
        // every later touch.
        if ends_gesture {
            self.captured_target = None;
        }
        Ok(vec![IcedNormalizedInput::Pointer(pointer)])
    }

    fn normalize_window(
        &mut self,
        event: window::Event,
    ) -> Result<Vec<IcedNormalizedInput>, IcedInputIssue> {
        let input = match event {
            window::Event::Opened { size, .. } => {
                let (width, height) = normalize_size(size)?;
                IcedWindowInput::Opened { width, height }
            }
            window::Event::Closed => IcedWindowInput::Closed,
            window::Event::Resized(size) => {
                let (width, height) = normalize_size(size)?;
                self.geometry.logical_width = f64::from(width);
                self.geometry.logical_height = f64::from(height);
                IcedWindowInput::Resized { width, height }
            }
            window::Event::RedrawRequested(_) => IcedWindowInput::RedrawRequested,
            window::Event::CloseRequested => IcedWindowInput::CloseRequested,
            window::Event::Focused => IcedWindowInput::Focused,
            window::Event::Unfocused => IcedWindowInput::Unfocused,
            window::Event::Moved(_)
            | window::Event::Rescaled(_)
            | window::Event::FileHovered(_)
            | window::Event::FileDropped(_)
            | window::Event::FilesHoveredLeft => {
                return Err(IcedInputIssue::new(
                    IcedInputIssueCode::UnsupportedEvent,
                    "window",
                    "Iced does not normalize this window event class",
                ));
            }
        };
        Ok(vec![IcedNormalizedInput::Window(input)])
    }

    fn pointer_at_cursor(
        &self,
        button: PointerButton,
        phase: PointerPhase,
    ) -> Result<Vec<IcedNormalizedInput>, IcedInputIssue> {
        Ok(vec![IcedNormalizedInput::Pointer(
            self.pointer_event(button, phase)?,
        )])
    }

    fn pointer_event(
        &self,
        button: PointerButton,
        phase: PointerPhase,
    ) -> Result<PointerEvent, IcedInputIssue> {
        let position = self.cursor.ok_or_else(|| {
            IcedInputIssue::new(
                IcedInputIssueCode::MissingPointerPosition,
                "cursor",
                "position-dependent Iced event arrived before cursor movement",
            )
        })?;
        let mut event = PointerEvent::new(position, button, phase, PointerSource::Mouse)
            .with_coordinate_space(PointerCoordinateSpace::Viewport)
            .with_buttons(self.buttons.clone())
            .with_click_count(PointerClickCount::Single)
            .with_modifiers(self.modifiers);
        if let Some(target) = &self.captured_target {
            event.captured_target = Some(target.clone());
        }
        Ok(event)
    }
}

/// Converts a floating native point into shared integer viewport coordinates.
///
/// # Errors
///
/// Rejects invalid scale, non-finite, negative, overflowing, and out-of-bounds
/// coordinates.
pub fn normalize_position(
    x: f64,
    y: f64,
    context: IcedGeometryContext,
) -> Result<PointerPoint, IcedInputIssue> {
    validate_geometry_context(context)?;
    if !x.is_finite() || !y.is_finite() {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::NonFiniteGeometry,
            "pointer-position",
            "Iced pointer coordinate must be finite",
        ));
    }
    let (logical_x, logical_y) = match context.coordinate_kind {
        IcedCoordinateKind::Logical => (x, y),
        IcedCoordinateKind::Physical => (x / context.scale_factor, y / context.scale_factor),
    };
    if logical_x < 0.0 || logical_y < 0.0 {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::NegativeCoordinate,
            "pointer-position",
            "Iced pointer coordinate must not be negative",
        ));
    }
    if logical_x >= context.logical_width || logical_y >= context.logical_height {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::ImpossibleGeometry,
            "pointer-position",
            "Iced pointer coordinate is outside the logical surface",
        ));
    }
    if logical_x > f64::from(i32::MAX) || logical_y > f64::from(i32::MAX) {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::CoordinateOverflow,
            "pointer-position",
            "Iced pointer coordinate exceeds shared integer space",
        ));
    }
    #[allow(clippy::cast_possible_truncation)]
    Ok(PointerPoint::new(
        logical_x.floor() as i32,
        logical_y.floor() as i32,
    ))
}

fn normalize_iced_position(
    position: Point,
    context: IcedGeometryContext,
) -> Result<PointerPoint, IcedInputIssue> {
    normalize_position(f64::from(position.x), f64::from(position.y), context)
}

fn validate_geometry_context(context: IcedGeometryContext) -> Result<(), IcedInputIssue> {
    if !context.scale_factor.is_finite() || context.scale_factor <= 0.0 {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::InvalidScale,
            "scale-factor",
            "Iced scale factor must be finite and greater than zero",
        ));
    }
    if !context.logical_width.is_finite()
        || !context.logical_height.is_finite()
        || context.logical_width <= 0.0
        || context.logical_height <= 0.0
    {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::ImpossibleGeometry,
            "surface-size",
            "Iced logical surface dimensions must be finite and positive",
        ));
    }
    Ok(())
}

fn normalize_size(size: Size) -> Result<(u32, u32), IcedInputIssue> {
    let width = f64::from(size.width);
    let height = f64::from(size.height);
    if !width.is_finite() || !height.is_finite() {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::NonFiniteGeometry,
            "window-size",
            "Iced window dimensions must be finite",
        ));
    }
    if width <= 0.0 || height <= 0.0 || width > f64::from(u32::MAX) || height > f64::from(u32::MAX)
    {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::ImpossibleGeometry,
            "window-size",
            "Iced window dimensions must be positive and representable",
        ));
    }
    #[allow(clippy::cast_possible_truncation)]
    Ok((width.floor() as u32, height.floor() as u32))
}

fn normalize_button(button: mouse::Button) -> Result<PointerButton, IcedInputIssue> {
    match button {
        mouse::Button::Left => Ok(PointerButton::Primary),
        mouse::Button::Right => Ok(PointerButton::Secondary),
        mouse::Button::Middle => Ok(PointerButton::Middle),
        mouse::Button::Back => Ok(PointerButton::Back),
        mouse::Button::Forward => Ok(PointerButton::Forward),
        mouse::Button::Other(number) => Err(IcedInputIssue::new(
            IcedInputIssueCode::UnsupportedButton,
            number.to_string(),
            "Iced does not normalize this mouse button",
        )),
    }
}

/// The finite, representable wheel travel of `delta` and its unit.
fn checked_wheel(
    delta: mouse::ScrollDelta,
) -> Result<(f32, f32, PointerWheelUnit), IcedInputIssue> {
    let (x, y, unit) = match delta {
        mouse::ScrollDelta::Lines { x, y } => (x, y, PointerWheelUnit::Lines),
        mouse::ScrollDelta::Pixels { x, y } => (x, y, PointerWheelUnit::Pixels),
    };
    if !x.is_finite() || !y.is_finite() {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::NonFiniteGeometry,
            "wheel-delta",
            "Iced wheel delta must be finite",
        ));
    }
    if f64::from(x).abs() > f64::from(i32::MAX) || f64::from(y).abs() > f64::from(i32::MAX) {
        return Err(IcedInputIssue::new(
            IcedInputIssueCode::CoordinateOverflow,
            "wheel-delta",
            "Iced wheel delta exceeds shared integer space",
        ));
    }
    Ok((x, y, unit))
}

fn normalize_modifiers(modifiers: keyboard::Modifiers) -> PointerModifiers {
    PointerModifiers {
        ctrl: modifiers.control(),
        alt: modifiers.alt(),
        shift: modifiers.shift(),
        meta: modifiers.logo(),
    }
}

fn normalize_logical_key(
    key: &str,
    modifiers: PointerModifiers,
    location: &keyboard::Location,
    repeat: bool,
) -> (Option<LogicalKeystroke>, Vec<KeyAdapterDiagnostic>) {
    let mut modifier_names = Vec::new();
    if modifiers.ctrl {
        modifier_names.push("control".to_string());
    }
    if modifiers.alt {
        modifier_names.push("alt".to_string());
    }
    if modifiers.shift {
        modifier_names.push("shift".to_string());
    }
    if modifiers.meta {
        modifier_names.push("meta".to_string());
    }
    let mut input = RendererKeyInput::new(key, modifier_names);
    input.location = Some(format!("{location:?}"));
    input.repeat = repeat;
    match normalize_renderer_key_input(&input, &RendererKeyCapabilities::iced()) {
        Ok(stroke) => (Some(stroke), Vec::new()),
        Err(diagnostics) => (None, diagnostics),
    }
}

fn key_label(key: &keyboard::Key) -> String {
    match key.as_ref() {
        keyboard::Key::Named(named) => format!("{named:?}"),
        keyboard::Key::Character(character) => character.to_string(),
        keyboard::Key::Unidentified => "Unidentified".to_string(),
    }
}

fn button_set_with(
    existing: &PointerButtonSet,
    button: &PointerButton,
    pressed: bool,
) -> PointerButtonSet {
    let mut next = existing.clone();
    match button {
        PointerButton::Primary => next.primary = pressed,
        PointerButton::Secondary => next.secondary = pressed,
        PointerButton::Middle => next.middle = pressed,
        PointerButton::Back => next.back = pressed,
        PointerButton::Forward => next.forward = pressed,
        PointerButton::None | PointerButton::Unsupported(_) => {}
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::{Key, key::Named};
    use ratcore::pointer_input_routing::{
        HitRegion, PointerDiagnosticCode, PointerRect, PointerRouteOutcome,
    };

    fn adapter() -> IcedInputAdapter {
        IcedInputAdapter::new(IcedGeometryContext::logical(100.0, 80.0, 2.0))
    }

    /// Wheel deltas emitted for one scroll event.
    fn wheel_deltas(
        adapter: &mut IcedInputAdapter,
        delta: mouse::ScrollDelta,
    ) -> Vec<(i32, i32, PointerWheelUnit)> {
        adapter
            .normalize_event(Event::Mouse(mouse::Event::WheelScrolled { delta }))
            .unwrap()
            .into_iter()
            .map(|input| {
                let IcedNormalizedInput::Pointer(event) = input else {
                    panic!("wheel input must be a pointer event");
                };
                let wheel = event.wheel_delta.expect("wheel phase carries a delta");
                (wheel.horizontal, wheel.vertical, wheel.unit)
            })
            .collect()
    }

    #[test]
    fn fractional_wheel_travel_accumulates_instead_of_rounding_away() {
        let mut adapter = adapter();
        adapter
            .normalize_event(Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(10.0, 10.0),
            }))
            .unwrap();

        // High-resolution wheels and touchpads report fractions of a line per event.
        let quarter = mouse::ScrollDelta::Lines { x: 0.0, y: 0.25 };
        let emitted: Vec<_> = (0..4)
            .flat_map(|_| wheel_deltas(&mut adapter, quarter))
            .collect();
        assert_eq!(emitted, [(0, 1, PointerWheelUnit::Lines)]);

        // The remainder keeps its sign and is per unit: pixels start from zero.
        let back = mouse::ScrollDelta::Lines { x: 0.0, y: -1.5 };
        assert_eq!(
            wheel_deltas(&mut adapter, back),
            [(0, -1, PointerWheelUnit::Lines)]
        );
        let half_back = mouse::ScrollDelta::Lines { x: 0.0, y: -0.5 };
        assert_eq!(
            wheel_deltas(&mut adapter, half_back),
            [(0, -1, PointerWheelUnit::Lines)]
        );
        let pixels = mouse::ScrollDelta::Pixels { x: 0.0, y: 0.5 };
        assert_eq!(wheel_deltas(&mut adapter, pixels), []);
    }

    #[test]
    fn logical_and_physical_coordinates_use_checked_conversion() {
        assert_eq!(
            normalize_position(9.9, 4.1, IcedGeometryContext::logical(10.0, 5.0, 2.0)),
            Ok(PointerPoint::new(9, 4))
        );
        assert_eq!(
            normalize_position(18.0, 8.0, IcedGeometryContext::physical(10.0, 5.0, 2.0)),
            Ok(PointerPoint::new(9, 4))
        );
    }

    #[test]
    fn invalid_geometry_and_scale_fail_without_mutating_adapter() {
        let cases = [
            (f64::NAN, 0.0, IcedInputIssueCode::NonFiniteGeometry),
            (f64::INFINITY, 0.0, IcedInputIssueCode::NonFiniteGeometry),
            (-1.0, 0.0, IcedInputIssueCode::NegativeCoordinate),
            (100.0, 0.0, IcedInputIssueCode::ImpossibleGeometry),
            (
                f64::from(i32::MAX) + 1.0,
                0.0,
                IcedInputIssueCode::ImpossibleGeometry,
            ),
        ];
        for (x, y, code) in cases {
            let issue = normalize_position(x, y, IcedGeometryContext::logical(100.0, 80.0, 1.0))
                .expect_err("invalid coordinate");
            assert_eq!(issue.code, code);
        }
        let issue = normalize_position(
            f64::from(i32::MAX) + 1.0,
            1.0,
            IcedGeometryContext::logical(f64::from(i32::MAX) + 10.0, 80.0, 1.0),
        )
        .expect_err("overflowing coordinate");
        assert_eq!(issue.code, IcedInputIssueCode::CoordinateOverflow);

        let issue = normalize_position(1.0, 1.0, IcedGeometryContext::logical(100.0, 80.0, 0.0))
            .expect_err("zero scale");
        assert_eq!(issue.code, IcedInputIssueCode::InvalidScale);

        let mut adapter = adapter();
        let accepted = adapter.clone();
        let issue = adapter
            .normalize_event(Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(f32::NAN, 2.0),
            }))
            .expect_err("invalid event");
        assert_eq!(issue.code, IcedInputIssueCode::NonFiniteGeometry);
        assert_eq!(adapter, accepted);
    }

    #[test]
    fn keyboard_text_modifiers_resize_focus_and_close_are_normalized() {
        let mut adapter = adapter();
        let pressed = adapter
            .normalize_event(Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                modified_key: Key::Named(Named::Enter),
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT,
                text: Some("x".into()),
                repeat: false,
            }))
            .expect("key press");
        let IcedNormalizedInput::Key(key) = &pressed[0] else {
            panic!("key input");
        };
        assert!(key.stroke.is_some());
        assert!(key.diagnostics.is_empty());
        assert_eq!(key.location, "Standard");
        assert_eq!(pressed[1], IcedNormalizedInput::Text("x".to_string()));

        let (_, diagnostics) = normalize_logical_key(
            "Enter",
            PointerModifiers {
                meta: true,
                ..PointerModifiers::default()
            },
            &keyboard::Location::Standard,
            false,
        );
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code
                == ratcore::action_registry::KeyAdapterDiagnosticCode::UnsupportedModifier
        }));

        for event in [
            window::Event::Resized(Size::new(50.0, 40.0)),
            window::Event::Focused,
            window::Event::Unfocused,
            window::Event::CloseRequested,
        ] {
            assert_eq!(
                adapter.normalize_event(Event::Window(event)).unwrap().len(),
                1
            );
        }
    }

    #[test]
    fn control_characters_in_key_text_are_not_committed_as_text() {
        let press = |key: Key, modifiers: keyboard::Modifiers, text: &str| {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers,
                text: Some(text.into()),
                repeat: false,
            })
        };
        let mut adapter = adapter();

        // Enter, Tab, Backspace, Escape and Ctrl+S all carry a control character as their text.
        for (key, modifiers, text) in [
            (Key::Named(Named::Enter), keyboard::Modifiers::empty(), "\r"),
            (Key::Named(Named::Tab), keyboard::Modifiers::empty(), "\t"),
            (
                Key::Named(Named::Backspace),
                keyboard::Modifiers::empty(),
                "\u{8}",
            ),
            (
                Key::Named(Named::Escape),
                keyboard::Modifiers::empty(),
                "\u{1b}",
            ),
            (
                Key::Character("s".into()),
                keyboard::Modifiers::CTRL,
                "\u{13}",
            ),
        ] {
            let output = adapter
                .normalize_event(press(key.clone(), modifiers, text))
                .expect("key press");
            assert_eq!(
                output.len(),
                1,
                "{key:?} {text:?}: only the key is reported"
            );
            assert!(matches!(output[0], IcedNormalizedInput::Key(_)), "{key:?}");
        }

        // Printable text still commits.
        let output = adapter
            .normalize_event(press(
                Key::Character("é".into()),
                keyboard::Modifiers::empty(),
                "é",
            ))
            .expect("key press");
        assert_eq!(output[1], IcedNormalizedInput::Text("é".to_string()));
    }

    #[test]
    fn repeated_key_presses_do_not_become_shortcuts() {
        let mut adapter = adapter();
        let press = |repeat: bool| {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                modified_key: Key::Named(Named::Enter),
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: None,
                repeat,
            })
        };

        let first = adapter.normalize_event(press(false)).expect("first press");
        let repeated = adapter
            .normalize_event(press(true))
            .expect("repeated press");

        let (IcedNormalizedInput::Key(first), IcedNormalizedInput::Key(repeated)) =
            (&first[0], &repeated[0])
        else {
            panic!("key inputs");
        };
        assert!(first.stroke.is_some());
        assert!(repeated.stroke.is_none());
        assert!(repeated.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == ratcore::action_registry::KeyAdapterDiagnosticCode::RepeatExcluded
        }));
    }

    #[test]
    fn a_touch_lift_ends_the_capture_even_when_its_target_became_disabled() {
        let mut adapter = adapter();
        let enabled = HitMap::new(vec![
            HitRegion::new("send", PointerRect::new(0, 0, 50, 50), 1),
            HitRegion::new("other", PointerRect::new(50, 0, 50, 50), 1),
        ]);
        let send_disabled = HitMap::new(vec![
            HitRegion::new("send", PointerRect::new(0, 0, 50, 50), 1).with_enabled(false),
            HitRegion::new("other", PointerRect::new(50, 0, 50, 50), 1),
        ]);
        let route = |adapter: &mut IcedInputAdapter, event: touch::Event, map: &HitMap| {
            let inputs = adapter.normalize_event(Event::Touch(event)).unwrap();
            let IcedNormalizedInput::Pointer(pointer) = &inputs[0] else {
                panic!("touch pointer");
            };
            adapter.route_pointer(pointer, map).outcome
        };
        let finger = touch::Finger(1);

        route(
            &mut adapter,
            touch::Event::FingerPressed {
                id: finger,
                position: Point::new(10.0, 10.0),
            },
            &enabled,
        );
        assert_eq!(
            adapter.captured_target().map(PointerTargetId::as_str),
            Some("send")
        );
        // The app disables the button before the finger lifts.
        route(
            &mut adapter,
            touch::Event::FingerLifted {
                id: finger,
                position: Point::new(10.0, 10.0),
            },
            &send_disabled,
        );

        assert_eq!(adapter.captured_target(), None);
        let next = route(
            &mut adapter,
            touch::Event::FingerPressed {
                id: touch::Finger(2),
                position: Point::new(60.0, 10.0),
            },
            &send_disabled,
        );
        assert!(matches!(next, PointerRouteOutcome::Routed(_)), "{next:?}");
    }

    #[test]
    fn pointer_wheel_drag_capture_disabled_and_stale_targets_use_shared_routes() {
        let mut adapter = adapter();
        let hit_map = HitMap::new(vec![
            HitRegion::new("enabled", PointerRect::new(0, 0, 50, 50), 1)
                .with_action("action.enabled"),
            HitRegion::new("disabled", PointerRect::new(50, 0, 50, 50), 1).with_enabled(false),
        ]);
        let moved = adapter
            .normalize_event(Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(10.0, 10.0),
            }))
            .unwrap();
        let IcedNormalizedInput::Pointer(moved) = &moved[0] else {
            panic!("pointer");
        };
        assert!(matches!(
            adapter.route_pointer(moved, &hit_map).outcome,
            PointerRouteOutcome::Routed(_)
        ));

        adapter
            .normalize_event(Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            )))
            .unwrap();
        let drag = adapter
            .normalize_event(Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(11.0, 11.0),
            }))
            .unwrap();
        let IcedNormalizedInput::Pointer(drag) = &drag[0] else {
            panic!("drag pointer");
        };
        let routed = adapter.route_pointer(drag, &hit_map);
        assert!(matches!(routed.outcome, PointerRouteOutcome::Routed(_)));
        assert_eq!(
            adapter.captured_target().map(PointerTargetId::as_str),
            Some("enabled")
        );

        let wheel = adapter
            .normalize_event(Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { x: 0.0, y: -2.0 },
            }))
            .unwrap();
        assert!(matches!(wheel[0], IcedNormalizedInput::Pointer(_)));

        adapter.captured_target = Some(PointerTargetId::new("stale"));
        let stale = adapter
            .normalize_event(Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(12.0, 12.0),
            }))
            .unwrap();
        let IcedNormalizedInput::Pointer(stale) = &stale[0] else {
            panic!("stale pointer");
        };
        let PointerRouteOutcome::Diagnostic(diagnostic) =
            adapter.route_pointer(stale, &hit_map).outcome
        else {
            panic!("stale diagnostic");
        };
        assert_eq!(diagnostic.code, PointerDiagnosticCode::StaleTarget);

        adapter.captured_target = None;
        adapter.buttons = PointerButtonSet::none();
        let disabled = adapter
            .normalize_event(Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(60.0, 10.0),
            }))
            .unwrap();
        let IcedNormalizedInput::Pointer(disabled) = &disabled[0] else {
            panic!("disabled pointer");
        };
        let PointerRouteOutcome::Diagnostic(diagnostic) =
            adapter.route_pointer(disabled, &hit_map).outcome
        else {
            panic!("disabled diagnostic");
        };
        assert_eq!(diagnostic.code, PointerDiagnosticCode::DisabledTarget);
    }

    #[test]
    fn unsupported_button_and_window_phase_preserve_accepted_state() {
        let mut adapter = adapter();
        adapter
            .normalize_event(Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(3.0, 4.0),
            }))
            .unwrap();
        let accepted = adapter.clone();
        let issue = adapter
            .normalize_event(Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Other(99),
            )))
            .expect_err("unsupported button");
        assert_eq!(issue.code, IcedInputIssueCode::UnsupportedButton);
        assert_eq!(adapter, accepted);
        let issue = adapter
            .normalize_event(Event::Window(window::Event::FilesHoveredLeft))
            .expect_err("unsupported event");
        assert_eq!(issue.code, IcedInputIssueCode::UnsupportedEvent);
        assert_eq!(adapter, accepted);
    }

    #[test]
    fn the_release_that_ends_a_cancelled_drag_activates_nothing() {
        let mut adapter = adapter();
        let map = HitMap::new(vec![
            HitRegion::new("a", PointerRect::new(0, 0, 50, 50), 1),
            HitRegion::new("b", PointerRect::new(50, 0, 50, 50), 1),
        ]);
        let route = |adapter: &mut IcedInputAdapter, event: mouse::Event| {
            let inputs = adapter
                .normalize_event(Event::Mouse(event))
                .expect("mouse event");
            inputs
                .iter()
                .map(|input| match input {
                    IcedNormalizedInput::Pointer(pointer) => {
                        adapter.route_pointer(pointer, &map).outcome
                    }
                    other => panic!("unexpected input {other:?}"),
                })
                .collect::<Vec<_>>()
        };

        // Press inside a, then leave the window: the gesture is cancelled.
        route(
            &mut adapter,
            mouse::Event::CursorMoved {
                position: Point::new(10.0, 10.0),
            },
        );
        route(
            &mut adapter,
            mouse::Event::ButtonPressed(mouse::Button::Left),
        );
        assert_eq!(
            adapter.captured_target().map(PointerTargetId::as_str),
            Some("a")
        );
        route(&mut adapter, mouse::Event::CursorLeft);
        route(&mut adapter, mouse::Event::CursorEntered);
        route(
            &mut adapter,
            mouse::Event::CursorMoved {
                position: Point::new(60.0, 10.0),
            },
        );

        // The release ends the cancelled gesture; it must not activate b, which was never pressed.
        let outcomes = route(
            &mut adapter,
            mouse::Event::ButtonReleased(mouse::Button::Left),
        );

        assert!(
            outcomes
                .iter()
                .all(|outcome| !matches!(outcome, PointerRouteOutcome::Routed { .. })),
            "a cancelled drag's release routed to a region: {outcomes:?}"
        );
    }
}

#[cfg(test)]
mod wheel_sign_tests {
    use super::*;
    use iced::{Point, mouse};

    fn deltas(adapter: &mut IcedInputAdapter, delta: mouse::ScrollDelta) -> Vec<(i32, i32)> {
        adapter
            .normalize_event(Event::Mouse(mouse::Event::WheelScrolled { delta }))
            .expect("wheel event")
            .into_iter()
            .map(|input| {
                let IcedNormalizedInput::Pointer(event) = input else {
                    panic!("wheel input must be a pointer event");
                };
                let wheel = event.wheel_delta.expect("wheel phase carries a delta");
                (wheel.horizontal, wheel.vertical)
            })
            .collect()
    }

    #[test]
    fn the_horizontal_wheel_sign_matches_the_terminal_bridge() {
        let mut adapter = IcedInputAdapter::new(IcedGeometryContext::logical(100.0, 80.0, 2.0));
        adapter
            .normalize_event(Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(10.0, 10.0),
            }))
            .expect("cursor");

        // winit reports a tilt to the left as +x; the terminal bridge reports ScrollLeft as -1.
        assert_eq!(
            deltas(&mut adapter, mouse::ScrollDelta::Lines { x: 1.0, y: 0.0 }),
            [(-1, 0)]
        );
        assert_eq!(
            deltas(&mut adapter, mouse::ScrollDelta::Lines { x: -1.0, y: 0.0 }),
            [(1, 0)]
        );
        // The vertical axis already agrees: up is positive in both.
        assert_eq!(
            deltas(&mut adapter, mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 }),
            [(0, 1)]
        );
    }
}
