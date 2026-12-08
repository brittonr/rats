//! Mounted-runtime coverage for the Core 10 families.
//!
//! Adapter receipts prove shared semantics. They do not prove that a real
//! renderer delivered input and painted the result. This module keeps the exact
//! three maintained mounted targets per family and publishes every cell without
//! a checked mounted receipt as `partial` with a next action. A complete cell
//! must cite one of the receipt artifacts listed by
//! [`known_mounted_family_receipt_artifacts`]; measurement-only adapter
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
}

/// Returns the checked mounted receipt artifacts that back complete cells.
///
/// The exact maintained tabs targets and the Dialog/Sheet, Menu, CommandPalette,
/// and Tree Chromium targets have checked mounted receipts. Every other cell,
/// including the Iced virtualized table, stays `partial` until its own mounted
/// receipt is captured and checked in.
#[must_use]
pub const fn known_mounted_family_receipt_artifacts() -> &'static [MountedFamilyReceiptArtifact] {
    &[
        MountedFamilyReceiptArtifact {
            receipt: "mounted-tabs.subwayrat-pty.v1",
            path: "docs/generated/headless/mounted-tabs-subwayrat-pty-receipt.txt",
            marker: "target=subwayrat.linux-pty",
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-tabs.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.mounted-tabs.browser.v1\"",
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-dialog.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.modal-focus.browser.v1\"",
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-menu.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.mounted-menu.browser.v1\"",
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-command-palette.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.mounted-command-palette.browser.v1\"",
        },
        MountedFamilyReceiptArtifact {
            receipt: "mounted-tree.meteorite-chromium.v1",
            path: "docs/generated/accessibility/browser-runtime-receipt.json",
            marker: "\"schema\": \"rats.mounted-tree.browser.v1\"",
        },
    ]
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
                (CoreTenFamily::DialogSheet, MountedFamilyTarget::MeteoriteChromium) => {
                    Some("mounted-dialog.meteorite-chromium.v1")
                }
                (CoreTenFamily::MenuContextMenuPopover, MountedFamilyTarget::MeteoriteChromium) => {
                    Some("mounted-menu.meteorite-chromium.v1")
                }
                (CoreTenFamily::CommandPalette, MountedFamilyTarget::MeteoriteChromium) => {
                    Some("mounted-command-palette.meteorite-chromium.v1")
                }
                (CoreTenFamily::Tree, MountedFamilyTarget::MeteoriteChromium) => {
                    Some("mounted-tree.meteorite-chromium.v1")
                }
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
        "mounted-dialog.meteorite-chromium.v1",
        "mounted-menu.meteorite-chromium.v1",
        "mounted-command-palette.meteorite-chromium.v1",
        "mounted-tree.meteorite-chromium.v1",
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
        assert_eq!(complete, 6);
        assert_eq!(
            cells
                .iter()
                .filter(|cell| cell.status == MountedFamilyStatus::Partial)
                .count(),
            24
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
        assert!(!artifacts.is_empty());
        for cell in built_in_mounted_family_cells() {
            if cell.status != MountedFamilyStatus::Complete {
                continue;
            }
            let receipt = cell.receipt.as_deref().expect("complete receipt");
            assert!(
                artifacts.iter().any(|artifact| artifact.receipt == receipt),
                "{} cites unchecked receipt {receipt}",
                cell.family.label()
            );
        }
        for artifact in artifacts {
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
        assert_eq!(tree_pty.status, MountedFamilyStatus::Partial);
        assert!(tree_pty.next_action.as_deref().is_some_and(|action| {
            action.contains("subwayrat.linux-pty") && action.contains("Tree")
        }));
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
}
