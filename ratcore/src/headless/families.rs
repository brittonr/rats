//! Declarations for the ten maintained headless component families.
//!
//! The checklist itself lives in [`super::checklist`]. This module names the
//! exact family set, binds each family to the module that owns its accepted
//! behavior, and validates the complete registry. Families stay in their owner
//! modules; this is a contract index, not a second implementation.

use super::checklist::{
    HeadlessContractDeclaration, HeadlessContractFacet, HeadlessContractIssue,
    HeadlessStateOwnership, validate_headless_contract,
};

/// Number of families the maintained contract declares.
pub const CORE_TEN_FAMILY_COUNT: usize = 10;

const MAX_REGISTRY_ISSUES: usize = 64;

/// One maintained headless component family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CoreTenFamily {
    /// Tabs and tab panels.
    Tabs,
    /// Dialog and sheet overlays.
    DialogSheet,
    /// Menu, context menu, and popover overlays.
    MenuContextMenuPopover,
    /// Listbox, select, and combobox collections.
    ListboxSelectCombobox,
    /// Searchable command palette.
    CommandPalette,
    /// Hierarchical tree.
    Tree,
    /// Virtualized table and data grid.
    VirtualizedTableDataGrid,
    /// Docking panels and split panes.
    DockingSplitPane,
    /// Notifications and the activity center.
    NotificationsActivityCenter,
    /// Date, time, and validated scalar inputs.
    DateTimeValidatedInputs,
}

impl CoreTenFamily {
    /// Returns the complete maintained family set in declaration order.
    #[must_use]
    pub const fn all() -> [Self; CORE_TEN_FAMILY_COUNT] {
        [
            Self::Tabs,
            Self::DialogSheet,
            Self::MenuContextMenuPopover,
            Self::ListboxSelectCombobox,
            Self::CommandPalette,
            Self::Tree,
            Self::VirtualizedTableDataGrid,
            Self::DockingSplitPane,
            Self::NotificationsActivityCenter,
            Self::DateTimeValidatedInputs,
        ]
    }

    /// Stable canonical contract identity for this family.
    #[must_use]
    pub const fn contract_id(self) -> &'static str {
        match self {
            Self::Tabs => "headless.tabs.v1",
            Self::DialogSheet => "headless.dialog.v1",
            Self::MenuContextMenuPopover => "headless.menu.v1",
            Self::ListboxSelectCombobox => "headless.listbox.v1",
            Self::CommandPalette => "headless.command-palette.v1",
            Self::Tree => "headless.tree.v1",
            Self::VirtualizedTableDataGrid => "headless.virtualized-table.v1",
            Self::DockingSplitPane => "headless.docking-split-pane.v1",
            Self::NotificationsActivityCenter => "headless.notifications-activity.v1",
            Self::DateTimeValidatedInputs => "headless.date-time-validated.v1",
        }
    }

    /// Human-readable family label used by diagnostics.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Tabs => "Tabs",
            Self::DialogSheet => "Dialog/Sheet",
            Self::MenuContextMenuPopover => "Menu/ContextMenu/Popover",
            Self::ListboxSelectCombobox => "Listbox/Select/Combobox",
            Self::CommandPalette => "CommandPalette",
            Self::Tree => "Tree",
            Self::VirtualizedTableDataGrid => "Virtualized Table/DataGrid",
            Self::DockingSplitPane => "Docking/SplitPane",
            Self::NotificationsActivityCenter => "Notifications/ActivityCenter",
            Self::DateTimeValidatedInputs => "Date/Time/Validated Inputs",
        }
    }

    /// Module that owns this family's accepted behavior.
    #[must_use]
    pub const fn owner_module(self) -> &'static str {
        match self {
            Self::Tabs => "ratcore::headless",
            Self::DialogSheet | Self::MenuContextMenuPopover => "ratcore::headless::menu_dialog",
            Self::ListboxSelectCombobox => "ratcore::headless::listbox",
            Self::CommandPalette => "ratcore::command_palette",
            Self::Tree => "ratcore::headless::tree_interaction",
            Self::VirtualizedTableDataGrid => "ratcore::viewport",
            Self::DockingSplitPane => "ratcore::docking",
            Self::NotificationsActivityCenter => "ratcore::notification_activity_center",
            Self::DateTimeValidatedInputs => "ratcore::headless::date_picker",
        }
    }

    /// Existing component identities covered by this family declaration.
    #[must_use]
    pub const fn component_ids(self) -> &'static [&'static str] {
        match self {
            Self::Tabs => &["headless.tabs.v1"],
            Self::DialogSheet => &["headless.dialog.v1"],
            Self::MenuContextMenuPopover => {
                &["headless.menu.v1", "headless.overlay-positioning.v1"]
            }
            Self::ListboxSelectCombobox => &["headless.listbox.v1"],
            Self::CommandPalette => &["headless.command-palette.v1"],
            Self::Tree => &["headless.tree.v1"],
            Self::VirtualizedTableDataGrid => &["headless.virtualized-table.v1"],
            Self::DockingSplitPane => &["headless.docking-split-pane.v1"],
            Self::NotificationsActivityCenter => &["headless.notifications-activity.v1"],
            Self::DateTimeValidatedInputs => &[
                "headless.date-picker.v1",
                "headless.time-input.v1",
                "headless.validated-inputs.v1",
            ],
        }
    }

    /// Stable artifact slug used by receipts and documentation.
    #[must_use]
    pub const fn artifact_slug(self) -> &'static str {
        match self {
            Self::Tabs => "tabs",
            Self::DialogSheet => "dialog",
            Self::MenuContextMenuPopover => "menu",
            Self::ListboxSelectCombobox => "listbox",
            Self::CommandPalette => "command-palette",
            Self::Tree => "tree",
            Self::VirtualizedTableDataGrid => "virtualized-table",
            Self::DockingSplitPane => "docking-split-pane",
            Self::NotificationsActivityCenter => "notifications-activity",
            Self::DateTimeValidatedInputs => "date-time-validated",
        }
    }
}

/// One family declaration bound to its owner module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreTenFamilyDeclaration {
    /// Declared family.
    pub family: CoreTenFamily,
    /// Module that owns accepted state, reduction, and projection.
    pub owner_module: &'static str,
    /// Executable checklist declaration for the canonical family contract.
    pub contract: HeadlessContractDeclaration,
}

/// Stable registry validation issue code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CoreTenRegistryIssueCode {
    /// The declaration count differs from the maintained family count.
    FamilyCountMismatch,
    /// A family appears more than once.
    DuplicateFamily,
    /// A maintained family has no declaration.
    MissingFamily,
    /// A family declaration names a different contract identity.
    WrongContractIdentity,
    /// A family declaration names a different owner module.
    WrongOwnerModule,
    /// A component identity is claimed by more than one family.
    DuplicateComponentId,
    /// The checklist rejected the family contract.
    InvalidContract,
    /// A declaration still carries retired pilot wording.
    PilotWording,
}

/// One deterministic registry issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CoreTenRegistryIssue {
    /// Stable issue code.
    pub code: CoreTenRegistryIssueCode,
    /// Family named by the issue, when one family is responsible.
    pub family: Option<CoreTenFamily>,
    /// Bounded diagnostic subject.
    pub subject: String,
}

impl CoreTenRegistryIssue {
    fn new(
        code: CoreTenRegistryIssueCode,
        family: Option<CoreTenFamily>,
        subject: impl Into<String>,
    ) -> Self {
        let subject = subject.into();
        Self {
            code,
            family,
            subject: subject.chars().take(128).collect(),
        }
    }
}

/// Returns the complete maintained family registry.
#[must_use]
pub fn core_ten_family_declarations() -> Vec<CoreTenFamilyDeclaration> {
    CoreTenFamily::all()
        .into_iter()
        .map(core_ten_family_declaration)
        .collect()
}

/// Returns the declaration for one maintained family.
#[must_use]
pub fn core_ten_family_declaration(family: CoreTenFamily) -> CoreTenFamilyDeclaration {
    CoreTenFamilyDeclaration {
        family,
        owner_module: family.owner_module(),
        contract: HeadlessContractDeclaration {
            component_id: family.contract_id().to_string(),
            ownership: Some(ownership(family)),
            facets: HeadlessContractFacet::all().into_iter().collect(),
            shared_type_paths: shared_type_paths(family),
            adapter_recomputes_semantics: false,
            diagnostics_exposed: true,
            evidence: evidence(family),
        },
    }
}

/// Validates the complete maintained family registry.
#[must_use]
pub fn validate_core_ten_registry(
    declarations: &[CoreTenFamilyDeclaration],
) -> Vec<CoreTenRegistryIssue> {
    let mut issues = Vec::with_capacity(MAX_REGISTRY_ISSUES);
    if declarations.len() != CORE_TEN_FAMILY_COUNT {
        issues.push(CoreTenRegistryIssue::new(
            CoreTenRegistryIssueCode::FamilyCountMismatch,
            None,
            format!("declarations={}", declarations.len()),
        ));
    }
    let mut families = std::collections::BTreeSet::new();
    let mut component_ids = std::collections::BTreeSet::new();
    for declaration in declarations {
        let family = declaration.family;
        if !families.insert(family) {
            issues.push(CoreTenRegistryIssue::new(
                CoreTenRegistryIssueCode::DuplicateFamily,
                Some(family),
                family.label(),
            ));
        }
        if declaration.contract.component_id != family.contract_id() {
            issues.push(CoreTenRegistryIssue::new(
                CoreTenRegistryIssueCode::WrongContractIdentity,
                Some(family),
                declaration.contract.component_id.as_str(),
            ));
        }
        if declaration.owner_module != family.owner_module() {
            issues.push(CoreTenRegistryIssue::new(
                CoreTenRegistryIssueCode::WrongOwnerModule,
                Some(family),
                declaration.owner_module,
            ));
        }
        for component_id in family.component_ids() {
            if !component_ids.insert(*component_id) {
                issues.push(CoreTenRegistryIssue::new(
                    CoreTenRegistryIssueCode::DuplicateComponentId,
                    Some(family),
                    *component_id,
                ));
            }
        }
        for issue in validate_headless_contract(&declaration.contract) {
            issues.push(CoreTenRegistryIssue::new(
                CoreTenRegistryIssueCode::InvalidContract,
                Some(family),
                contract_issue_subject(&issue),
            ));
        }
        if contains_pilot_wording(&declaration.contract) {
            issues.push(CoreTenRegistryIssue::new(
                CoreTenRegistryIssueCode::PilotWording,
                Some(family),
                family.contract_id(),
            ));
        }
    }
    for family in CoreTenFamily::all() {
        if !families.contains(&family) {
            issues.push(CoreTenRegistryIssue::new(
                CoreTenRegistryIssueCode::MissingFamily,
                Some(family),
                family.label(),
            ));
        }
    }
    issues.sort();
    issues.dedup();
    debug_assert!(issues.len() <= MAX_REGISTRY_ISSUES);
    issues
}

fn ownership(family: CoreTenFamily) -> HeadlessStateOwnership {
    match family {
        CoreTenFamily::Tabs
        | CoreTenFamily::ListboxSelectCombobox
        | CoreTenFamily::Tree
        | CoreTenFamily::DateTimeValidatedInputs => HeadlessStateOwnership::Split,
        CoreTenFamily::DialogSheet
        | CoreTenFamily::MenuContextMenuPopover
        | CoreTenFamily::VirtualizedTableDataGrid
        | CoreTenFamily::DockingSplitPane
        | CoreTenFamily::NotificationsActivityCenter => HeadlessStateOwnership::CallerControlled,
        CoreTenFamily::CommandPalette => HeadlessStateOwnership::ReducerOwned,
    }
}

fn shared_type_paths(family: CoreTenFamily) -> Vec<String> {
    let paths: &[&str] = match family {
        CoreTenFamily::Tabs => &[
            "TabsState",
            "TabsMessage",
            "TabsTransition",
            "TabsProjection",
        ],
        CoreTenFamily::DialogSheet => &[
            "DialogInteractionModel",
            "DialogMessage",
            "DialogTransition",
            "DialogProjection",
        ],
        CoreTenFamily::MenuContextMenuPopover => &[
            "MenuModel",
            "MenuMessage",
            "MenuTransition",
            "MenuProjection",
            "OverlayIntent",
        ],
        CoreTenFamily::ListboxSelectCombobox => &[
            "ListboxState",
            "ListboxMessage",
            "ListboxTransition",
            "ListboxProjection",
        ],
        CoreTenFamily::CommandPalette => &[
            "CommandPaletteModel",
            "CommandPaletteMessage",
            "CommandPaletteTransition",
            "CommandPaletteCandidate",
        ],
        CoreTenFamily::Tree => &[
            "TreeInteractionState",
            "TreeMessage",
            "TreeTransition",
            "TreeProjection",
        ],
        CoreTenFamily::VirtualizedTableDataGrid => &[
            "CollectionSnapshot",
            "MaterializationRequest",
            "MaterializationPlan",
            "CollectionProjectionEvidence",
        ],
        CoreTenFamily::DockingSplitPane => &[
            "WindowPanelShellModel",
            "PanelShell",
            "WindowPanelShellProjection",
            "ShellDiagnostic",
        ],
        CoreTenFamily::NotificationsActivityCenter => &[
            "NotificationActivityState",
            "NotificationCommand",
            "NotificationSurfaceProjections",
            "NotificationDiagnostic",
        ],
        CoreTenFamily::DateTimeValidatedInputs => &[
            "DatePickerState",
            "DatePickerMessage",
            "TimeInputModel",
            "TimeInputMessage",
            "ClockTime",
            "Percent",
            "UnitInterval",
        ],
    };
    paths.iter().map(|path| (*path).to_string()).collect()
}

fn evidence(family: CoreTenFamily) -> Vec<String> {
    let slug = family.artifact_slug();
    let mut evidence = vec![
        format!("headless-{slug}.normal-v1"),
        format!("headless-{slug}.invalid-v1"),
        format!("headless-{slug}.adapter-receipt-v1"),
    ];
    match family {
        CoreTenFamily::Tabs => {
            evidence.push("mounted-tabs.subwayrat-pty.v1".to_string());
            evidence.push("mounted-tabs.meteorite-chromium.v1".to_string());
        }
        CoreTenFamily::VirtualizedTableDataGrid => {
            evidence.push("virtualized-table.iced-scroll.v1".to_string());
        }
        _ => {}
    }
    evidence
}

fn contract_issue_subject(issue: &HeadlessContractIssue) -> String {
    format!("{:?}:{}", issue.code, issue.subject)
}

fn contains_pilot_wording(contract: &HeadlessContractDeclaration) -> bool {
    contract.component_id.to_ascii_lowercase().contains("pilot")
        || contract
            .shared_type_paths
            .iter()
            .any(|value| value.to_ascii_lowercase().contains("pilot"))
        || contract
            .evidence
            .iter()
            .any(|value| value.to_ascii_lowercase().contains("pilot"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::headless_components::HeadlessContractIssueCode;

    #[test]
    fn every_maintained_family_declares_a_valid_contract_once() {
        let declarations = core_ten_family_declarations();
        assert_eq!(declarations.len(), CORE_TEN_FAMILY_COUNT);
        assert_eq!(
            validate_core_ten_registry(&declarations),
            Vec::<CoreTenRegistryIssue>::new()
        );
        for family in CoreTenFamily::all() {
            let declaration = core_ten_family_declaration(family);
            assert_eq!(declaration.contract.component_id, family.contract_id());
            assert_eq!(declaration.owner_module, family.owner_module());
            assert!(
                validate_headless_contract(&declaration.contract).is_empty(),
                "{}",
                family.label()
            );
        }
    }

    #[test]
    fn docking_missing_diagnostics_fails_naming_family_and_item() {
        let mut declaration = core_ten_family_declaration(CoreTenFamily::DockingSplitPane);
        declaration.contract.diagnostics_exposed = false;
        let issues = validate_headless_contract(&declaration.contract);
        assert!(issues.iter().any(|issue| {
            issue.code == HeadlessContractIssueCode::DiagnosticsHidden
                && issue
                    .subject
                    .starts_with(CoreTenFamily::DockingSplitPane.contract_id())
                && issue.subject.ends_with(":diagnostics")
        }));
        let registry = validate_core_ten_registry(&[declaration]);
        assert!(registry.iter().any(|issue| {
            issue.code == CoreTenRegistryIssueCode::InvalidContract
                && issue.family == Some(CoreTenFamily::DockingSplitPane)
        }));
    }

    #[test]
    fn docking_missing_capability_facet_fails_naming_family_and_capability() {
        let mut declaration = core_ten_family_declaration(CoreTenFamily::DockingSplitPane);
        declaration
            .contract
            .facets
            .remove(&HeadlessContractFacet::RendererCapabilities);
        let issues = validate_headless_contract(&declaration.contract);
        assert!(issues.iter().any(|issue| {
            issue.code == HeadlessContractIssueCode::MissingFacet
                && issue
                    .subject
                    .starts_with(CoreTenFamily::DockingSplitPane.contract_id())
                && issue.subject.contains("RendererCapabilities")
        }));
    }

    #[test]
    fn registry_rejects_missing_duplicate_and_misowned_families() {
        let mut declarations = core_ten_family_declarations();
        declarations.pop();
        assert!(
            validate_core_ten_registry(&declarations)
                .iter()
                .any(|issue| issue.code == CoreTenRegistryIssueCode::FamilyCountMismatch)
        );
        assert!(
            validate_core_ten_registry(&declarations)
                .iter()
                .any(|issue| issue.code == CoreTenRegistryIssueCode::MissingFamily)
        );

        let mut duplicated = core_ten_family_declarations();
        duplicated.push(core_ten_family_declaration(CoreTenFamily::Tabs));
        assert!(
            validate_core_ten_registry(&duplicated)
                .iter()
                .any(|issue| issue.code == CoreTenRegistryIssueCode::DuplicateFamily)
        );

        let mut misowned = core_ten_family_declarations();
        misowned[0].owner_module = "ratcore::command_palette";
        assert!(
            validate_core_ten_registry(&misowned)
                .iter()
                .any(|issue| issue.code == CoreTenRegistryIssueCode::WrongOwnerModule)
        );
    }
}
