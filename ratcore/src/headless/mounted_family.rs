//! Mounted-runtime coverage for the Core 10 families.
//!
//! Adapter receipts prove shared semantics. They do not prove that a real
//! renderer delivered input and painted the result. This module keeps the exact
//! three maintained mounted targets per family and publishes every cell without
//! a mounted receipt as `partial` with a next action.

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
                "add a {} mounted receipt for the {} family",
                target.as_str(),
                family.label()
            )),
        }
    }
}

/// Returns the reviewed mounted coverage for all Core 10 families.
#[must_use]
pub fn built_in_mounted_family_cells() -> Vec<MountedFamilyCell> {
    let mut cells = Vec::with_capacity(CoreTenFamily::all().len() * MOUNTED_FAMILY_TARGET_COUNT);
    for family in CoreTenFamily::all() {
        for target in MountedFamilyTarget::all() {
            let complete = match (family, target) {
                (CoreTenFamily::Tabs, MountedFamilyTarget::SubwayratPty) => {
                    Some("mounted-tabs.subwayrat-pty.v1")
                }
                (CoreTenFamily::Tabs, MountedFamilyTarget::MeteoriteChromium) => {
                    Some("mounted-tabs.meteorite-chromium.v1")
                }
                (
                    CoreTenFamily::VirtualizedTableDataGrid,
                    MountedFamilyTarget::IcedOffscreen,
                ) => Some("mounted-virtualized-table.iced-offscreen.v1"),
                _ => None,
            };
            cells.push(match complete {
                Some(receipt) => MountedFamilyCell::complete(family, target, receipt),
                None => MountedFamilyCell::partial(family, target),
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
        "mounted-virtualized-table.iced-offscreen.v1",
    ]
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
        assert_eq!(complete, 3);
        assert_eq!(
            cells
                .iter()
                .filter(|cell| cell.status == MountedFamilyStatus::Partial)
                .count(),
            27
        );
    }

    #[test]
    fn a_tree_without_a_meteorite_mounted_receipt_is_partial_with_a_next_action() {
        let cells = built_in_mounted_family_cells();
        let tree = cells
            .iter()
            .find(|cell| {
                cell.family == CoreTenFamily::Tree
                    && cell.target == MountedFamilyTarget::MeteoriteChromium
            })
            .expect("tree meteorite cell");
        assert_eq!(tree.status, MountedFamilyStatus::Partial);
        assert!(tree.receipt.is_none());
        assert!(tree.next_action.as_deref().is_some_and(|action| {
            action.contains("meteorite.chromium-linux") && action.contains("Tree")
        }));
        assert_ne!(tree.status, MountedFamilyStatus::Complete);
    }

    #[test]
    fn promoting_a_partial_cell_without_a_receipt_is_rejected() {
        let mut cells = built_in_mounted_family_cells();
        let tree = cells
            .iter_mut()
            .find(|cell| {
                cell.family == CoreTenFamily::Tree
                    && cell.target == MountedFamilyTarget::MeteoriteChromium
            })
            .expect("tree meteorite cell");
        tree.status = MountedFamilyStatus::Complete;
        tree.receipt = None;
        tree.next_action = None;
        let issues = validate_mounted_family_cells(&cells);
        assert!(issues.iter().any(|issue| {
            issue.code == MountedFamilyIssueCode::CompleteWithoutReceipt
                && issue.family == CoreTenFamily::Tree
                && issue.target == MountedFamilyTarget::MeteoriteChromium
        }), "{issues:?}");
    }

    #[test]
    fn a_missing_cell_and_an_unknown_receipt_are_named() {
        let mut cells = built_in_mounted_family_cells();
        cells.retain(|cell| {
            !(cell.family == CoreTenFamily::DockingSplitPane
                && cell.target == MountedFamilyTarget::IcedOffscreen)
        });
        let issues = validate_mounted_family_cells(&cells);
        assert!(issues.iter().any(|issue| {
            issue.code == MountedFamilyIssueCode::MissingCell
                && issue.family == CoreTenFamily::DockingSplitPane
        }), "{issues:?}");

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
        assert!(issues.iter().any(|issue| {
            issue.code == MountedFamilyIssueCode::UnknownReceipt
                && issue.subject == "mounted-tabs.invented.v1"
        }), "{issues:?}");
    }
}
