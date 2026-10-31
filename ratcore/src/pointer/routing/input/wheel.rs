/// Wheel delta unit after renderer normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointerWheelUnit {
    /// Logical line or row units.
    Lines,
    /// Page units.
    Pages,
    /// Pixel units.
    Pixels,
    /// Terminal cell units.
    Cells,
    /// Renderer reported a wheel unit the shared router does not understand.
    Unsupported(String),
}

/// Renderer-neutral wheel delta.
///
/// Signs count rightwards and upwards as positive, whichever renderer produced the delta:
/// a tilt to the right and a scroll up are `+1`, their opposites `-1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointerWheelDelta {
    /// Horizontal wheel delta, positive to the right.
    pub horizontal: i32,
    /// Vertical wheel delta.
    pub vertical: i32,
    /// Delta unit.
    pub unit: PointerWheelUnit,
}

impl PointerWheelDelta {
    /// Creates a wheel delta.
    #[must_use]
    pub const fn new(horizontal: i32, vertical: i32, unit: PointerWheelUnit) -> Self {
        Self {
            horizontal,
            vertical,
            unit,
        }
    }
}
