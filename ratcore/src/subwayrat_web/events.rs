const KEY_ENTER: &str = "Enter";
const KEY_ESCAPE: &str = "Escape";
const ACTION_ACTIVATE: &str = "activate";
const ACTION_CANCEL: &str = "cancel";
const ACTION_POINTER_ROUTE: &str = "pointer.route";

/// Ratzilla key event normalized at the shell boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RatzillaKeyInput {
    /// Key label.
    pub key: String,
    /// Modifier labels.
    pub modifiers: Vec<String>,
}

impl RatzillaKeyInput {
    /// Creates a key input.
    #[must_use]
    pub fn new(key: impl Into<String>, modifiers: Vec<String>) -> Self {
        Self {
            key: key.into(),
            modifiers,
        }
    }
}

/// Ratzilla mouse input normalized at the shell boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RatzillaMouseInput {
    /// Grid x coordinate.
    pub x: i32,
    /// Grid y coordinate.
    pub y: i32,
    /// Mouse button number supplied by the shell.
    pub button: i32,
}

impl RatzillaMouseInput {
    /// Creates a mouse input.
    #[must_use]
    pub const fn new(x: i32, y: i32, button: i32) -> Self {
        Self { x, y, button }
    }
}

/// Web grid bounds for input normalization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebGridBounds {
    /// Width in terminal cells.
    pub width: i32,
    /// Height in terminal cells.
    pub height: i32,
}

impl WebGridBounds {
    /// Creates grid bounds.
    #[must_use]
    pub const fn new(width: i32, height: i32) -> Self {
        Self { width, height }
    }
}

/// Web input diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebInputDiagnosticCode {
    /// Key has no action mapping.
    UnsupportedKey,
    /// Mouse button has no action mapping.
    UnknownMouseButton,
    /// Grid coordinate is outside the terminal surface.
    OutOfBoundsCoordinate,
    /// Modifier combination is not supported by the web shell.
    UnsupportedModifierCombination,
}

/// Web input diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebInputDiagnostic {
    /// Machine-readable diagnostic code.
    pub code: WebInputDiagnosticCode,
    /// Human-readable message.
    pub message: String,
}

impl WebInputDiagnostic {
    /// Creates a diagnostic.
    #[must_use]
    pub fn new(code: WebInputDiagnosticCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Platform-neutral input adapter outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebInputOutcome {
    /// Shared action identifier when mapped.
    pub action_id: Option<String>,
    /// Diagnostic when unsupported.
    pub diagnostic: Option<WebInputDiagnostic>,
}

/// Adapts a Ratzilla key input into a platform-neutral action.
#[must_use]
pub fn adapt_ratzilla_key_input(input: &RatzillaKeyInput) -> WebInputOutcome {
    if input.modifiers.iter().any(|modifier| modifier == "Hyper") {
        return WebInputOutcome {
            action_id: None,
            diagnostic: Some(WebInputDiagnostic::new(
                WebInputDiagnosticCode::UnsupportedModifierCombination,
                "Hyper modifier is not mapped by the web shell",
            )),
        };
    }
    match input.key.as_str() {
        KEY_ENTER => WebInputOutcome {
            action_id: Some(ACTION_ACTIVATE.to_string()),
            diagnostic: None,
        },
        KEY_ESCAPE => WebInputOutcome {
            action_id: Some(ACTION_CANCEL.to_string()),
            diagnostic: None,
        },
        _ => WebInputOutcome {
            action_id: None,
            diagnostic: Some(WebInputDiagnostic::new(
                WebInputDiagnosticCode::UnsupportedKey,
                format!("unsupported web key: {}", input.key),
            )),
        },
    }
}

/// Adapts a Ratzilla mouse input into a platform-neutral pointer action.
#[must_use]
pub fn adapt_ratzilla_mouse_input(
    input: RatzillaMouseInput,
    bounds: WebGridBounds,
) -> WebInputOutcome {
    if input.x < 0 || input.y < 0 || input.x >= bounds.width || input.y >= bounds.height {
        return WebInputOutcome {
            action_id: None,
            diagnostic: Some(WebInputDiagnostic::new(
                WebInputDiagnosticCode::OutOfBoundsCoordinate,
                "mouse coordinate is outside the web terminal grid",
            )),
        };
    }
    if input.button != 0 {
        return WebInputOutcome {
            action_id: None,
            diagnostic: Some(WebInputDiagnostic::new(
                WebInputDiagnosticCode::UnknownMouseButton,
                "mouse button is not mapped by the web shell",
            )),
        };
    }
    WebInputOutcome {
        action_id: Some(ACTION_POINTER_ROUTE.to_string()),
        diagnostic: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID_WIDTH: i32 = 80;
    const GRID_HEIGHT: i32 = 24;
    const INSIDE_X: i32 = 10;
    const INSIDE_Y: i32 = 5;
    const OUTSIDE_X: i32 = 81;
    const PRIMARY_BUTTON: i32 = 0;
    const UNKNOWN_BUTTON: i32 = 7;

    #[test]
    fn key_and_mouse_adapters_map_positive_inputs() {
        let key = adapt_ratzilla_key_input(&RatzillaKeyInput::new(KEY_ENTER, Vec::new()));
        let mouse = adapt_ratzilla_mouse_input(
            RatzillaMouseInput::new(INSIDE_X, INSIDE_Y, PRIMARY_BUTTON),
            WebGridBounds::new(GRID_WIDTH, GRID_HEIGHT),
        );

        assert_eq!(key.action_id, Some(ACTION_ACTIVATE.to_string()));
        assert_eq!(mouse.action_id, Some(ACTION_POINTER_ROUTE.to_string()));
        assert!(key.diagnostic.is_none());
        assert!(mouse.diagnostic.is_none());
    }

    #[test]
    fn key_and_mouse_adapters_fail_closed_for_unsupported_inputs() {
        let unsupported_key = adapt_ratzilla_key_input(&RatzillaKeyInput::new("F25", Vec::new()));
        let unsupported_modifier =
            adapt_ratzilla_key_input(&RatzillaKeyInput::new(KEY_ENTER, vec!["Hyper".to_string()]));
        let out_of_bounds = adapt_ratzilla_mouse_input(
            RatzillaMouseInput::new(OUTSIDE_X, INSIDE_Y, PRIMARY_BUTTON),
            WebGridBounds::new(GRID_WIDTH, GRID_HEIGHT),
        );
        let unknown_button = adapt_ratzilla_mouse_input(
            RatzillaMouseInput::new(INSIDE_X, INSIDE_Y, UNKNOWN_BUTTON),
            WebGridBounds::new(GRID_WIDTH, GRID_HEIGHT),
        );

        assert!(matches!(
            unsupported_key.diagnostic,
            Some(WebInputDiagnostic {
                code: WebInputDiagnosticCode::UnsupportedKey,
                ..
            })
        ));
        assert!(matches!(
            unsupported_modifier.diagnostic,
            Some(WebInputDiagnostic {
                code: WebInputDiagnosticCode::UnsupportedModifierCombination,
                ..
            })
        ));
        assert!(matches!(
            out_of_bounds.diagnostic,
            Some(WebInputDiagnostic {
                code: WebInputDiagnosticCode::OutOfBoundsCoordinate,
                ..
            })
        ));
        assert!(matches!(
            unknown_button.diagnostic,
            Some(WebInputDiagnostic {
                code: WebInputDiagnosticCode::UnknownMouseButton,
                ..
            })
        ));
    }
}
