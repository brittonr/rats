//! Mounted-runtime coverage for the Core 10 families.
//!
//! Adapter receipts prove shared semantics. They do not prove that a real
//! renderer delivered input and painted the result. This module keeps the exact
//! three maintained mounted targets per family and publishes every cell without
//! a checked mounted receipt as `partial` with a next action. A complete cell
//! must cite one of the receipt artifacts listed by
//! [`known_mounted_family_receipt_artifacts`] or
//! [`known_mounted_family_iced_receipt_artifacts`]; measurement-only adapter
//! receipts, such as the Iced virtualized-table scroll receipt, do not promote
//! a cell.

use super::families::CoreTenFamily;

/// Number of maintained mounted targets.
pub const MOUNTED_FAMILY_TARGET_COUNT: usize = 3;

/// One exact renderer-local mounted target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MountedFamilyTarget {
    /// Subwayrat through a Linux pseudo-terminal and Crossterm/Ratatui.
    SubwayratPty,
    /// Meteorite in the pinned exact-Chromium package.
    MeteoriteChromium,
    /// Iced through the offscreen tiny-skia surface.
    IcedOffscreen,
}

impl MountedFamilyTarget {
    /// Returns every maintained target.
    #[must_use]
    pub const fn all() -> [Self; MOUNTED_FAMILY_TARGET_COUNT] {
        [
            Self::SubwayratPty,
            Self::MeteoriteChromium,
            Self::IcedOffscreen,
        ]
    }

    /// Returns the stable target label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SubwayratPty => "subwayrat.linux-pty",
            Self::MeteoriteChromium => "meteorite.chromium-linux",
            Self::IcedOffscreen => "iced.tiny-skia-offscreen",
        }
    }
}

/// Published status of one family/target mounted cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountedFamilyStatus {
    /// A checked mounted receipt exists for this exact family and target.
    Complete,
    /// No mounted receipt exists; the cell names what is still required.
    Partial,
}

impl MountedFamilyStatus {
    /// Returns the stable status label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Partial => "partial",
        }
    }
}

/// One family/target mounted coverage cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountedFamilyCell {
    /// Family covered by the cell.
    pub family: CoreTenFamily,
    /// Exact mounted target.
    pub target: MountedFamilyTarget,
    /// Published status.
    pub status: MountedFamilyStatus,
    /// Checked receipt identity for a complete cell.
    pub receipt: Option<String>,
    /// Required next action for a partial cell.
    pub next_action: Option<String>,
}

impl MountedFamilyCell {
    fn complete(family: CoreTenFamily, target: MountedFamilyTarget, receipt: &str) -> Self {
        Self {
            family,
            target,
            status: MountedFamilyStatus::Complete,
            receipt: Some(receipt.to_string()),
            next_action: None,
        }
    }

    fn partial(family: CoreTenFamily, target: MountedFamilyTarget) -> Self {
        Self {
            family,
            target,
            status: MountedFamilyStatus::Partial,
            receipt: None,
            next_action: Some(format!(
                "add a mounted {} receipt for the {} family",
                target.as_str(),
                family.label()
            )),
        }
    }

    fn partial_with_action(
        family: CoreTenFamily,
        target: MountedFamilyTarget,
        next_action: &str,
    ) -> Self {
        Self {
            family,
            target,
            status: MountedFamilyStatus::Partial,
            receipt: None,
            next_action: Some(next_action.to_string()),
        }
    }
}

/// One checked mounted receipt artifact that can promote a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MountedFamilyReceiptArtifact {
    /// Stable receipt identity cited by a complete cell.
    pub receipt: &'static str,
    /// Repository-relative path of the checked artifact.
    pub path: &'static str,
    /// Exact line or JSON fragment the checked artifact must contain.
    pub marker: &'static str,
    /// Family whose closed PTY receipt format the artifact must also satisfy.
    pub pty_family: Option<CoreTenFamily>,
}

/// Schema identity of one bounded mounted-family PTY receipt.
pub const MOUNTED_FAMILY_PTY_SCHEMA: &str = "rats.mounted-family.v1";
/// Longest accepted scenario, adapter, fact, refusal, or diagnostic identity.
pub const MOUNTED_FAMILY_PTY_TEXT_BYTES: usize = 128;
/// Most facts one closed PTY scenario may require.
pub const MOUNTED_FAMILY_PTY_MAX_FACTS: usize = 12;

/// One closed mounted-family scenario a production PTY surface must run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MountedFamilyPtyScenario {
    /// Family the scenario mounts.
    pub family: CoreTenFamily,
    /// Stable repository-owned scenario identity.
    pub scenario: &'static str,
    /// Production adapter identity that produced the receipt.
    pub adapter: &'static str,
    /// Ordered pass facts the receipt must record.
    pub facts: &'static [&'static str],
    /// Refusal case the receipt must prove preserved accepted state.
    pub refusal: &'static str,
}

/// Returns the closed PTY scenarios with checked receipts.
#[must_use]
pub const fn known_mounted_family_pty_scenarios() -> &'static [MountedFamilyPtyScenario] {
    &[
        MountedFamilyPtyScenario {
            family: CoreTenFamily::DialogSheet,
            scenario: "dialog.confirm-focus-activation-refusal.v1",
            adapter: "rat-chrome.dialog-model.v1",
            facts: &[
                "mounted",
                "focus-moved",
                "activation-committed",
                "dismissed",
                "post-dismiss-refused",
            ],
            refusal: "activation-after-dismiss",
        },
        MountedFamilyPtyScenario {
            family: CoreTenFamily::MenuContextMenuPopover,
            scenario: "menu.context-disabled-submenu-activation.v1",
            adapter: "rat-chrome.context-menu-model.v1",
            facts: &[
                "mounted",
                "disabled-focus-refused",
                "disabled-skipped",
                "submenu-entered",
                "activation-committed",
            ],
            refusal: "disabled-focus",
        },
        MountedFamilyPtyScenario {
            family: CoreTenFamily::ListboxSelectCombobox,
            scenario: "listbox.keyboard-selection-hidden-refusal.v1",
            adapter: "rat-widgets.select-list-model.v1",
            facts: &[
                "mounted",
                "traversal",
                "selection-committed",
                "hidden-selection-refused",
                "selection-preserved",
            ],
            refusal: "hidden-selection",
        },
        MountedFamilyPtyScenario {
            family: CoreTenFamily::CommandPalette,
            scenario: "command-palette.filter-disabled-activation.v1",
            adapter: "rat-widgets.command-palette.v1",
            facts: &[
                "mounted",
                "query-filtered",
                "disabled-activation-refused",
                "selection-moved",
                "activation-committed",
                "closed",
            ],
            refusal: "disabled-activation",
        },
        MountedFamilyPtyScenario {
            family: CoreTenFamily::Tree,
            scenario: "tree.expand-select-leaf-refusal.v1",
            adapter: "rat-tree.tree-state.v1",
            facts: &[
                "mounted",
                "root-expanded",
                "child-expanded",
                "traversal",
                "selection-committed",
                "leaf-expand-refused",
            ],
            refusal: "leaf-expand",
        },
        MountedFamilyPtyScenario {
            family: CoreTenFamily::NotificationsActivityCenter,
            scenario: "notifications.dismiss-stale-refusal.v1",
            adapter: "rat-widgets.notification-stack.v1",
            facts: &[
                "mounted",
                "status-nodes",
                "dismiss-committed",
                "stale-dismiss-refused",
                "cleanup",
            ],
            refusal: "stale-dismiss",
        },
        MountedFamilyPtyScenario {
            family: CoreTenFamily::DockingSplitPane,
            scenario: "docking.split-pane-divider-clamp.v1",
            adapter: "rat-chrome.split-pane-model.v1",
            facts: &[
                "mounted",
                "divider-moved",
                "divider-returned",
                "min-clamped",
                "regions-stable",
            ],
            refusal: "divider-min-clamp",
        },
        MountedFamilyPtyScenario {
            family: CoreTenFamily::DateTimeValidatedInputs,
            scenario: "date-time.calendar-time-validated-refusal.v1",
            adapter: "rat-datepicker.calendar-time-input.v1",
            facts: &[
                "mounted",
                "date-moved",
                "date-confirmed",
                "time-committed",
                "percent-refused",
                "state-preserved",
            ],
            refusal: "percent-out-of-range",
        },
    ]
}

/// Returns the closed PTY scenario for one family, when one is checked.
#[must_use]
pub fn mounted_family_pty_scenario(
    family: CoreTenFamily,
) -> Option<&'static MountedFamilyPtyScenario> {
    known_mounted_family_pty_scenarios()
        .iter()
        .find(|scenario| scenario.family == family)
}

/// Stable mounted PTY receipt issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountedFamilyPtyReceiptIssue {
    /// The family has no closed PTY scenario.
    UnknownFamily,
    /// The schema line is absent or wrong.
    UnknownScenario,
    /// A field is missing, duplicated, or outside its bound.
    InvalidField,
    /// The adapter identity differs from the scenario.
    WrongAdapter,
    /// A required pass fact is absent.
    MissingFact,
    /// A fact did not record `pass`.
    FailedFact,
    /// The refusal case is absent or not cleared.
    RefusalMissing,
    /// Cleanup evidence is absent.
    CleanupMissing,
    /// The receipt reports diagnostics instead of a clean pass.
    DiagnosticsPresent,
    /// The canonical body hash does not match the body.
    BodyHashMismatch,
}

/// One bounded receipt produced by a production adapter inside a real PTY.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountedFamilyPtyReceipt {
    /// Family the receipt mounts.
    pub family: CoreTenFamily,
    /// Closed scenario identity.
    pub scenario: &'static str,
    /// Production adapter identity.
    pub adapter: &'static str,
    /// Bounded pass facts.
    pub facts: Vec<String>,
    /// Refusal case.
    pub refusal: &'static str,
    /// Canonical accepted-state observation hash.
    pub observation_hash: String,
    /// Whether explicit cleanup completed.
    pub cleanup_complete: bool,
    /// BLAKE3 hash of the canonical body.
    pub body_hash: String,
}

impl MountedFamilyPtyReceipt {
    /// Admits and hashes one normalized PTY receipt.
    ///
    /// # Errors
    /// Returns the first closed-format issue; failing receipts are never written.
    pub fn new(
        family: CoreTenFamily,
        facts: &[&str],
        observation_hash: impl Into<String>,
        diagnostics: &[&str],
        cleanup_complete: bool,
    ) -> Result<Self, MountedFamilyPtyReceiptIssue> {
        let scenario = mounted_family_pty_scenario(family)
            .ok_or(MountedFamilyPtyReceiptIssue::UnknownFamily)?;
        if facts.len() > MOUNTED_FAMILY_PTY_MAX_FACTS
            || !diagnostics.is_empty()
            || !cleanup_complete
        {
            return Err(MountedFamilyPtyReceiptIssue::InvalidField);
        }
        let observation_hash = observation_hash.into();
        if !mounted_family_hash(&observation_hash) {
            return Err(MountedFamilyPtyReceiptIssue::InvalidField);
        }
        let facts = facts
            .iter()
            .map(|fact| (*fact).to_string())
            .collect::<Vec<_>>();
        let mut receipt = Self {
            family,
            scenario: scenario.scenario,
            adapter: scenario.adapter,
            facts,
            refusal: scenario.refusal,
            observation_hash,
            cleanup_complete,
            body_hash: String::new(),
        };
        receipt.body_hash = blake3::hash(receipt.canonical_body().as_bytes())
            .to_hex()
            .to_string();
        let rendered = receipt.render();
        if validate_mounted_family_pty_receipt(family, &rendered).is_some() {
            return Err(MountedFamilyPtyReceiptIssue::InvalidField);
        }
        Ok(receipt)
    }

    /// Renders bounded deterministic evidence without paths, timestamps, or raw events.
    #[must_use]
    pub fn render(&self) -> String {
        format!("{}body_hash={}\n", self.canonical_body(), self.body_hash)
    }

    fn canonical_body(&self) -> String {
        format!(
            "schema={}\nfamily={}\nscenario={}\ntarget={}\nadapter={}\ndelivery={}\nfacts={}\nrefusal={}\nrefusal_result=pass\ncleanup={}\ndiagnostics=none\nobservation_hash={}\n",
            MOUNTED_FAMILY_PTY_SCHEMA,
            self.family.contract_id(),
            self.scenario,
            MountedFamilyTarget::SubwayratPty.as_str(),
            self.adapter,
            "crossterm-pty",
            self.facts
                .iter()
                .map(|fact| format!("{fact}:pass"))
                .collect::<Vec<_>>()
                .join(","),
            self.refusal,
            if self.cleanup_complete {
                "pass"
            } else {
                "fail"
            },
            self.observation_hash,
        )
    }
}

/// Validates one checked mounted-family PTY receipt for an exact family.
#[must_use]
pub fn validate_mounted_family_pty_receipt(
    family: CoreTenFamily,
    contents: &str,
) -> Option<MountedFamilyPtyReceiptIssue> {
    let Some(trimmed) = contents.strip_suffix('\n') else {
        return Some(MountedFamilyPtyReceiptIssue::InvalidField);
    };
    let Some((body, hash_line)) = trimmed.rsplit_once('\n') else {
        return Some(MountedFamilyPtyReceiptIssue::InvalidField);
    };
    let Some(body_hash) = hash_line.strip_prefix("body_hash=") else {
        return Some(MountedFamilyPtyReceiptIssue::InvalidField);
    };
    if !mounted_family_hash(body_hash) {
        return Some(MountedFamilyPtyReceiptIssue::InvalidField);
    }
    let canonical = format!("{body}\n");
    if blake3::hash(canonical.as_bytes()).to_hex().to_string() != body_hash {
        return Some(MountedFamilyPtyReceiptIssue::BodyHashMismatch);
    }
    let Some(scenario) = mounted_family_pty_scenario(family) else {
        return Some(MountedFamilyPtyReceiptIssue::UnknownFamily);
    };
    let field = |key: &str| mounted_family_pty_field(body, key);
    if field("schema") != Some(MOUNTED_FAMILY_PTY_SCHEMA)
        || field("family") != Some(family.contract_id())
        || field("scenario") != Some(scenario.scenario)
        || field("target") != Some(MountedFamilyTarget::SubwayratPty.as_str())
        || field("delivery") != Some("crossterm-pty")
        || field("refusal") != Some(scenario.refusal)
        || field("refusal_result") != Some("pass")
        || field("cleanup") != Some("pass")
        || field("diagnostics") != Some("none")
    {
        return Some(MountedFamilyPtyReceiptIssue::InvalidField);
    }
    if field("adapter") != Some(scenario.adapter) {
        return Some(MountedFamilyPtyReceiptIssue::WrongAdapter);
    }
    let Some(facts) = field("facts") else {
        return Some(MountedFamilyPtyReceiptIssue::MissingFact);
    };
    if !mounted_family_pty_facts_match(facts, scenario.facts) {
        return Some(if facts.split(',').any(|fact| !fact.ends_with(":pass")) {
            MountedFamilyPtyReceiptIssue::FailedFact
        } else {
            MountedFamilyPtyReceiptIssue::MissingFact
        });
    }
    if !field("observation_hash").is_some_and(mounted_family_hash) {
        return Some(MountedFamilyPtyReceiptIssue::InvalidField);
    }
    if [scenario.scenario, scenario.adapter, scenario.refusal]
        .iter()
        .any(|value| value.is_empty() || value.len() > MOUNTED_FAMILY_PTY_TEXT_BYTES)
        || scenario
            .facts
            .iter()
            .any(|fact| fact.is_empty() || fact.len() > MOUNTED_FAMILY_PTY_TEXT_BYTES)
    {
        return Some(MountedFamilyPtyReceiptIssue::InvalidField);
    }
    None
}

fn mounted_family_pty_field<'a>(body: &'a str, key: &str) -> Option<&'a str> {
    let mut value = None;
    for line in body.lines() {
        let Some(rest) = line.strip_prefix(key) else {
            continue;
        };
        let Some(rest) = rest.strip_prefix('=') else {
            continue;
        };
        if value.is_some() {
            return None;
        }
        value = Some(rest);
    }
    value
}

fn mounted_family_pty_facts_match(facts: &str, required: &[&str]) -> bool {
    let recorded = facts.split(',').collect::<Vec<_>>();
    recorded.len() == required.len()
        && recorded
            .iter()
            .zip(required)
            .all(|(recorded, required)| recorded.strip_suffix(":pass") == Some(*required))
}

fn mounted_family_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Schema identity of one bounded mounted-family Iced offscreen receipt.
pub const MOUNTED_FAMILY_ICED_SCHEMA: &str = "rats.mounted-family-iced.v1";
/// Longest accepted Iced scenario, adapter, fact, refusal, or diagnostic identity.
pub const MOUNTED_FAMILY_ICED_TEXT_BYTES: usize = 128;
/// Most facts one closed Iced scenario may require.
pub const MOUNTED_FAMILY_ICED_MAX_FACTS: usize = 12;
/// Delivery identity recorded by an Iced offscreen receipt.
pub const MOUNTED_FAMILY_ICED_DELIVERY: &str = "tiny-skia-rgba";

/// One closed mounted-family scenario a production Iced offscreen surface must run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MountedFamilyIcedScenario {
    /// Family the scenario mounts.
    pub family: CoreTenFamily,
    /// Stable repository-owned scenario identity.
    pub scenario: &'static str,
    /// Production adapter identity that produced the receipt.
    pub adapter: &'static str,
    /// Ordered pass facts the receipt must record.
    pub facts: &'static [&'static str],
    /// Refusal case the receipt must prove preserved accepted state.
    pub refusal: &'static str,
}

/// Returns the closed Iced offscreen scenarios with checked receipts.
///
/// Every scenario runs against the production `iced-widgets` adapter and the
/// existing `HeadlessSurface` tiny-skia renderer. The Tabs, Virtualized
/// Table/DataGrid, Docking/SplitPane, and Notifications/ActivityCenter Iced
/// cells have no production mounted surface and stay partial.
#[must_use]
pub const fn known_mounted_family_iced_scenarios() -> &'static [MountedFamilyIcedScenario] {
    &[
        MountedFamilyIcedScenario {
            family: CoreTenFamily::DialogSheet,
            scenario: "iced.dialog.pointer-focus-activation-dismissal-refusal.v1",
            adapter: "iced-widgets.dialog-adapter.v1",
            facts: &[
                "mounted",
                "focus-moved",
                "activation-committed",
                "dismissed",
                "post-dismiss-refused",
            ],
            refusal: "activation-after-dismiss",
        },
        MountedFamilyIcedScenario {
            family: CoreTenFamily::MenuContextMenuPopover,
            scenario: "iced.menu.disabled-submenu-activation-refusal.v1",
            adapter: "iced-widgets.menu-adapter.v1",
            facts: &[
                "mounted",
                "disabled-focus-refused",
                "disabled-skipped",
                "submenu-entered",
                "activation-committed",
            ],
            refusal: "disabled-focus",
        },
        MountedFamilyIcedScenario {
            family: CoreTenFamily::ListboxSelectCombobox,
            scenario: "iced.listbox.pointer-keyboard-selection-hidden-refusal.v1",
            adapter: "iced-widgets.listbox-adapter.v1",
            facts: &[
                "mounted",
                "traversal",
                "selection-committed",
                "hidden-selection-refused",
                "selection-preserved",
            ],
            refusal: "hidden-selection",
        },
        MountedFamilyIcedScenario {
            family: CoreTenFamily::CommandPalette,
            scenario: "iced.command-palette.filter-disabled-activation.v1",
            adapter: "iced-widgets.command-palette-adapter.v1",
            facts: &[
                "mounted",
                "query-filtered",
                "disabled-activation-refused",
                "selection-moved",
                "activation-committed",
                "closed",
            ],
            refusal: "disabled-activation",
        },
        MountedFamilyIcedScenario {
            family: CoreTenFamily::Tree,
            scenario: "iced.tree.expand-select-leaf-refusal.v1",
            adapter: "iced-widgets.tree-adapter.v1",
            facts: &[
                "mounted",
                "root-expanded",
                "child-expanded",
                "traversal",
                "selection-proposed",
                "leaf-expand-refused",
            ],
            refusal: "leaf-expand",
        },
        MountedFamilyIcedScenario {
            family: CoreTenFamily::DateTimeValidatedInputs,
            scenario: "iced.date-time.calendar-time-disabled-day-refusal.v1",
            adapter: "iced-widgets.date-picker-time-input-adapter.v1",
            facts: &[
                "mounted",
                "date-moved",
                "date-confirmed",
                "time-committed",
                "disabled-day-refused",
                "state-preserved",
            ],
            refusal: "disabled-day",
        },
    ]
}

/// Returns the closed Iced scenario for one family, when one is checked.
#[must_use]
pub fn mounted_family_iced_scenario(
    family: CoreTenFamily,
) -> Option<&'static MountedFamilyIcedScenario> {
    known_mounted_family_iced_scenarios()
        .iter()
        .find(|scenario| scenario.family == family)
}

/// Stable mounted Iced offscreen receipt issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountedFamilyIcedReceiptIssue {
    /// The family has no closed Iced scenario.
    UnknownFamily,
    /// The schema line is absent or wrong.
    UnknownScenario,
    /// A field is missing, duplicated, or outside its bound.
    InvalidField,
    /// The adapter identity differs from the scenario.
    WrongAdapter,
    /// A required pass fact is absent.
    MissingFact,
    /// A fact did not record `pass`.
    FailedFact,
    /// The refusal case is absent or not cleared.
    RefusalMissing,
    /// Cleanup evidence is absent.
    CleanupMissing,
    /// The receipt reports diagnostics instead of a clean pass.
    DiagnosticsPresent,
    /// The canonical body hash does not match the body.
    BodyHashMismatch,
    /// The accepted frame equals the mounted frame, so no interaction painted.
    PaintUnchanged,
    /// The refused input changed the accepted frame instead of preserving it.
    RefusalStateChanged,
}

/// Frame hashes one Iced offscreen scenario read back from the renderer.
///
/// `paint_hash` is the mounted frame, `accepted_hash` is the frame after the
/// last accepted interaction, `refusal_before_hash` is the frame just before
/// the refused input, and `refusal_after_hash` is the frame just after it.
/// `font_hash` binds the embedded font bytes the renderer held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountedFamilyIcedFrames {
    /// BLAKE3 of the mounted RGBA frame.
    pub paint_hash: String,
    /// BLAKE3 of the accepted RGBA frame.
    pub accepted_hash: String,
    /// BLAKE3 of the frame before the refused input.
    pub refusal_before_hash: String,
    /// BLAKE3 of the frame after the refused input.
    pub refusal_after_hash: String,
    /// BLAKE3 identity of the embedded font bytes the renderer held.
    pub font_hash: String,
}

/// One bounded offscreen receipt produced by a production Iced adapter.
///
/// The frame hashes are BLAKE3 digests of the RGBA bytes the `HeadlessSurface`
/// tiny-skia renderer read back. A valid receipt requires the painted frame to
/// change and the refused frame to remain identical.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountedFamilyIcedReceipt {
    /// Family the receipt mounts.
    pub family: CoreTenFamily,
    /// Closed scenario identity.
    pub scenario: &'static str,
    /// Production adapter identity.
    pub adapter: &'static str,
    /// Bounded pass facts.
    pub facts: Vec<String>,
    /// Refusal case.
    pub refusal: &'static str,
    /// BLAKE3 of the mounted RGBA frame.
    pub paint_hash: String,
    /// BLAKE3 of the accepted RGBA frame.
    pub accepted_hash: String,
    /// BLAKE3 of the frame before the refused input.
    pub refusal_before_hash: String,
    /// BLAKE3 of the frame after the refused input.
    pub refusal_after_hash: String,
    /// BLAKE3 identity of the embedded font bytes the renderer held.
    pub font_hash: String,
    /// Whether explicit cleanup completed.
    pub cleanup_complete: bool,
    /// BLAKE3 hash of the canonical body.
    pub body_hash: String,
}

impl MountedFamilyIcedReceipt {
    /// Admits and hashes one normalized Iced offscreen receipt.
    ///
    /// # Errors
    /// Returns the first closed-format issue; failing receipts are never written.
    pub fn new(
        family: CoreTenFamily,
        facts: &[&str],
        frames: MountedFamilyIcedFrames,
        diagnostics: &[&str],
        cleanup_complete: bool,
    ) -> Result<Self, MountedFamilyIcedReceiptIssue> {
        let scenario = mounted_family_iced_scenario(family)
            .ok_or(MountedFamilyIcedReceiptIssue::UnknownFamily)?;
        if facts.len() > MOUNTED_FAMILY_ICED_MAX_FACTS
            || !diagnostics.is_empty()
            || !cleanup_complete
        {
            return Err(MountedFamilyIcedReceiptIssue::InvalidField);
        }
        let MountedFamilyIcedFrames {
            paint_hash,
            accepted_hash,
            refusal_before_hash,
            refusal_after_hash,
            font_hash,
        } = frames;
        if ![
            &paint_hash,
            &accepted_hash,
            &refusal_before_hash,
            &refusal_after_hash,
            &font_hash,
        ]
        .iter()
        .all(|hash| mounted_family_hash(hash))
        {
            return Err(MountedFamilyIcedReceiptIssue::InvalidField);
        }
        if paint_hash == accepted_hash {
            return Err(MountedFamilyIcedReceiptIssue::PaintUnchanged);
        }
        if refusal_before_hash != refusal_after_hash {
            return Err(MountedFamilyIcedReceiptIssue::RefusalStateChanged);
        }
        let facts = facts
            .iter()
            .map(|fact| (*fact).to_string())
            .collect::<Vec<_>>();
        let mut receipt = Self {
            family,
            scenario: scenario.scenario,
            adapter: scenario.adapter,
            facts,
            refusal: scenario.refusal,
            paint_hash,
            accepted_hash,
            refusal_before_hash,
            refusal_after_hash,
            font_hash,
            cleanup_complete,
            body_hash: String::new(),
        };
        receipt.body_hash = blake3::hash(receipt.canonical_body().as_bytes())
            .to_hex()
            .to_string();
        let rendered = receipt.render();
        if validate_mounted_family_iced_receipt(family, &rendered).is_some() {
            return Err(MountedFamilyIcedReceiptIssue::InvalidField);
        }
        Ok(receipt)
    }

    /// Renders bounded deterministic evidence without paths, timestamps, or raw pixels.
    #[must_use]
    pub fn render(&self) -> String {
        format!("{}body_hash={}\n", self.canonical_body(), self.body_hash)
    }

    fn canonical_body(&self) -> String {
        format!(
            "schema={}\nfamily={}\nscenario={}\ntarget={}\nadapter={}\ndelivery={}\nfacts={}\nrefusal={}\nrefusal_result=pass\ncleanup={}\ndiagnostics=none\npaint_hash={}\naccepted_hash={}\nrefusal_before_hash={}\nrefusal_after_hash={}\nfont_hash={}\n",
            MOUNTED_FAMILY_ICED_SCHEMA,
            self.family.contract_id(),
            self.scenario,
            MountedFamilyTarget::IcedOffscreen.as_str(),
            self.adapter,
            MOUNTED_FAMILY_ICED_DELIVERY,
            self.facts
                .iter()
                .map(|fact| format!("{fact}:pass"))
                .collect::<Vec<_>>()
                .join(","),
            self.refusal,
            if self.cleanup_complete {
                "pass"
            } else {
                "fail"
            },
            self.paint_hash,
            self.accepted_hash,
            self.refusal_before_hash,
            self.refusal_after_hash,
            self.font_hash,
        )
    }
}

/// Validates one checked mounted-family Iced offscreen receipt for an exact family.
#[must_use]
pub fn validate_mounted_family_iced_receipt(
    family: CoreTenFamily,
    contents: &str,
) -> Option<MountedFamilyIcedReceiptIssue> {
    let Some(trimmed) = contents.strip_suffix('\n') else {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    };
    let Some((body, hash_line)) = trimmed.rsplit_once('\n') else {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    };
    let Some(body_hash) = hash_line.strip_prefix("body_hash=") else {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    };
    if !mounted_family_hash(body_hash) {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    }
    let canonical = format!("{body}\n");
    if blake3::hash(canonical.as_bytes()).to_hex().to_string() != body_hash {
        return Some(MountedFamilyIcedReceiptIssue::BodyHashMismatch);
    }
    let Some(scenario) = mounted_family_iced_scenario(family) else {
        return Some(MountedFamilyIcedReceiptIssue::UnknownFamily);
    };
    let field = |key: &str| mounted_family_pty_field(body, key);
    if field("schema") != Some(MOUNTED_FAMILY_ICED_SCHEMA)
        || field("family") != Some(family.contract_id())
        || field("scenario") != Some(scenario.scenario)
        || field("target") != Some(MountedFamilyTarget::IcedOffscreen.as_str())
        || field("delivery") != Some(MOUNTED_FAMILY_ICED_DELIVERY)
        || field("refusal") != Some(scenario.refusal)
        || field("refusal_result") != Some("pass")
        || field("cleanup") != Some("pass")
        || field("diagnostics") != Some("none")
    {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    }
    if field("adapter") != Some(scenario.adapter) {
        return Some(MountedFamilyIcedReceiptIssue::WrongAdapter);
    }
    let Some(facts) = field("facts") else {
        return Some(MountedFamilyIcedReceiptIssue::MissingFact);
    };
    if !mounted_family_pty_facts_match(facts, scenario.facts) {
        return Some(if facts.split(',').any(|fact| !fact.ends_with(":pass")) {
            MountedFamilyIcedReceiptIssue::FailedFact
        } else {
            MountedFamilyIcedReceiptIssue::MissingFact
        });
    }
    let Some(paint_hash) = field("paint_hash") else {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    };
    let Some(accepted_hash) = field("accepted_hash") else {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    };
    let Some(refusal_before_hash) = field("refusal_before_hash") else {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    };
    let Some(refusal_after_hash) = field("refusal_after_hash") else {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    };
    let Some(font_hash) = field("font_hash") else {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    };
    if ![
        paint_hash,
        accepted_hash,
        refusal_before_hash,
        refusal_after_hash,
        font_hash,
    ]
    .iter()
    .all(|hash| mounted_family_hash(hash))
    {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    }
    if paint_hash == accepted_hash {
        return Some(MountedFamilyIcedReceiptIssue::PaintUnchanged);
    }
    if refusal_before_hash != refusal_after_hash {
        return Some(MountedFamilyIcedReceiptIssue::RefusalStateChanged);
    }
    if [scenario.scenario, scenario.adapter, scenario.refusal]
        .iter()
        .any(|value| value.is_empty() || value.len() > MOUNTED_FAMILY_ICED_TEXT_BYTES)
        || scenario
            .facts
            .iter()
            .any(|fact| fact.is_empty() || fact.len() > MOUNTED_FAMILY_ICED_TEXT_BYTES)
    {
        return Some(MountedFamilyIcedReceiptIssue::InvalidField);
    }
    None
}

/// Returns the checked mounted receipt artifacts that back complete cells.
///
/// The exact maintained tabs targets and the Dialog/Sheet, Menu, CommandPalette,
/// and Tree Chromium targets, plus every Subwayrat PTY family, have checked
/// mounted receipts. Iced offscreen artifacts are listed separately by
/// [`known_mounted_family_iced_receipt_artifacts`]. Every other cell stays
/// `partial` until its own mounted receipt is captured and checked in.
#[must_use]
pub const fn known_mounted_family_receipt_artifacts() -> &'static [MountedFamilyReceiptArtifact] {
    &[
        MountedFamilyReceiptArtifact {
            receipt: "mounted-tabs.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-tabs-subwayrat-pty-receipt.txt",
            marker: "target=subwayrat.linux-pty",
            pty_family: None,
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-tabs.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.mounted-tabs.browser.v1\"",
            pty_family: None,
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-dialog.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.modal-focus.browser.v1\"",
            pty_family: None,
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-menu.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.mounted-menu.browser.v1\"",
            pty_family: None,
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-command-palette.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.mounted-command-palette.browser.v1\"",
            pty_family: None,
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-tree.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.mounted-tree.browser.v1\"",
            pty_family: None,
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-dialog.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-dialog-subwayrat-pty-receipt.txt",
            marker: "family=headless.dialog.v1",
            pty_family: Some(CoreTenFamily::DialogSheet),
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-menu.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-menu-subwayrat-pty-receipt.txt",
            marker: "family=headless.menu.v1",
            pty_family: Some(CoreTenFamily::MenuContextMenuPopover),
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-listbox.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-listbox-subwayrat-pty-receipt.txt",
            marker: "family=headless.listbox.v1",
            pty_family: Some(CoreTenFamily::ListboxSelectCombobox),
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-command-palette.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-command-palette-subwayrat-pty-receipt.txt",
            marker: "family=headless.command-palette.v1",
            pty_family: Some(CoreTenFamily::CommandPalette),
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-tree.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-tree-subwayrat-pty-receipt.txt",
            marker: "family=headless.tree.v1",
            pty_family: Some(CoreTenFamily::Tree),
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-notifications.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-notifications-activity-subwayrat-pty-receipt.txt",
            marker: "family=headless.notifications-activity.v1",
            pty_family: Some(CoreTenFamily::NotificationsActivityCenter),
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-docking.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-docking-split-pane-subwayrat-pty-receipt.txt",
            marker: "family=headless.docking-split-pane.v1",
            pty_family: Some(CoreTenFamily::DockingSplitPane),
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-date-time-validated.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-date-time-validated-subwayrat-pty-receipt.txt",
            marker: "family=headless.date-time-validated.v1",
            pty_family: Some(CoreTenFamily::DateTimeValidatedInputs),
        },
    ]
}

/// One checked Iced offscreen receipt artifact that can promote a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MountedFamilyIcedReceiptArtifact {
    /// Stable receipt identity cited by a complete cell.
    pub receipt: &'static str,
    /// Family whose closed Iced scenario the artifact must satisfy.
    pub family: CoreTenFamily,
    /// Repository-relative path of the checked artifact.
    pub path: &'static str,
    /// Exact scenario line the checked artifact must contain.
    pub marker: &'static str,
}

/// Returns the checked Iced offscreen receipt artifacts that back complete cells.
#[must_use]
pub const fn known_mounted_family_iced_receipt_artifacts()
-> &'static [MountedFamilyIcedReceiptArtifact] {
    &[
        MountedFamilyIcedReceiptArtifact {
            receipt: "mounted-dialog.iced-tiny-skia.v1",
            family: CoreTenFamily::DialogSheet,
            path: "docs/generated/headless/mounted-dialog-iced-tiny-skia-receipt.txt",
            marker: "scenario=iced.dialog.pointer-focus-activation-dismissal-refusal.v1",
        },
        MountedFamilyIcedReceiptArtifact {
            receipt: "mounted-menu.iced-tiny-skia.v1",
            family: CoreTenFamily::MenuContextMenuPopover,
            path: "docs/generated/headless/mounted-menu-iced-tiny-skia-receipt.txt",
            marker: "scenario=iced.menu.disabled-submenu-activation-refusal.v1",
        },
        MountedFamilyIcedReceiptArtifact {
            receipt: "mounted-listbox.iced-tiny-skia.v1",
            family: CoreTenFamily::ListboxSelectCombobox,
            path: "docs/generated/headless/mounted-listbox-iced-tiny-skia-receipt.txt",
            marker: "scenario=iced.listbox.pointer-keyboard-selection-hidden-refusal.v1",
        },
        MountedFamilyIcedReceiptArtifact {
            receipt: "mounted-command-palette.iced-tiny-skia.v1",
            family: CoreTenFamily::CommandPalette,
            path: "docs/generated/headless/mounted-command-palette-iced-tiny-skia-receipt.txt",
            marker: "scenario=iced.command-palette.filter-disabled-activation.v1",
        },
        MountedFamilyIcedReceiptArtifact {
            receipt: "mounted-tree.iced-tiny-skia.v1",
            family: CoreTenFamily::Tree,
            path: "docs/generated/headless/mounted-tree-iced-tiny-skia-receipt.txt",
            marker: "scenario=iced.tree.expand-select-leaf-refusal.v1",
        },
        MountedFamilyIcedReceiptArtifact {
            receipt: "mounted-date-time-validated.iced-tiny-skia.v1",
            family: CoreTenFamily::DateTimeValidatedInputs,
            path: "docs/generated/headless/mounted-date-time-validated-iced-tiny-skia-receipt.txt",
            marker: "scenario=iced.date-time.calendar-time-disabled-day-refusal.v1",
        },
    ]
}

/// Returns the reviewed mounted coverage for all Core 10 families.
#[must_use]
pub fn built_in_mounted_family_cells() -> Vec<MountedFamilyCell> {
    let mut cells = Vec::with_capacity(CoreTenFamily::all().len() * MOUNTED_FAMILY_TARGET_COUNT);
    for family in CoreTenFamily::all() {
        for target in MountedFamilyTarget::all() {
            let (complete, blocked) = match (family, target) {
                (CoreTenFamily::Tabs, MountedFamilyTarget::SubwayratPty) => {
                    (Some("mounted-tabs.subwayrat-pty.v1"), None)
                }
                (CoreTenFamily::Tabs, MountedFamilyTarget::MeteoriteChromium) => {
                    (Some("mounted-tabs.meteorite-chromium.v1"), None)
                }
                (CoreTenFamily::DialogSheet, MountedFamilyTarget::MeteoriteChromium) => {
                    (Some("mounted-dialog.meteorite-chromium.v1"), None)
                }
                (CoreTenFamily::MenuContextMenuPopover, MountedFamilyTarget::MeteoriteChromium) => {
                    (Some("mounted-menu.meteorite-chromium.v1"), None)
                }
                (CoreTenFamily::CommandPalette, MountedFamilyTarget::MeteoriteChromium) => {
                    (Some("mounted-command-palette.meteorite-chromium.v1"), None)
                }
                (CoreTenFamily::Tree, MountedFamilyTarget::MeteoriteChromium) => {
                    (Some("mounted-tree.meteorite-chromium.v1"), None)
                }
                (CoreTenFamily::DialogSheet, MountedFamilyTarget::SubwayratPty) => {
                    (Some("mounted-dialog.subwayrat-pty.v1"), None)
                }
                (CoreTenFamily::MenuContextMenuPopover, MountedFamilyTarget::SubwayratPty) => {
                    (Some("mounted-menu.subwayrat-pty.v1"), None)
                }
                (CoreTenFamily::ListboxSelectCombobox, MountedFamilyTarget::SubwayratPty) => {
                    (Some("mounted-listbox.subwayrat-pty.v1"), None)
                }
                (CoreTenFamily::CommandPalette, MountedFamilyTarget::SubwayratPty) => {
                    (Some("mounted-command-palette.subwayrat-pty.v1"), None)
                }
                (CoreTenFamily::Tree, MountedFamilyTarget::SubwayratPty) => {
                    (Some("mounted-tree.subwayrat-pty.v1"), None)
                }
                (CoreTenFamily::NotificationsActivityCenter, MountedFamilyTarget::SubwayratPty) => {
                    (Some("mounted-notifications.subwayrat-pty.v1"), None)
                }
                (CoreTenFamily::DockingSplitPane, MountedFamilyTarget::SubwayratPty) => {
                    (Some("mounted-docking.subwayrat-pty.v1"), None)
                }
                (CoreTenFamily::DateTimeValidatedInputs, MountedFamilyTarget::SubwayratPty) => {
                    (Some("mounted-date-time-validated.subwayrat-pty.v1"), None)
                }
                (CoreTenFamily::DialogSheet, MountedFamilyTarget::IcedOffscreen) => {
                    (Some("mounted-dialog.iced-tiny-skia.v1"), None)
                }
                (CoreTenFamily::MenuContextMenuPopover, MountedFamilyTarget::IcedOffscreen) => {
                    (Some("mounted-menu.iced-tiny-skia.v1"), None)
                }
                (CoreTenFamily::ListboxSelectCombobox, MountedFamilyTarget::IcedOffscreen) => {
                    (Some("mounted-listbox.iced-tiny-skia.v1"), None)
                }
                (CoreTenFamily::CommandPalette, MountedFamilyTarget::IcedOffscreen) => {
                    (Some("mounted-command-palette.iced-tiny-skia.v1"), None)
                }
                (CoreTenFamily::Tree, MountedFamilyTarget::IcedOffscreen) => {
                    (Some("mounted-tree.iced-tiny-skia.v1"), None)
                }
                (CoreTenFamily::DateTimeValidatedInputs, MountedFamilyTarget::IcedOffscreen) => {
                    (Some("mounted-date-time-validated.iced-tiny-skia.v1"), None)
                }
                (CoreTenFamily::Tabs, MountedFamilyTarget::IcedOffscreen) => (
                    None,
                    Some(
                        "no mounted iced.tiny-skia-offscreen receipt for the Tabs family: the Iced tabs adapter has no checked mounted scenario yet",
                    ),
                ),
                (CoreTenFamily::VirtualizedTableDataGrid, MountedFamilyTarget::IcedOffscreen) => (
                    None,
                    Some(
                        "no mounted iced.tiny-skia-offscreen receipt for the Virtualized Table/DataGrid family: the production Iced virtualized table only measures and materializes rows and has no mounted view or paint path",
                    ),
                ),
                (CoreTenFamily::DockingSplitPane, MountedFamilyTarget::IcedOffscreen) => (
                    None,
                    Some(
                        "no mounted iced.tiny-skia-offscreen receipt for the Docking/SplitPane family: no production Iced docking or split-pane surface exists",
                    ),
                ),
                (
                    CoreTenFamily::NotificationsActivityCenter,
                    MountedFamilyTarget::IcedOffscreen,
                ) => (
                    None,
                    Some(
                        "no mounted iced.tiny-skia-offscreen receipt for the Notifications/ActivityCenter family: no production Iced notification or activity surface exists",
                    ),
                ),
                _ => (None, None),
            };
            cells.push(match complete {
                Some(receipt) => MountedFamilyCell::complete(family, target, receipt),
                None => match blocked {
                    Some(action) => MountedFamilyCell::partial_with_action(family, target, action),
                    None => MountedFamilyCell::partial(family, target),
                },
            });
        }
    }
    cells
}

/// Stable mounted coverage issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MountedFamilyIssueCode {
    /// The report does not cover every family and target once.
    MissingCell,
    /// A family/target pair appears more than once.
    DuplicateCell,
    /// A complete cell has no receipt.
    CompleteWithoutReceipt,
    /// A partial cell has no next action.
    PartialWithoutNextAction,
    /// A complete cell claims a receipt that is not one of the checked artifacts.
    UnknownReceipt,
}

/// One deterministic mounted coverage issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct MountedFamilyIssue {
    /// Stable issue code.
    pub code: MountedFamilyIssueCode,
    /// Family named by the issue.
    pub family: CoreTenFamily,
    /// Target named by the issue.
    pub target: MountedFamilyTarget,
    /// Bounded diagnostic subject.
    pub subject: String,
}

/// The checked receipt identities complete cells may cite.
#[must_use]
pub fn known_mounted_family_receipts() -> &'static [&'static str] {
    &[
        "mounted-tabs.subwayrat-pty.v1",
        "mounted-tabs.meteorite-chromium.v1",
        "mounted-dialog.meteorite-chromium.v1",
        "mounted-menu.meteorite-chromium.v1",
        "mounted-command-palette.meteorite-chromium.v1",
        "mounted-tree.meteorite-chromium.v1",
        "mounted-dialog.subwayrat-pty.v1",
        "mounted-menu.subwayrat-pty.v1",
        "mounted-listbox.subwayrat-pty.v1",
        "mounted-command-palette.subwayrat-pty.v1",
        "mounted-tree.subwayrat-pty.v1",
        "mounted-notifications.subwayrat-pty.v1",
        "mounted-docking.subwayrat-pty.v1",
        "mounted-date-time-validated.subwayrat-pty.v1",
        "mounted-dialog.iced-tiny-skia.v1",
        "mounted-menu.iced-tiny-skia.v1",
        "mounted-listbox.iced-tiny-skia.v1",
        "mounted-command-palette.iced-tiny-skia.v1",
        "mounted-tree.iced-tiny-skia.v1",
        "mounted-date-time-validated.iced-tiny-skia.v1",
    ]
}

/// Stable mounted receipt artifact issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountedFamilyArtifactIssueCode {
    /// The checked artifact is empty or whitespace only.
    EmptyArtifact,
    /// The checked artifact does not contain its required marker.
    MissingMarker,
}

/// Validates the contents of one checked mounted receipt artifact.
#[must_use]
pub fn validate_mounted_receipt_artifact(
    artifact: &MountedFamilyReceiptArtifact,
    contents: &str,
) -> Option<MountedFamilyArtifactIssueCode> {
    if contents.trim().is_empty() {
        return Some(MountedFamilyArtifactIssueCode::EmptyArtifact);
    }
    if !contents.contains(artifact.marker) {
        return Some(MountedFamilyArtifactIssueCode::MissingMarker);
    }
    None
}

/// Renders stable tab-separated mounted coverage for the checked artifact.
#[must_use]
pub fn render_mounted_family_cells(cells: &[MountedFamilyCell]) -> String {
    let mut rendered = String::from("family\ttarget\tstatus\treceipt\tnext_action\n");
    for cell in cells {
        rendered.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            cell.family.contract_id(),
            cell.target.as_str(),
            cell.status.as_str(),
            cell.receipt.as_deref().unwrap_or("-"),
            cell.next_action.as_deref().unwrap_or("-"),
        ));
    }
    rendered
}

/// Validates mounted coverage cells.
#[must_use]
pub fn validate_mounted_family_cells(cells: &[MountedFamilyCell]) -> Vec<MountedFamilyIssue> {
    let mut issues = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let known = known_mounted_family_receipts();
    for cell in cells {
        if !seen.insert((cell.family, cell.target)) {
            issues.push(MountedFamilyIssue {
                code: MountedFamilyIssueCode::DuplicateCell,
                family: cell.family,
                target: cell.target,
                subject: format!("{}:{}", cell.family.artifact_slug(), cell.target.as_str()),
            });
        }
        match cell.status {
            MountedFamilyStatus::Complete => {
                let Some(receipt) = &cell.receipt else {
                    issues.push(MountedFamilyIssue {
                        code: MountedFamilyIssueCode::CompleteWithoutReceipt,
                        family: cell.family,
                        target: cell.target,
                        subject: format!(
                            "{}:{}",
                            cell.family.artifact_slug(),
                            cell.target.as_str()
                        ),
                    });
                    continue;
                };
                if !known.contains(&receipt.as_str()) {
                    issues.push(MountedFamilyIssue {
                        code: MountedFamilyIssueCode::UnknownReceipt,
                        family: cell.family,
                        target: cell.target,
                        subject: receipt.clone(),
                    });
                }
            }
            MountedFamilyStatus::Partial => {
                if cell
                    .next_action
                    .as_deref()
                    .is_none_or(|action| action.trim().is_empty())
                {
                    issues.push(MountedFamilyIssue {
                        code: MountedFamilyIssueCode::PartialWithoutNextAction,
                        family: cell.family,
                        target: cell.target,
                        subject: format!(
                            "{}:{}",
                            cell.family.artifact_slug(),
                            cell.target.as_str()
                        ),
                    });
                }
            }
        }
    }
    for family in CoreTenFamily::all() {
        for target in MountedFamilyTarget::all() {
            if !seen.contains(&(family, target)) {
                issues.push(MountedFamilyIssue {
                    code: MountedFamilyIssueCode::MissingCell,
                    family,
                    target,
                    subject: format!("{}:{}", family.artifact_slug(), target.as_str()),
                });
            }
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

/// Returns the certificate-style status line for one cell.
#[must_use]
pub fn mounted_family_cell_status(cell: &MountedFamilyCell) -> String {
    format!(
        "family={} target={} status={}",
        cell.family.artifact_slug(),
        cell.target.as_str(),
        cell.status.as_str(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reviewed_mounted_coverage_is_complete_and_honest() {
        let cells = built_in_mounted_family_cells();
        assert_eq!(
            cells.len(),
            CoreTenFamily::all().len() * MOUNTED_FAMILY_TARGET_COUNT
        );
        assert_eq!(validate_mounted_family_cells(&cells), Vec::new());
        let complete = cells
            .iter()
            .filter(|cell| cell.status == MountedFamilyStatus::Complete)
            .count();
        assert_eq!(complete, 20);
        assert_eq!(
            cells
                .iter()
                .filter(|cell| cell.status == MountedFamilyStatus::Partial)
                .count(),
            10
        );
    }

    #[test]
    fn an_unmounted_iced_virtualized_table_stays_partial() {
        let cells = built_in_mounted_family_cells();
        let table = cells
            .iter()
            .find(|cell| {
                cell.family == CoreTenFamily::VirtualizedTableDataGrid
                    && cell.target == MountedFamilyTarget::IcedOffscreen
            })
            .expect("iced table cell");
        assert_eq!(table.status, MountedFamilyStatus::Partial);
        assert!(table.receipt.is_none());
        assert!(table.next_action.as_deref().is_some_and(|action| {
            action.contains("iced.tiny-skia-offscreen")
                && action.contains("Virtualized Table/DataGrid")
        }));
    }

    #[test]
    fn every_complete_cell_cites_a_checked_receipt_artifact() {
        let artifacts = known_mounted_family_receipt_artifacts();
        let iced_artifacts = known_mounted_family_iced_receipt_artifacts();
        assert!(!artifacts.is_empty());
        assert!(!iced_artifacts.is_empty());
        for cell in built_in_mounted_family_cells() {
            if cell.status != MountedFamilyStatus::Complete {
                continue;
            }
            let receipt = cell.receipt.as_deref().expect("complete receipt");
            assert!(
                artifacts.iter().any(|artifact| artifact.receipt == receipt)
                    || iced_artifacts
                        .iter()
                        .any(|artifact| artifact.receipt == receipt),
                "{} cites unchecked receipt {receipt}",
                cell.family.label()
            );
        }
        for artifact in artifacts {
            assert!(!artifact.path.trim().is_empty());
            assert!(!artifact.marker.trim().is_empty());
        }
        for artifact in iced_artifacts {
            assert!(!artifact.path.trim().is_empty());
            assert!(!artifact.marker.trim().is_empty());
        }
    }

    #[test]
    fn an_empty_or_markerless_artifact_fails_closed() {
        let artifact = known_mounted_family_receipt_artifacts()[0];
        assert_eq!(
            validate_mounted_receipt_artifact(&artifact, " \n"),
            Some(MountedFamilyArtifactIssueCode::EmptyArtifact)
        );
        assert_eq!(
            validate_mounted_receipt_artifact(&artifact, "schema=other\n"),
            Some(MountedFamilyArtifactIssueCode::MissingMarker)
        );
        assert_eq!(
            validate_mounted_receipt_artifact(&artifact, artifact.marker),
            None
        );
    }

    #[test]
    fn rendered_coverage_is_stable_and_marks_missing_cells_partial() {
        let rendered = render_mounted_family_cells(&built_in_mounted_family_cells());
        assert!(rendered.starts_with("family\ttarget\tstatus\treceipt\tnext_action\n"));
        assert_eq!(rendered.lines().count(), 1 + 30);
        assert!(rendered.contains(
            "headless.tabs.v1\tsubwayrat.linux-pty\tcomplete\tmounted-tabs.subwayrat-pty.v1\t-"
        ));
        assert!(
            rendered
                .contains("headless.virtualized-table.v1\ticed.tiny-skia-offscreen\tpartial\t-\t")
        );
        assert!(!rendered.contains("/home/"));
        assert_eq!(
            rendered,
            render_mounted_family_cells(&built_in_mounted_family_cells())
        );
    }

    #[test]
    fn a_meteorite_tree_mounted_receipt_promotes_only_the_chromium_cell() {
        let cells = built_in_mounted_family_cells();
        let tree = cells
            .iter()
            .find(|cell| {
                cell.family == CoreTenFamily::Tree
                    && cell.target == MountedFamilyTarget::MeteoriteChromium
            })
            .expect("tree meteorite cell");
        assert_eq!(tree.status, MountedFamilyStatus::Complete);
        assert_eq!(
            tree.receipt.as_deref(),
            Some("mounted-tree.meteorite-chromium.v1")
        );
        assert!(tree.next_action.is_none());
        let tree_pty = cells
            .iter()
            .find(|cell| {
                cell.family == CoreTenFamily::Tree
                    && cell.target == MountedFamilyTarget::SubwayratPty
            })
            .expect("tree pty cell");
        assert_eq!(tree_pty.status, MountedFamilyStatus::Complete);
        assert_eq!(
            tree_pty.receipt.as_deref(),
            Some("mounted-tree.subwayrat-pty.v1")
        );
        assert!(tree_pty.next_action.is_none());
    }

    #[test]
    fn promoting_a_partial_cell_without_a_receipt_is_rejected() {
        let mut cells = built_in_mounted_family_cells();
        let dialog = cells
            .iter_mut()
            .find(|cell| {
                cell.family == CoreTenFamily::DialogSheet
                    && cell.target == MountedFamilyTarget::SubwayratPty
            })
            .expect("dialog pty cell");
        dialog.status = MountedFamilyStatus::Complete;
        dialog.receipt = None;
        dialog.next_action = None;
        let issues = validate_mounted_family_cells(&cells);
        assert!(
            issues.iter().any(|issue| {
                issue.code == MountedFamilyIssueCode::CompleteWithoutReceipt
                    && issue.family == CoreTenFamily::DialogSheet
                    && issue.target == MountedFamilyTarget::SubwayratPty
            }),
            "{issues:?}"
        );
    }

    #[test]
    fn a_missing_cell_and_an_unknown_receipt_are_named() {
        let mut cells = built_in_mounted_family_cells();
        cells.retain(|cell| {
            !(cell.family == CoreTenFamily::DockingSplitPane
                && cell.target == MountedFamilyTarget::IcedOffscreen)
        });
        let issues = validate_mounted_family_cells(&cells);
        assert!(
            issues.iter().any(|issue| {
                issue.code == MountedFamilyIssueCode::MissingCell
                    && issue.family == CoreTenFamily::DockingSplitPane
            }),
            "{issues:?}"
        );

        let mut cells = built_in_mounted_family_cells();
        let tabs = cells
            .iter_mut()
            .find(|cell| {
                cell.family == CoreTenFamily::Tabs
                    && cell.target == MountedFamilyTarget::SubwayratPty
            })
            .expect("tabs pty cell");
        tabs.receipt = Some("mounted-tabs.invented.v1".to_string());
        let issues = validate_mounted_family_cells(&cells);
        assert!(
            issues.iter().any(|issue| {
                issue.code == MountedFamilyIssueCode::UnknownReceipt
                    && issue.subject == "mounted-tabs.invented.v1"
            }),
            "{issues:?}"
        );
    }

    #[test]
    fn every_closed_pty_scenario_renders_a_valid_receipt() {
        for scenario in known_mounted_family_pty_scenarios() {
            let receipt = MountedFamilyPtyReceipt::new(
                scenario.family,
                scenario.facts,
                "a".repeat(64),
                &[],
                true,
            )
            .expect("closed scenario admits a receipt");
            let rendered = receipt.render();
            assert_eq!(
                validate_mounted_family_pty_receipt(scenario.family, &rendered),
                None,
                "{}",
                scenario.scenario
            );
            assert!(rendered.contains(&format!("family={}\n", scenario.family.contract_id())));
            assert!(rendered.contains("delivery=crossterm-pty\n"));
            assert!(!rendered.contains("/home/"));
            assert!(!rendered.contains("/tmp/"));
            assert_eq!(receipt.render(), rendered);
        }
        let mut families = known_mounted_family_pty_scenarios()
            .iter()
            .map(|scenario| scenario.family)
            .collect::<Vec<_>>();
        families.sort_unstable();
        families.dedup();
        assert_eq!(
            families.len(),
            known_mounted_family_pty_scenarios().len(),
            "a family has duplicate PTY scenarios"
        );
    }

    #[test]
    fn a_tampered_pty_receipt_fails_closed() {
        let Some(scenario) = known_mounted_family_pty_scenarios().first() else {
            return;
        };
        let receipt = MountedFamilyPtyReceipt::new(
            scenario.family,
            scenario.facts,
            "b".repeat(64),
            &[],
            true,
        )
        .expect("receipt");
        let rendered = receipt.render();

        let missing_fact = rendered.replace(&format!("{}:pass,", scenario.facts[0]), "");
        assert!(validate_mounted_family_pty_receipt(scenario.family, &missing_fact).is_some());

        let failed_fact = rendered.replace(&format!("{}:pass", scenario.facts[0]), "");
        assert!(validate_mounted_family_pty_receipt(scenario.family, &failed_fact).is_some());

        let mut wrong_adapter = receipt.clone();
        wrong_adapter.adapter = "fixture.driver.v1";
        wrong_adapter.body_hash = blake3::hash(wrong_adapter.canonical_body().as_bytes())
            .to_hex()
            .to_string();
        assert_eq!(
            validate_mounted_family_pty_receipt(scenario.family, &wrong_adapter.render()),
            Some(MountedFamilyPtyReceiptIssue::WrongAdapter)
        );

        let wrong_family = rendered.replace(
            scenario.family.contract_id(),
            CoreTenFamily::Tabs.contract_id(),
        );
        assert!(validate_mounted_family_pty_receipt(scenario.family, &wrong_family).is_some());

        let body_hash_tamper = rendered.replace("schema=", "schemb=");
        assert_eq!(
            validate_mounted_family_pty_receipt(scenario.family, &body_hash_tamper),
            Some(MountedFamilyPtyReceiptIssue::BodyHashMismatch)
        );

        assert_eq!(
            validate_mounted_family_pty_receipt(scenario.family, "schema=other\n"),
            Some(MountedFamilyPtyReceiptIssue::InvalidField)
        );
    }

    #[test]
    fn every_closed_pty_scenario_has_a_checked_artifact_and_complete_cell() {
        let artifacts = known_mounted_family_receipt_artifacts();
        let cells = built_in_mounted_family_cells();
        for scenario in known_mounted_family_pty_scenarios() {
            assert!(
                artifacts.iter().any(|artifact| {
                    artifact.pty_family == Some(scenario.family)
                        && artifact.path.contains(scenario.family.artifact_slug())
                }),
                "{} has no checked PTY artifact",
                scenario.family.label()
            );
            assert!(
                cells.iter().any(|cell| {
                    cell.family == scenario.family
                        && cell.target == MountedFamilyTarget::SubwayratPty
                        && cell.status == MountedFamilyStatus::Complete
                }),
                "{} has no complete PTY cell",
                scenario.family.label()
            );
        }
    }

    #[test]
    fn every_closed_iced_scenario_renders_a_valid_receipt() {
        for scenario in known_mounted_family_iced_scenarios() {
            let receipt = MountedFamilyIcedReceipt::new(
                scenario.family,
                scenario.facts,
                MountedFamilyIcedFrames {
                    paint_hash: "1".repeat(64),
                    accepted_hash: "2".repeat(64),
                    refusal_before_hash: "3".repeat(64),
                    refusal_after_hash: "3".repeat(64),
                    font_hash: "4".repeat(64),
                },
                &[],
                true,
            )
            .expect("closed scenario admits a receipt");
            let rendered = receipt.render();
            assert_eq!(
                validate_mounted_family_iced_receipt(scenario.family, &rendered),
                None,
                "{}",
                scenario.scenario
            );
            assert!(rendered.contains(&format!("family={}\n", scenario.family.contract_id())));
            assert!(rendered.contains("target=iced.tiny-skia-offscreen\n"));
            assert!(rendered.contains("delivery=tiny-skia-rgba\n"));
            assert!(!rendered.contains("/home/"));
            assert!(!rendered.contains("/tmp/"));
            assert_eq!(receipt.render(), rendered);
        }
        let mut families = known_mounted_family_iced_scenarios()
            .iter()
            .map(|scenario| scenario.family)
            .collect::<Vec<_>>();
        families.sort_unstable();
        families.dedup();
        assert_eq!(
            families.len(),
            known_mounted_family_iced_scenarios().len(),
            "a family has duplicate Iced scenarios"
        );
    }

    #[test]
    fn a_tampered_iced_receipt_fails_closed() {
        let Some(scenario) = known_mounted_family_iced_scenarios().first() else {
            return;
        };
        let receipt = MountedFamilyIcedReceipt::new(
            scenario.family,
            scenario.facts,
            MountedFamilyIcedFrames {
                paint_hash: "5".repeat(64),
                accepted_hash: "6".repeat(64),
                refusal_before_hash: "7".repeat(64),
                refusal_after_hash: "7".repeat(64),
                font_hash: "8".repeat(64),
            },
            &[],
            true,
        )
        .expect("receipt");
        let rendered = receipt.render();

        let missing_fact = rendered.replace(&format!("{}:pass,", scenario.facts[0]), "");
        assert!(validate_mounted_family_iced_receipt(scenario.family, &missing_fact).is_some());

        let failed_fact = rendered.replace(&format!("{}:pass", scenario.facts[0]), "");
        assert!(validate_mounted_family_iced_receipt(scenario.family, &failed_fact).is_some());

        let mut wrong_adapter = receipt.clone();
        wrong_adapter.adapter = "fixture.driver.v1";
        wrong_adapter.body_hash = blake3::hash(wrong_adapter.canonical_body().as_bytes())
            .to_hex()
            .to_string();
        assert_eq!(
            validate_mounted_family_iced_receipt(scenario.family, &wrong_adapter.render()),
            Some(MountedFamilyIcedReceiptIssue::WrongAdapter)
        );

        let mut unchanged_paint = receipt.clone();
        unchanged_paint.accepted_hash = unchanged_paint.paint_hash.clone();
        unchanged_paint.body_hash = blake3::hash(unchanged_paint.canonical_body().as_bytes())
            .to_hex()
            .to_string();
        assert_eq!(
            validate_mounted_family_iced_receipt(scenario.family, &unchanged_paint.render()),
            Some(MountedFamilyIcedReceiptIssue::PaintUnchanged)
        );

        let mut changed_refusal = receipt.clone();
        changed_refusal.refusal_after_hash = "9".repeat(64);
        changed_refusal.body_hash = blake3::hash(changed_refusal.canonical_body().as_bytes())
            .to_hex()
            .to_string();
        assert_eq!(
            validate_mounted_family_iced_receipt(scenario.family, &changed_refusal.render()),
            Some(MountedFamilyIcedReceiptIssue::RefusalStateChanged)
        );

        let wrong_family = rendered.replace(
            scenario.family.contract_id(),
            CoreTenFamily::Tabs.contract_id(),
        );
        assert!(validate_mounted_family_iced_receipt(scenario.family, &wrong_family).is_some());

        let body_hash_tamper = rendered.replace("schema=", "schemb=");
        assert_eq!(
            validate_mounted_family_iced_receipt(scenario.family, &body_hash_tamper),
            Some(MountedFamilyIcedReceiptIssue::BodyHashMismatch)
        );

        assert_eq!(
            validate_mounted_family_iced_receipt(scenario.family, "schema=other\n"),
            Some(MountedFamilyIcedReceiptIssue::InvalidField)
        );
    }

    #[test]
    fn every_closed_iced_scenario_has_a_checked_artifact_and_complete_cell() {
        let artifacts = known_mounted_family_iced_receipt_artifacts();
        let cells = built_in_mounted_family_cells();
        for scenario in known_mounted_family_iced_scenarios() {
            assert!(
                artifacts.iter().any(|artifact| {
                    artifact.family == scenario.family
                        && artifact.path.contains(scenario.family.artifact_slug())
                        && artifact.marker.contains(scenario.scenario)
                }),
                "{} has no checked Iced artifact",
                scenario.family.label()
            );
            assert!(
                cells.iter().any(|cell| {
                    cell.family == scenario.family
                        && cell.target == MountedFamilyTarget::IcedOffscreen
                        && cell.status == MountedFamilyStatus::Complete
                }),
                "{} has no complete Iced cell",
                scenario.family.label()
            );
        }
    }

    #[test]
    fn unmounted_iced_families_name_their_exact_blocker() {
        let cells = built_in_mounted_family_cells();
        for family in [
            CoreTenFamily::Tabs,
            CoreTenFamily::VirtualizedTableDataGrid,
            CoreTenFamily::DockingSplitPane,
            CoreTenFamily::NotificationsActivityCenter,
        ] {
            let cell = cells
                .iter()
                .find(|cell| {
                    cell.family == family && cell.target == MountedFamilyTarget::IcedOffscreen
                })
                .expect("iced cell");
            assert_eq!(cell.status, MountedFamilyStatus::Partial);
            let action = cell.next_action.as_deref().expect("blocker");
            assert!(action.contains("iced.tiny-skia-offscreen"), "{action}");
            assert!(action.contains(family.label()), "{action}");
            assert!(action.contains("no "), "{action}");
        }
    }
}
