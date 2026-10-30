//! Adapters from Meteorite docking concepts to the shared `ratcore` docking core.

use std::collections::BTreeSet;

use ratcore::docking::DockAxis;
use ratcore::docking::DockIntent;
use ratcore::docking::DockLayout;
use ratcore::docking::DockOperation;
use ratcore::docking::DockRenderer;
use ratcore::docking::DockingError;
use ratcore::docking::PanelId;
use ratcore::docking::SplitRatio;
use ratcore::docking::apply_intent;

use crate::flexible_layout::SplitDirection;

/// Supported legacy docking schema version for this compatibility slice.
pub const LEGACY_DOCKING_SCHEMA_VERSION: u16 = 1;
const FALLBACK_PANEL_ID: &str = "fallback";
const DUPLICATE_PANEL_SUBJECT: &str = "panels";
const MISSING_PANEL_SUBJECT: &str = "panels";
const FOCUSED_PANEL_SUBJECT: &str = "focused_panel";
const SCHEMA_VERSION_SUBJECT: &str = "schema_version";

/// Renderer adapter producing a shared docking intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedDockAdapter {
    /// Meteorite web drag/drop or pointer adapter.
    Web,
    /// Subwayrat terminal keyboard adapter.
    Tui,
}

impl SharedDockAdapter {
    fn renderer(self) -> DockRenderer {
        match self {
            Self::Web => DockRenderer::Web,
            Self::Tui => DockRenderer::Tui,
        }
    }
}

/// Logical docking intent before renderer-specific hit-testing is considered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SharedDockIntent {
    /// Focus an existing panel.
    Focus(PanelId),
    /// Split the focused panel and insert a new panel.
    SplitFocused {
        /// New panel ID.
        panel: PanelId,
        /// Meteorite split direction.
        direction: SplitDirection,
        /// Shared split ratio.
        ratio: SplitRatio,
    },
    /// Add a tab to the focused panel.
    TabFocused {
        /// New panel ID.
        panel: PanelId,
    },
    /// Resize the root split.
    ResizeRoot(SplitRatio),
}

impl SharedDockIntent {
    fn operation(&self) -> DockOperation {
        match self {
            Self::Focus(panel) => DockOperation::Focus(panel.clone()),
            Self::SplitFocused {
                panel,
                direction,
                ratio,
            } => DockOperation::SplitFocused {
                panel: panel.clone(),
                axis: dock_axis(*direction),
                ratio: *ratio,
            },
            Self::TabFocused { panel } => DockOperation::TabFocused { panel: panel.clone() },
            Self::ResizeRoot(ratio) => DockOperation::ResizeRoot(*ratio),
        }
    }
}

/// Stable shared docking diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedDockDiagnosticCode {
    /// Operation was rejected by the shared core.
    OperationRejected,
    /// Persisted schema version is unsupported.
    UnsupportedSchemaVersion,
    /// Persisted layout references duplicate panel IDs.
    DuplicatePanel,
    /// Persisted layout is missing required panel information.
    MissingPanel,
}

/// Deterministic adapter or migration diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedDockDiagnostic {
    /// Stable diagnostic code.
    pub code: SharedDockDiagnosticCode,
    /// Subject or field that caused the diagnostic.
    pub subject: String,
    /// Human-readable diagnostic message.
    pub message: String,
}

impl SharedDockDiagnostic {
    fn new(code: SharedDockDiagnosticCode, subject: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Result of applying adapter intents or restoring a legacy layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedDockOutcome {
    /// Shared logical docking layout.
    pub layout: DockLayout,
    /// Deterministic diagnostics. Empty means the operation fully succeeded.
    pub diagnostics: Vec<SharedDockDiagnostic>,
}

/// Minimal persisted legacy layout representation used by migration tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyDockingSnapshot {
    /// Persisted schema version.
    pub schema_version: u16,
    /// Persisted panels in display order.
    pub panels: Vec<String>,
    /// Persisted focused panel.
    pub focused_panel: Option<String>,
}

/// Supported preset names for the shared-core migration inventory.
pub fn supported_preset_ids() -> Vec<&'static str> {
    vec!["default", "focus", "split", "debug"]
}

/// Applies equivalent adapter intents to the shared docking core.
pub fn apply_shared_intents(
    layout: DockLayout,
    adapter: SharedDockAdapter,
    intents: &[SharedDockIntent],
) -> SharedDockOutcome {
    let mut current = layout;
    let mut diagnostics = Vec::new();

    for intent in intents {
        let dock_intent = DockIntent::new(adapter.renderer(), intent.operation());
        match apply_intent(current.clone(), dock_intent) {
            Ok(next) => current = next,
            Err(error) => diagnostics.push(operation_diagnostic(error)),
        }
    }

    SharedDockOutcome {
        layout: current,
        diagnostics,
    }
}

/// Restores a supported legacy layout into the shared docking core or falls back safely.
pub fn restore_legacy_snapshot(snapshot: &LegacyDockingSnapshot, fallback_panel: &str) -> SharedDockOutcome {
    let fallback = fallback_layout(fallback_panel);
    let mut diagnostics = Vec::new();

    if snapshot.schema_version != LEGACY_DOCKING_SCHEMA_VERSION {
        diagnostics.push(SharedDockDiagnostic::new(
            SharedDockDiagnosticCode::UnsupportedSchemaVersion,
            SCHEMA_VERSION_SUBJECT,
            "legacy docking schema version is unsupported",
        ));
        return SharedDockOutcome {
            layout: fallback,
            diagnostics,
        };
    }

    if snapshot.panels.is_empty() {
        diagnostics.push(SharedDockDiagnostic::new(
            SharedDockDiagnosticCode::MissingPanel,
            MISSING_PANEL_SUBJECT,
            "legacy docking snapshot has no panels",
        ));
        return SharedDockOutcome {
            layout: fallback,
            diagnostics,
        };
    }

    if snapshot.panels.iter().any(String::is_empty) {
        diagnostics.push(SharedDockDiagnostic::new(
            SharedDockDiagnosticCode::MissingPanel,
            MISSING_PANEL_SUBJECT,
            "legacy docking snapshot contains an empty panel ID",
        ));
        return SharedDockOutcome {
            layout: fallback,
            diagnostics,
        };
    }

    if has_duplicate_panels(&snapshot.panels) {
        diagnostics.push(SharedDockDiagnostic::new(
            SharedDockDiagnosticCode::DuplicatePanel,
            DUPLICATE_PANEL_SUBJECT,
            "legacy docking snapshot contains duplicate panel IDs",
        ));
        return SharedDockOutcome {
            layout: fallback,
            diagnostics,
        };
    }

    let Some(root_panel) = snapshot.panels.first().map(PanelId::new) else {
        return SharedDockOutcome {
            layout: fallback,
            diagnostics,
        };
    };
    let mut layout = DockLayout::new(root_panel);
    for panel in snapshot.panels.iter().skip(1) {
        let panel_id = PanelId::new(panel);
        let Ok(next) = layout.clone().tab_focused(panel_id) else {
            diagnostics.push(SharedDockDiagnostic::new(
                SharedDockDiagnosticCode::OperationRejected,
                panel.clone(),
                "shared core rejected legacy panel tab migration",
            ));
            return SharedDockOutcome {
                layout: fallback,
                diagnostics,
            };
        };
        layout = next;
    }

    if let Some(focus) = &snapshot.focused_panel {
        let focus_id = PanelId::new(focus);
        let Ok(next) = layout.clone().focus_panel(&focus_id) else {
            diagnostics.push(SharedDockDiagnostic::new(
                SharedDockDiagnosticCode::MissingPanel,
                FOCUSED_PANEL_SUBJECT,
                "legacy docking focused panel is missing from panel list",
            ));
            return SharedDockOutcome {
                layout: fallback,
                diagnostics,
            };
        };
        layout = next;
    }

    SharedDockOutcome { layout, diagnostics }
}

fn dock_axis(direction: SplitDirection) -> DockAxis {
    match direction {
        SplitDirection::Horizontal => DockAxis::Horizontal,
        SplitDirection::Vertical => DockAxis::Vertical,
    }
}

fn operation_diagnostic(error: DockingError) -> SharedDockDiagnostic {
    SharedDockDiagnostic::new(
        SharedDockDiagnosticCode::OperationRejected,
        format!("{error:?}"),
        "shared docking core rejected adapter intent",
    )
}

fn fallback_layout(fallback_panel: &str) -> DockLayout {
    if fallback_panel.is_empty() {
        DockLayout::new(PanelId::new(FALLBACK_PANEL_ID))
    } else {
        DockLayout::new(PanelId::new(fallback_panel))
    }
}

fn has_duplicate_panels(panels: &[String]) -> bool {
    let unique = panels.iter().collect::<BTreeSet<_>>();
    unique.len() != panels.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT_PANEL: &str = "editor";
    const SIDEBAR_PANEL: &str = "sidebar";
    const TERMINAL_PANEL: &str = "terminal";
    const MISSING_PANEL: &str = "missing";
    const UNSUPPORTED_SCHEMA_VERSION: u16 = 99;
    const HALF_NUMERATOR: u16 = 1;
    const HALF_DENOMINATOR: u16 = 2;
    const THIRD_NUMERATOR: u16 = 1;
    const THIRD_DENOMINATOR: u16 = 3;
    const SUPPORTED_PRESET_COUNT: usize = 4;

    #[test]
    fn web_and_tui_adapters_apply_equivalent_shared_intents() {
        let intents = vec![
            SharedDockIntent::SplitFocused {
                panel: PanelId::new(SIDEBAR_PANEL),
                direction: SplitDirection::Horizontal,
                ratio: half(),
            },
            SharedDockIntent::TabFocused {
                panel: PanelId::new(TERMINAL_PANEL),
            },
            SharedDockIntent::Focus(PanelId::new(ROOT_PANEL)),
            SharedDockIntent::ResizeRoot(third()),
        ];

        let web = apply_shared_intents(DockLayout::new(ROOT_PANEL), SharedDockAdapter::Web, &intents);
        let tui = apply_shared_intents(DockLayout::new(ROOT_PANEL), SharedDockAdapter::Tui, &intents);

        assert_eq!(web.diagnostics, Vec::new());
        assert_eq!(tui.diagnostics, Vec::new());
        assert_eq!(web.layout.root, tui.layout.root);
        assert_eq!(web.layout.focus, tui.layout.focus);
    }

    #[test]
    fn rejected_adapter_intent_reports_diagnostic_and_keeps_layout() {
        let layout = DockLayout::new(ROOT_PANEL);
        let outcome = apply_shared_intents(
            layout.clone(),
            SharedDockAdapter::Web,
            &[SharedDockIntent::Focus(PanelId::new(MISSING_PANEL))],
        );

        assert_eq!(outcome.layout, layout);
        assert_eq!(outcome.diagnostics.len(), 1);
        assert_eq!(outcome.diagnostics[0].code, SharedDockDiagnosticCode::OperationRejected);
    }

    #[test]
    fn supported_legacy_snapshot_restores_as_shared_tabs() {
        let snapshot = LegacyDockingSnapshot {
            schema_version: LEGACY_DOCKING_SCHEMA_VERSION,
            panels: vec![ROOT_PANEL.to_string(), TERMINAL_PANEL.to_string()],
            focused_panel: Some(TERMINAL_PANEL.to_string()),
        };

        let outcome = restore_legacy_snapshot(&snapshot, ROOT_PANEL);

        assert_eq!(outcome.diagnostics, Vec::new());
        assert_eq!(outcome.layout.focus.as_ref().map(PanelId::as_str), Some(TERMINAL_PANEL));
        assert_eq!(outcome.layout.panel_ids(), vec![ROOT_PANEL.to_string(), TERMINAL_PANEL.to_string()]);
    }

    #[test]
    fn restored_tab_group_can_split_through_web_and_tui_intents() {
        let restored = restore_legacy_snapshot(
            &LegacyDockingSnapshot {
                schema_version: LEGACY_DOCKING_SCHEMA_VERSION,
                panels: vec![ROOT_PANEL.to_string(), TERMINAL_PANEL.to_string()],
                focused_panel: Some(TERMINAL_PANEL.to_string()),
            },
            ROOT_PANEL,
        );
        assert!(restored.diagnostics.is_empty());
        let split = [SharedDockIntent::SplitFocused {
            panel: PanelId::new(SIDEBAR_PANEL),
            direction: SplitDirection::Horizontal,
            ratio: half(),
        }];
        let web = apply_shared_intents(restored.layout.clone(), SharedDockAdapter::Web, &split);
        let tui = apply_shared_intents(restored.layout, SharedDockAdapter::Tui, &split);
        assert!(web.diagnostics.is_empty());
        assert!(tui.diagnostics.is_empty());
        assert_eq!(web.layout, tui.layout);
        assert_eq!(
            web.layout.panel_ids(),
            vec![
                PanelId::new(ROOT_PANEL),
                PanelId::new(SIDEBAR_PANEL),
                PanelId::new(TERMINAL_PANEL)
            ]
        );
        let focused = apply_shared_intents(
            web.layout,
            SharedDockAdapter::Web,
            &[SharedDockIntent::Focus(PanelId::new(ROOT_PANEL))],
        );
        assert!(focused.diagnostics.is_empty());
        let regions = focused.layout.project_regions(ratcore::docking::DockRect::new(0, 0, 120, 40));
        assert!(regions.contains_key(ROOT_PANEL));
        assert!(regions.contains_key(SIDEBAR_PANEL));
        assert!(!regions.contains_key(TERMINAL_PANEL));
    }

    #[test]
    fn unsupported_legacy_schema_falls_back_with_diagnostic() {
        let snapshot = LegacyDockingSnapshot {
            schema_version: UNSUPPORTED_SCHEMA_VERSION,
            panels: vec![ROOT_PANEL.to_string()],
            focused_panel: Some(ROOT_PANEL.to_string()),
        };

        let outcome = restore_legacy_snapshot(&snapshot, ROOT_PANEL);

        assert_eq!(outcome.layout, DockLayout::new(ROOT_PANEL));
        assert_eq!(outcome.diagnostics[0].code, SharedDockDiagnosticCode::UnsupportedSchemaVersion);
    }

    #[test]
    fn duplicate_legacy_panels_fall_back_with_diagnostic() {
        let snapshot = LegacyDockingSnapshot {
            schema_version: LEGACY_DOCKING_SCHEMA_VERSION,
            panels: vec![ROOT_PANEL.to_string(), ROOT_PANEL.to_string()],
            focused_panel: Some(ROOT_PANEL.to_string()),
        };

        let outcome = restore_legacy_snapshot(&snapshot, ROOT_PANEL);

        assert_eq!(outcome.layout, DockLayout::new(ROOT_PANEL));
        assert_eq!(outcome.diagnostics[0].code, SharedDockDiagnosticCode::DuplicatePanel);
    }

    #[test]
    fn empty_legacy_root_or_tab_falls_back_with_missing_panel_diagnostic() {
        for panels in [
            vec![String::new(), TERMINAL_PANEL.to_string()],
            vec![ROOT_PANEL.to_string(), String::new()],
        ] {
            let snapshot = LegacyDockingSnapshot {
                schema_version: LEGACY_DOCKING_SCHEMA_VERSION,
                panels,
                focused_panel: None,
            };
            let outcome = restore_legacy_snapshot(&snapshot, ROOT_PANEL);
            assert_eq!(outcome.layout, DockLayout::new(ROOT_PANEL));
            assert_eq!(outcome.diagnostics.len(), 1);
            assert_eq!(outcome.diagnostics[0].code, SharedDockDiagnosticCode::MissingPanel);
            assert_eq!(outcome.diagnostics[0].subject, "panels");
        }
    }

    #[test]
    fn missing_legacy_focus_falls_back_with_diagnostic() {
        let snapshot = LegacyDockingSnapshot {
            schema_version: LEGACY_DOCKING_SCHEMA_VERSION,
            panels: vec![ROOT_PANEL.to_string()],
            focused_panel: Some(MISSING_PANEL.to_string()),
        };

        let outcome = restore_legacy_snapshot(&snapshot, ROOT_PANEL);

        assert_eq!(outcome.layout, DockLayout::new(ROOT_PANEL));
        assert_eq!(outcome.diagnostics[0].code, SharedDockDiagnosticCode::MissingPanel);
    }

    #[test]
    fn preset_inventory_names_supported_migration_cases() {
        let presets = supported_preset_ids();

        assert_eq!(presets.len(), SUPPORTED_PRESET_COUNT);
        assert!(presets.contains(&"default"));
        assert!(presets.contains(&"focus"));
        assert!(presets.contains(&"split"));
        assert!(presets.contains(&"debug"));
    }

    fn half() -> SplitRatio {
        SplitRatio::new(HALF_NUMERATOR, HALF_DENOMINATOR).unwrap()
    }

    fn third() -> SplitRatio {
        SplitRatio::new(THIRD_NUMERATOR, THIRD_DENOMINATOR).unwrap()
    }
}
