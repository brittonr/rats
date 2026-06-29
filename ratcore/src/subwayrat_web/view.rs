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

#[cfg(test)]
mod tests {
    use super::*;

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
}
