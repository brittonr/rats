//! Closed mounted-runtime evidence contract for the tabs reference family.
//!
//! This module describes finite tabs objectives and normalized outcomes. It is
//! not a renderer driver, component inspector, query language, or process
//! owner. Browser and PTY acquisition stays in renderer-local evidence tools.

use super::{TabId, TabsActivationPolicy, TabsOrientation};

/// Freya revision reviewed for the mount/deliver/settle/observe testing pattern.
pub const MOUNTED_TABS_FREYA_REVISION: &str = "e4d1b0df75db17206717fc697652c134fff59365";
/// Exact reviewed source surface. No source or tests were copied.
pub const MOUNTED_TABS_FREYA_SURFACE: &str = "crates/freya-testing/src/lib.rs";
/// Version of the closed mounted-tabs scenario manifest.
pub const MOUNTED_TABS_SCENARIO_VERSION: u16 = 1;
const MAX_SCENARIOS: usize = 16;
const MAX_OBJECTIVES: usize = 24;
const MAX_TRANSITIONS: usize = 64;
const MAX_DIAGNOSTICS: usize = 16;
const MAX_TEXT_BYTES: usize = 128;

/// One closed mounted interaction objective.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MountedTabsObjective {
    /// The renderer mounted the production component.
    Mount,
    /// Roving focus entered the tab list.
    FocusEntry,
    /// Focus moved to the next eligible trigger.
    MoveNext,
    /// Focus moved to the previous eligible trigger.
    MovePrevious,
    /// Focus moved to the first eligible trigger.
    MoveFirst,
    /// Focus moved to the last eligible trigger.
    MoveLast,
    /// The focused trigger was activated.
    ActivateFocused,
    /// A primary pointer focused and proposed one stable trigger.
    PointerActivate,
    /// Unsupported physical input preserved accepted state.
    RejectUnsupported,
    /// A stale target preserved accepted state.
    RejectStale,
    /// Catalog replacement repaired identities through the reducer.
    ReplaceCatalog,
    /// The renderer lost focus without inventing selection.
    FocusLoss,
    /// The component was remounted from accepted caller state.
    Remount,
    /// Renderer resources and event routes were cleaned up.
    Cleanup,
}

/// One finite scenario row consumed by renderer-local drivers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountedTabsScenario {
    /// Stable repository-owned scenario identity.
    pub id: &'static str,
    /// Accepted tab orientation.
    pub orientation: TabsOrientation,
    /// Accepted caller-controlled activation policy.
    pub activation: TabsActivationPolicy,
    /// Ordered closed objectives.
    pub objectives: &'static [MountedTabsObjective],
}

const MANUAL: &[MountedTabsObjective] = &[
    MountedTabsObjective::Mount,
    MountedTabsObjective::FocusEntry,
    MountedTabsObjective::MoveNext,
    MountedTabsObjective::ActivateFocused,
    MountedTabsObjective::Cleanup,
];
const AUTOMATIC: &[MountedTabsObjective] = &[
    MountedTabsObjective::Mount,
    MountedTabsObjective::FocusEntry,
    MountedTabsObjective::MoveNext,
    MountedTabsObjective::Cleanup,
];
const VERTICAL: &[MountedTabsObjective] = &[
    MountedTabsObjective::Mount,
    MountedTabsObjective::FocusEntry,
    MountedTabsObjective::MoveNext,
    MountedTabsObjective::MoveLast,
    MountedTabsObjective::MoveFirst,
    MountedTabsObjective::Cleanup,
];
const POINTER: &[MountedTabsObjective] = &[
    MountedTabsObjective::Mount,
    MountedTabsObjective::PointerActivate,
    MountedTabsObjective::Cleanup,
];
const FOCUS: &[MountedTabsObjective] = &[
    MountedTabsObjective::Mount,
    MountedTabsObjective::FocusEntry,
    MountedTabsObjective::FocusLoss,
    MountedTabsObjective::Cleanup,
];
const REJECTED: &[MountedTabsObjective] = &[
    MountedTabsObjective::Mount,
    MountedTabsObjective::RejectUnsupported,
    MountedTabsObjective::RejectStale,
    MountedTabsObjective::Cleanup,
];
const REPAIR: &[MountedTabsObjective] = &[
    MountedTabsObjective::Mount,
    MountedTabsObjective::ReplaceCatalog,
    MountedTabsObjective::Remount,
    MountedTabsObjective::Cleanup,
];
const TEARDOWN: &[MountedTabsObjective] = &[
    MountedTabsObjective::Mount,
    MountedTabsObjective::FocusEntry,
    MountedTabsObjective::Cleanup,
];

const SCENARIOS: [MountedTabsScenario; 8] = [
    MountedTabsScenario {
        id: "tabs.horizontal-manual.v1",
        orientation: TabsOrientation::Horizontal,
        activation: TabsActivationPolicy::Manual,
        objectives: MANUAL,
    },
    MountedTabsScenario {
        id: "tabs.horizontal-automatic.v1",
        orientation: TabsOrientation::Horizontal,
        activation: TabsActivationPolicy::Automatic,
        objectives: AUTOMATIC,
    },
    MountedTabsScenario {
        id: "tabs.vertical-navigation.v1",
        orientation: TabsOrientation::Vertical,
        activation: TabsActivationPolicy::Manual,
        objectives: VERTICAL,
    },
    MountedTabsScenario {
        id: "tabs.pointer-order.v1",
        orientation: TabsOrientation::Horizontal,
        activation: TabsActivationPolicy::Manual,
        objectives: POINTER,
    },
    MountedTabsScenario {
        id: "tabs.focus-lifecycle.v1",
        orientation: TabsOrientation::Horizontal,
        activation: TabsActivationPolicy::Manual,
        objectives: FOCUS,
    },
    MountedTabsScenario {
        id: "tabs.rejected-input.v1",
        orientation: TabsOrientation::Horizontal,
        activation: TabsActivationPolicy::Manual,
        objectives: REJECTED,
    },
    MountedTabsScenario {
        id: "tabs.catalog-remount.v1",
        orientation: TabsOrientation::Horizontal,
        activation: TabsActivationPolicy::Automatic,
        objectives: REPAIR,
    },
    MountedTabsScenario {
        id: "tabs.teardown.v1",
        orientation: TabsOrientation::Horizontal,
        activation: TabsActivationPolicy::Manual,
        objectives: TEARDOWN,
    },
];

/// Returns the closed version-one scenario manifest.
#[must_use]
pub const fn mounted_tabs_scenarios() -> &'static [MountedTabsScenario] {
    &SCENARIOS
}

/// Stable manifest validation issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MountedTabsScenarioIssue {
    /// Too many scenarios or objectives were supplied.
    CapacityExceeded,
    /// A scenario identity is malformed or duplicated.
    InvalidIdentity,
    /// Mount is absent or not the first objective.
    MountMissing,
    /// Cleanup is absent or not the final objective.
    CleanupMissing,
    /// The scenario combines an impossible orientation/objective pair.
    ImpossibleObjective,
}

/// Validates a finite mounted-tabs manifest before a renderer launches.
#[must_use]
pub fn validate_mounted_tabs_scenarios(
    scenarios: &[MountedTabsScenario],
) -> Vec<MountedTabsScenarioIssue> {
    if scenarios.is_empty() || scenarios.len() > MAX_SCENARIOS {
        return vec![MountedTabsScenarioIssue::CapacityExceeded];
    }
    let mut issues = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    for scenario in scenarios {
        if !valid_identity(scenario.id) || !ids.insert(scenario.id) {
            issues.push(MountedTabsScenarioIssue::InvalidIdentity);
        }
        if scenario.objectives.is_empty() || scenario.objectives.len() > MAX_OBJECTIVES {
            issues.push(MountedTabsScenarioIssue::CapacityExceeded);
            continue;
        }
        if scenario.objectives.first() != Some(&MountedTabsObjective::Mount) {
            issues.push(MountedTabsScenarioIssue::MountMissing);
        }
        if scenario.objectives.last() != Some(&MountedTabsObjective::Cleanup) {
            issues.push(MountedTabsScenarioIssue::CleanupMissing);
        }
        let has_horizontal_only = scenario.objectives.iter().any(|objective| {
            matches!(objective, MountedTabsObjective::MovePrevious)
                && scenario.id.contains("vertical")
        });
        if has_horizontal_only {
            issues.push(MountedTabsScenarioIssue::ImpossibleObjective);
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

/// Exact renderer target represented by one receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountedTabsTarget {
    /// Dioxus web in the pinned Chromium package.
    MeteoriteChromium,
    /// Subwayrat through a Linux pseudo-terminal and Crossterm/Ratatui.
    SubwayratLinuxPty,
}

impl MountedTabsTarget {
    const fn as_str(self) -> &'static str {
        match self {
            Self::MeteoriteChromium => "meteorite.chromium-linux",
            Self::SubwayratLinuxPty => "subwayrat.linux-pty",
        }
    }
}

/// Exact event-delivery evidence class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountedTabsDelivery {
    /// Chromium DevTools Protocol delivered browser events.
    BrowserAutomation,
    /// Concrete terminal bytes became Crossterm events in a real PTY.
    CrosstermPty,
}

impl MountedTabsDelivery {
    const fn as_str(self) -> &'static str {
        match self {
            Self::BrowserAutomation => "browser-automation",
            Self::CrosstermPty => "crossterm-pty",
        }
    }
}

/// Renderer-local focus observation recorded by a mounted driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountedTabsFocusObservation {
    /// `document.activeElement` correlated through a fixture semantic ID.
    DomActiveElement,
    /// The accepted focused trigger was painted in a PTY Ratatui frame.
    RatatuiFocusedFrame,
}

impl MountedTabsFocusObservation {
    const fn as_str(self) -> &'static str {
        match self {
            Self::DomActiveElement => "dom-active-element",
            Self::RatatuiFocusedFrame => "ratatui-focused-frame",
        }
    }
}

/// Closed transition classes retained in normalized evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountedTabsTransitionClass {
    /// Reducer changed roving focus.
    FocusChanged,
    /// Reducer proposed caller-controlled selection.
    SelectionProposed,
    /// Caller committed the production proposal.
    SelectionCommitted,
    /// Invalid input was rejected without mutation.
    Rejected,
    /// Renderer emitted an accepted frame marker.
    FrameRendered,
    /// Renderer cleanup completed.
    Cleaned,
}

impl MountedTabsTransitionClass {
    const fn as_str(self) -> &'static str {
        match self {
            Self::FocusChanged => "focus-changed",
            Self::SelectionProposed => "selection-proposed",
            Self::SelectionCommitted => "selection-committed",
            Self::Rejected => "rejected",
            Self::FrameRendered => "frame-rendered",
            Self::Cleaned => "cleaned",
        }
    }
}

/// Bounded normalized mounted-runtime receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountedTabsReceipt {
    /// Stable scenario identity.
    pub scenario_id: String,
    /// Exact renderer target.
    pub target: MountedTabsTarget,
    /// Physical event-delivery class.
    pub delivery: MountedTabsDelivery,
    /// Initial accepted generation.
    pub initial_generation: u64,
    /// Final accepted generation.
    pub final_generation: u64,
    /// Caller-accepted selected trigger.
    pub selected: TabId,
    /// Reducer-accepted focused trigger.
    pub focused: TabId,
    /// Ordered closed transition classes.
    pub transitions: Vec<MountedTabsTransitionClass>,
    /// Canonical shared semantic hash.
    pub semantic_hash: String,
    /// Renderer-local focus observation.
    pub focus_observation: MountedTabsFocusObservation,
    /// Stable content-free diagnostics.
    pub diagnostics: Vec<String>,
    /// Whether explicit cleanup completed.
    pub cleanup_complete: bool,
    /// BLAKE3 hash of the canonical body.
    pub body_hash: String,
}

/// Stable receipt admission issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountedTabsReceiptIssue {
    /// The scenario is unknown or malformed.
    UnknownScenario,
    /// A generation, identity, transition, diagnostic, or hash bound failed.
    InvalidField,
    /// Target and event delivery are incompatible.
    WrongDelivery,
    /// Required cleanup evidence is absent.
    CleanupMissing,
}

impl MountedTabsReceipt {
    /// Admits and hashes one normalized receipt.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        scenario_id: impl Into<String>,
        target: MountedTabsTarget,
        delivery: MountedTabsDelivery,
        initial_generation: u64,
        final_generation: u64,
        selected: TabId,
        focused: TabId,
        transitions: Vec<MountedTabsTransitionClass>,
        semantic_hash: impl Into<String>,
        focus_observation: MountedTabsFocusObservation,
        diagnostics: Vec<String>,
        cleanup_complete: bool,
    ) -> Result<Self, MountedTabsReceiptIssue> {
        let scenario_id = scenario_id.into();
        let semantic_hash = semantic_hash.into();
        if !SCENARIOS.iter().any(|scenario| scenario.id == scenario_id) {
            return Err(MountedTabsReceiptIssue::UnknownScenario);
        }
        if initial_generation == 0
            || final_generation < initial_generation
            || transitions.is_empty()
            || transitions.len() > MAX_TRANSITIONS
            || diagnostics.len() > MAX_DIAGNOSTICS
            || !is_hash(&semantic_hash)
            || !valid_identity(selected.as_str())
            || !valid_identity(focused.as_str())
            || diagnostics.iter().any(|value| !valid_diagnostic(value))
        {
            return Err(MountedTabsReceiptIssue::InvalidField);
        }
        if !matches!(
            (target, delivery, focus_observation),
            (
                MountedTabsTarget::MeteoriteChromium,
                MountedTabsDelivery::BrowserAutomation,
                MountedTabsFocusObservation::DomActiveElement
            ) | (
                MountedTabsTarget::SubwayratLinuxPty,
                MountedTabsDelivery::CrosstermPty,
                MountedTabsFocusObservation::RatatuiFocusedFrame
            )
        ) {
            return Err(MountedTabsReceiptIssue::WrongDelivery);
        }
        if !cleanup_complete || transitions.last() != Some(&MountedTabsTransitionClass::Cleaned) {
            return Err(MountedTabsReceiptIssue::CleanupMissing);
        }
        let mut receipt = Self {
            scenario_id,
            target,
            delivery,
            initial_generation,
            final_generation,
            selected,
            focused,
            transitions,
            semantic_hash,
            focus_observation,
            diagnostics,
            cleanup_complete,
            body_hash: String::new(),
        };
        receipt.body_hash = blake3::hash(receipt.canonical_body().as_bytes())
            .to_hex()
            .to_string();
        Ok(receipt)
    }

    /// Renders bounded deterministic evidence without paths, timestamps, or raw events.
    #[must_use]
    pub fn render(&self) -> String {
        format!("{}body_hash={}\n", self.canonical_body(), self.body_hash)
    }

    fn canonical_body(&self) -> String {
        let transitions = self
            .transitions
            .iter()
            .map(|value| value.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let diagnostics = self.diagnostics.join(",");
        format!(
            "schema=rats.mounted-tabs.v1\nscenario={}\ntarget={}\nadapter={}\ndelivery={}\ninitial_generation={}\nfinal_generation={}\nselected={}\nfocused={}\ntransitions={}\nsemantic_hash={}\nfocus_observation={}\ndiagnostics={}\ncleanup={}\n",
            self.scenario_id,
            self.target.as_str(),
            match self.target {
                MountedTabsTarget::MeteoriteChromium => "meteorite-tabs-adapter.v1",
                MountedTabsTarget::SubwayratLinuxPty => "subway-tabs-adapter.v1",
            },
            self.delivery.as_str(),
            self.initial_generation,
            self.final_generation,
            self.selected.as_str(),
            self.focused.as_str(),
            transitions,
            self.semantic_hash,
            self.focus_observation.as_str(),
            diagnostics,
            if self.cleanup_complete {
                "pass"
            } else {
                "fail"
            },
        )
    }
}

fn valid_identity(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_TEXT_BYTES
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'-' | b'_')
        })
}

fn valid_diagnostic(value: &str) -> bool {
    value == "none" || valid_identity(value)
}

fn is_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn receipt() -> MountedTabsReceipt {
        MountedTabsReceipt::new(
            "tabs.horizontal-manual.v1",
            MountedTabsTarget::MeteoriteChromium,
            MountedTabsDelivery::BrowserAutomation,
            1,
            4,
            TabId::new("tab.details"),
            TabId::new("tab.details"),
            vec![
                MountedTabsTransitionClass::FocusChanged,
                MountedTabsTransitionClass::SelectionProposed,
                MountedTabsTransitionClass::SelectionCommitted,
                MountedTabsTransitionClass::FrameRendered,
                MountedTabsTransitionClass::Cleaned,
            ],
            "95f702cac56d7b879c09f90b1c878eac3b9a56baace83d1815b0eee657418ec6",
            MountedTabsFocusObservation::DomActiveElement,
            vec!["none".to_string()],
            true,
        )
        .unwrap()
    }

    #[test]
    fn built_in_manifest_is_closed_and_valid() {
        assert_eq!(mounted_tabs_scenarios().len(), 8);
        assert!(validate_mounted_tabs_scenarios(mounted_tabs_scenarios()).is_empty());
        assert!(mounted_tabs_scenarios().iter().all(|scenario| {
            scenario.objectives.first() == Some(&MountedTabsObjective::Mount)
                && scenario.objectives.last() == Some(&MountedTabsObjective::Cleanup)
        }));
    }

    #[test]
    fn malformed_manifest_fails_before_launch() {
        let duplicate = [SCENARIOS[0].clone(), SCENARIOS[0].clone()];
        assert!(
            validate_mounted_tabs_scenarios(&duplicate)
                .contains(&MountedTabsScenarioIssue::InvalidIdentity)
        );
        let no_cleanup = [MountedTabsScenario {
            id: "tabs.bad.v1",
            orientation: TabsOrientation::Horizontal,
            activation: TabsActivationPolicy::Manual,
            objectives: &[MountedTabsObjective::Mount],
        }];
        assert!(
            validate_mounted_tabs_scenarios(&no_cleanup)
                .contains(&MountedTabsScenarioIssue::CleanupMissing)
        );
    }

    #[test]
    fn receipt_is_deterministic_bounded_and_private() {
        let left = receipt().render();
        let right = receipt().render();
        assert_eq!(left, right);
        assert!(!left.contains("/home/"));
        assert!(!left.contains("<html"));
        assert!(!left.contains("timestamp"));
        assert_eq!(receipt().body_hash.len(), 64);
    }

    #[test]
    fn receipt_rejects_role_relabeling_and_cleanup_failure() {
        let wrong = MountedTabsReceipt::new(
            "tabs.teardown.v1",
            MountedTabsTarget::MeteoriteChromium,
            MountedTabsDelivery::CrosstermPty,
            1,
            1,
            TabId::new("tab.overview"),
            TabId::new("tab.overview"),
            vec![MountedTabsTransitionClass::Cleaned],
            "95f702cac56d7b879c09f90b1c878eac3b9a56baace83d1815b0eee657418ec6",
            MountedTabsFocusObservation::DomActiveElement,
            Vec::new(),
            true,
        );
        assert_eq!(wrong, Err(MountedTabsReceiptIssue::WrongDelivery));
        let no_cleanup = MountedTabsReceipt::new(
            "tabs.teardown.v1",
            MountedTabsTarget::SubwayratLinuxPty,
            MountedTabsDelivery::CrosstermPty,
            1,
            1,
            TabId::new("tab.overview"),
            TabId::new("tab.overview"),
            vec![MountedTabsTransitionClass::FrameRendered],
            "95f702cac56d7b879c09f90b1c878eac3b9a56baace83d1815b0eee657418ec6",
            MountedTabsFocusObservation::RatatuiFocusedFrame,
            Vec::new(),
            false,
        );
        assert_eq!(no_cleanup, Err(MountedTabsReceiptIssue::CleanupMissing));
    }
}
