//! Subwayrat web-renderer evidence and input adapter core.
//!
//! The actual browser shell owns Ratzilla, Trunk assets, DOM registration, and
//! render loops. This pure module records backend-neutral build evidence,
//! describes the Ratzilla shell contract, and normalizes web input into shared
//! action outcomes without depending on crossterm or browser APIs.

const KEY_ENTER: &str = "Enter";
const KEY_ESCAPE: &str = "Escape";
const ACTION_ACTIVATE: &str = "activate";
const ACTION_CANCEL: &str = "cancel";
const ACTION_POINTER_ROUTE: &str = "pointer.route";
const HASH_SEPARATOR: &str = "|";

/// Web-renderer check kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebRendererCheckKind {
    /// Pure/shared wasm support.
    CoreWasm,
    /// Reusable Subwayrat widget wasm support.
    WidgetWasm,
    /// Native crossterm shell support.
    NativeShowcase,
    /// Ratzilla web showcase typecheck support.
    WebShowcase,
    /// Linked Ratzilla wasm artifact support.
    WebShowcaseLink,
    /// Browser bundle asset support.
    BrowserBundle,
}

/// Check status for web-renderer evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebRendererCheckStatus {
    /// Check passed.
    Passed,
    /// Check failed.
    Failed,
    /// Path is intentionally unsupported.
    Unsupported,
}

/// Focused validation evidence row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebRendererCheck {
    /// Check kind.
    pub kind: WebRendererCheckKind,
    /// Package or fixture identifier.
    pub package: String,
    /// Exact command or smoke label.
    pub command: String,
    /// Check status.
    pub status: WebRendererCheckStatus,
    /// Blocker or unsupported reason.
    pub blocker: Option<String>,
}

impl WebRendererCheck {
    /// Creates a validation evidence row.
    #[must_use]
    pub fn new(
        kind: WebRendererCheckKind,
        package: impl Into<String>,
        command: impl Into<String>,
        status: WebRendererCheckStatus,
    ) -> Self {
        Self {
            kind,
            package: package.into(),
            command: command.into(),
            status,
            blocker: None,
        }
    }

    /// Adds blocker or unsupported reason text.
    #[must_use]
    pub fn with_blocker(mut self, blocker: impl Into<String>) -> Self {
        self.blocker = Some(blocker.into());
        self
    }
}

/// Subwayrat web renderer evidence bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubwayratWebRendererEvidence {
    /// Focused checks.
    pub checks: Vec<WebRendererCheck>,
    /// Rendered widget or fixture identifiers.
    pub rendered_widget_ids: Vec<String>,
    /// Native-only examples or paths that remain unsupported in the browser.
    pub unsupported_native_paths: Vec<String>,
    /// Deterministic BLAKE3 evidence hash.
    pub evidence_hash: String,
}

/// Browser backend used by the web showcase shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebBackend {
    /// Ratzilla ratatui web backend.
    Ratzilla,
}

/// Declarative Ratzilla web showcase shell descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebShowcaseShellDescriptor {
    /// Backend.
    pub backend: WebBackend,
    /// Rendered widget identifiers.
    pub widget_ids: Vec<String>,
    /// Browser asset entry point.
    pub asset_entrypoint: String,
    /// Whether crossterm terminal lifecycle is required.
    pub requires_crossterm: bool,
}

/// Backend-neutral crate profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendNeutralWidgetProfile {
    /// Crate name.
    pub crate_name: String,
    /// Whether library dependencies enable ratatui default backend features.
    pub ratatui_default_features_enabled: bool,
    /// Whether the native shell explicitly opts into crossterm.
    pub native_shell_opts_into_crossterm: bool,
}

/// Backend-neutral profile diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendNeutralDiagnostic {
    /// Crate name.
    pub crate_name: String,
    /// Human-readable diagnostic.
    pub message: String,
}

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

/// Builds deterministic web-renderer evidence and hashes it with BLAKE3.
#[must_use]
pub fn build_subwayrat_web_renderer_evidence(
    mut checks: Vec<WebRendererCheck>,
    mut rendered_widget_ids: Vec<String>,
    mut unsupported_native_paths: Vec<String>,
) -> SubwayratWebRendererEvidence {
    checks.sort_by(|left, right| {
        left.package
            .cmp(&right.package)
            .then(left.command.cmp(&right.command))
    });
    rendered_widget_ids.sort();
    unsupported_native_paths.sort();
    let evidence_hash = hash_evidence(&checks, &rendered_widget_ids, &unsupported_native_paths);
    SubwayratWebRendererEvidence {
        checks,
        rendered_widget_ids,
        unsupported_native_paths,
        evidence_hash,
    }
}

/// Creates a Ratzilla web showcase shell descriptor.
#[must_use]
pub fn build_ratzilla_web_showcase_shell(
    widget_ids: Vec<String>,
    asset_entrypoint: impl Into<String>,
) -> WebShowcaseShellDescriptor {
    WebShowcaseShellDescriptor {
        backend: WebBackend::Ratzilla,
        widget_ids,
        asset_entrypoint: asset_entrypoint.into(),
        requires_crossterm: false,
    }
}

/// Classifies whether a reusable widget crate stays backend-neutral.
#[must_use]
pub fn classify_backend_neutral_widget(
    profile: &BackendNeutralWidgetProfile,
) -> Vec<BackendNeutralDiagnostic> {
    let mut diagnostics = Vec::new();
    if profile.ratatui_default_features_enabled {
        diagnostics.push(BackendNeutralDiagnostic {
            crate_name: profile.crate_name.clone(),
            message: "library crate enables ratatui default backend features".to_string(),
        });
    }
    if !profile.native_shell_opts_into_crossterm {
        diagnostics.push(BackendNeutralDiagnostic {
            crate_name: profile.crate_name.clone(),
            message: "native shell does not explicitly opt into crossterm".to_string(),
        });
    }
    diagnostics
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

fn hash_evidence(
    checks: &[WebRendererCheck],
    widget_ids: &[String],
    unsupported_paths: &[String],
) -> String {
    let mut material = String::new();
    for check in checks {
        material.push_str(&format!(
            "{:?}{HASH_SEPARATOR}{}{HASH_SEPARATOR}{}{HASH_SEPARATOR}{:?}{HASH_SEPARATOR}{:?}\n",
            check.kind, check.package, check.command, check.status, check.blocker
        ));
    }
    for widget_id in widget_ids {
        material.push_str(widget_id);
        material.push('\n');
    }
    for unsupported_path in unsupported_paths {
        material.push_str(unsupported_path);
        material.push('\n');
    }
    blake3::hash(material.as_bytes()).to_hex().to_string()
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
    fn evidence_distinguishes_baseline_web_and_unsupported_paths() {
        let evidence = build_subwayrat_web_renderer_evidence(
            vec![
                WebRendererCheck::new(
                    WebRendererCheckKind::CoreWasm,
                    "ratcore",
                    "cargo check --target wasm32-unknown-unknown -p ratcore",
                    WebRendererCheckStatus::Passed,
                ),
                WebRendererCheck::new(
                    WebRendererCheckKind::WidgetWasm,
                    "rat-widgets",
                    "cargo check --target wasm32-unknown-unknown -p rat-widgets",
                    WebRendererCheckStatus::Failed,
                )
                .with_blocker("crossterm backend selected by default features"),
            ],
            vec!["spinner.basic".to_string(), "tree.basic".to_string()],
            vec!["native.raw-mode".to_string()],
        );

        assert!(
            evidence
                .checks
                .iter()
                .any(|check| check.status == WebRendererCheckStatus::Failed)
        );
        assert_eq!(evidence.rendered_widget_ids[0], "spinner.basic");
        assert!(!evidence.evidence_hash.is_empty());
    }

    #[test]
    fn ratzilla_shell_descriptor_is_browser_shell_only() {
        let shell =
            build_ratzilla_web_showcase_shell(vec!["spinner.basic".to_string()], "index.html");

        assert_eq!(shell.backend, WebBackend::Ratzilla);
        assert!(!shell.requires_crossterm);
    }

    #[test]
    fn backend_neutral_profile_reports_library_and_shell_gaps() {
        let diagnostics = classify_backend_neutral_widget(&BackendNeutralWidgetProfile {
            crate_name: "rat-widgets".to_string(),
            ratatui_default_features_enabled: true,
            native_shell_opts_into_crossterm: false,
        });

        assert_eq!(diagnostics.len(), 2);
    }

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
