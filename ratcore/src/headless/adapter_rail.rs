//! Source rail for thin headless-family adapters.
//!
//! The rail reads adapter source text and checks two things the checklist
//! cannot see: each named adapter still delegates to the shared reducer and
//! projection, and it does not define its own family behavior. It is a pure
//! string contract; filesystem acquisition stays in the example and the
//! integration test.

use super::families::CoreTenFamily;

/// Version of the reviewed adapter expectation table.
pub const ADAPTER_RAIL_VERSION: u16 = 1;
const MAX_RAIL_ISSUES: usize = 64;
const MAX_RAIL_TEXT_BYTES: usize = 160;

/// One maintained renderer stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdapterStack {
    /// Subwayrat terminal adapters.
    Subwayrat,
    /// Meteorite Dioxus adapters.
    Meteorite,
    /// Iced native adapters.
    Iced,
}

impl AdapterStack {
    /// Returns the stable stack label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Subwayrat => "subwayrat",
            Self::Meteorite => "meteorite",
            Self::Iced => "iced",
        }
    }
}

/// One shared call an adapter must contain.
#[derive(Debug, Clone, Copy)]
pub struct AdapterDelegation {
    /// Exact source text that proves delegation.
    pub needle: &'static str,
    /// Shared behavior the call delegates.
    pub behavior: &'static str,
}

/// One local definition that proves an adapter recomputes shared behavior.
#[derive(Debug, Clone, Copy)]
pub struct AdapterForbiddenBehavior {
    /// Exact source text that must be absent.
    pub needle: &'static str,
    /// Shared behavior the definition would duplicate.
    pub behavior: &'static str,
}

/// One reviewed adapter source and its delegation contract.
#[derive(Debug, Clone, Copy)]
pub struct AdapterExpectation {
    /// Family the adapter serves.
    pub family: CoreTenFamily,
    /// Renderer stack.
    pub stack: AdapterStack,
    /// Repository-relative adapter source path.
    pub source_path: &'static str,
    /// Shared calls the adapter must delegate through.
    pub delegations: &'static [AdapterDelegation],
    /// Local definitions that would recompute shared behavior.
    pub forbidden: &'static [AdapterForbiddenBehavior],
}

/// Stable adapter rail diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdapterRailIssueCode {
    /// The reviewed adapter source is absent.
    MissingAdapterSource,
    /// A required shared delegation call is absent.
    MissingSharedDelegation,
    /// The adapter defines family behavior of its own.
    RecomputedSharedBehavior,
    /// The adapter introduced a universal component runtime trait.
    UniversalComponentTrait,
}

/// One deterministic adapter rail diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AdapterRailIssue {
    /// Stable issue code.
    pub code: AdapterRailIssueCode,
    /// Family served by the adapter.
    pub family: CoreTenFamily,
    /// Renderer stack.
    pub stack: AdapterStack,
    /// Adapter source path or probe name.
    pub adapter: String,
    /// Shared behavior that is missing or recomputed.
    pub behavior: String,
}

impl AdapterRailIssue {
    /// Renders the stable one-line diagnostic used by the rail and tests.
    #[must_use]
    pub fn render(&self) -> String {
        format!(
            "adapter={} stack={} family={} behavior={} code={:?}",
            self.adapter,
            self.stack.as_str(),
            self.family.label(),
            self.behavior,
            self.code,
        )
    }
}

const fn delegation(needle: &'static str, behavior: &'static str) -> AdapterDelegation {
    AdapterDelegation { needle, behavior }
}

const fn forbidden(needle: &'static str, behavior: &'static str) -> AdapterForbiddenBehavior {
    AdapterForbiddenBehavior { needle, behavior }
}

const fn expectation(
    family: CoreTenFamily,
    stack: AdapterStack,
    source_path: &'static str,
    delegations: &'static [AdapterDelegation],
    forbidden: &'static [AdapterForbiddenBehavior],
) -> AdapterExpectation {
    AdapterExpectation {
        family,
        stack,
        source_path,
        delegations,
        forbidden,
    }
}

const TABS_DELEGATIONS: &[AdapterDelegation] = &[
    delegation("reduce_tabs(", "tabs reduction"),
    delegation("project_tabs(", "tabs projection"),
];
const TABS_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden("fn reduce_tabs", "tabs reduction"),
    forbidden("fn project_tabs", "tabs projection"),
];

const LISTBOX_DELEGATIONS: &[AdapterDelegation] = &[
    delegation("reduce_listbox(", "listbox reduction"),
    delegation("project_listbox(", "listbox projection"),
];
const LISTBOX_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden("fn reduce_listbox", "listbox reduction"),
    forbidden("fn project_listbox", "listbox projection"),
    forbidden("fn next_selection", "listbox selection traversal"),
    forbidden("fn previous_selection", "listbox selection traversal"),
    forbidden("fn filtered_options", "listbox query filtering"),
    forbidden("fn filter_options", "listbox query filtering"),
];

const TREE_DELEGATIONS: &[AdapterDelegation] = &[
    delegation("reduce_tree(", "tree reduction"),
    delegation("project_tree(", "tree projection"),
];
const TREE_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden("fn reduce_tree", "tree reduction"),
    forbidden("fn project_tree", "tree projection"),
    forbidden("fn compute_visible_rows", "tree visible traversal"),
    forbidden("fn flatten_tree", "tree visible traversal"),
];

const DATE_PICKER_DELEGATIONS: &[AdapterDelegation] = &[
    delegation("reduce_date_picker(", "date-picker reduction"),
    delegation("project_date_picker(", "date-picker projection"),
];
const DATE_PICKER_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden("fn reduce_date_picker", "date-picker reduction"),
    forbidden("fn project_date_picker", "date-picker projection"),
    forbidden("fn build_calendar_slots", "date-picker calendar projection"),
];

const TIME_INPUT_DELEGATIONS: &[AdapterDelegation] = &[
    delegation("reduce_time_input(", "time-input reduction"),
    delegation("project_time_input(", "time-input projection"),
];
const TIME_INPUT_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden("fn reduce_time_input", "time-input reduction"),
    forbidden("fn project_time_input", "time-input projection"),
];

const MENU_DELEGATIONS: &[AdapterDelegation] = &[
    delegation("update_menu(", "menu reduction"),
    delegation("project_menu(", "menu projection"),
];
const MENU_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden("fn update_menu", "menu reduction"),
    forbidden("fn project_menu", "menu projection"),
];

const DIALOG_DELEGATIONS: &[AdapterDelegation] = &[
    delegation("update_dialog(", "dialog reduction"),
    delegation("project_dialog(", "dialog projection"),
];
const DIALOG_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden("fn update_dialog", "dialog reduction"),
    forbidden("fn project_dialog", "dialog projection"),
];

const COMMAND_PALETTE_DELEGATIONS: &[AdapterDelegation] = &[
    delegation(
        "reduce_command_palette_through_prompt(",
        "command-palette reduction",
    ),
    delegation("CommandPaletteModel", "command-palette accepted state"),
];
const COMMAND_PALETTE_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden("fn reduce_command_palette", "command-palette reduction"),
    forbidden("fn filter_commands", "command-palette filtering"),
    forbidden("fn next_match", "command-palette navigation"),
];

const TABLE_DELEGATIONS: &[AdapterDelegation] = &[
    delegation("materialize_collection(", "table materialization"),
    delegation("CollectionSnapshot", "table collection snapshot"),
];
const TABLE_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden("fn materialize_collection", "table materialization"),
    forbidden("fn compute_visible_rows", "table materialization"),
    forbidden("fn materialize_rows", "table materialization"),
];

const NOTIFICATIONS_DELEGATIONS: &[AdapterDelegation] = &[
    delegation(
        "project_toast_status_nodes(",
        "notification status projection",
    ),
    delegation("ToastItemProjection", "notification surface projection"),
];
const NOTIFICATIONS_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden(
        "fn project_notification_surfaces",
        "notification surface projection",
    ),
    forbidden(
        "fn apply_notification_command",
        "notification command reduction",
    ),
    forbidden("fn unread_count", "notification status projection"),
];

const DOCKING_DELEGATIONS: &[AdapterDelegation] = &[
    delegation(
        "project_window_panel_shell_renderer(",
        "docking shell projection",
    ),
    delegation("WindowPanelShellModel", "docking shell model"),
];
const DOCKING_FORBIDDEN: &[AdapterForbiddenBehavior] = &[
    forbidden(
        "fn project_window_panel_shell_renderer",
        "docking shell projection",
    ),
    forbidden(
        "fn validate_window_panel_shell_model",
        "docking shell validation",
    ),
];

/// Returns the reviewed thin-adapter expectations.
#[must_use]
pub fn built_in_adapter_expectations() -> &'static [AdapterExpectation] {
    ADAPTER_EXPECTATIONS
}

static ADAPTER_EXPECTATIONS: &[AdapterExpectation] = &[
        expectation(
            CoreTenFamily::Tabs,
            AdapterStack::Subwayrat,
            "subwayrat/crates/rat-widgets/src/tab_bar/behavior.rs",
            TABS_DELEGATIONS,
            TABS_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::Tabs,
            AdapterStack::Meteorite,
            "meteorite/crates/met-widgets/src/tabs/behavior.rs",
            TABS_DELEGATIONS,
            TABS_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::Tabs,
            AdapterStack::Iced,
            "iced/crates/iced-widgets/src/tabs.rs",
            TABS_DELEGATIONS,
            TABS_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::ListboxSelectCombobox,
            AdapterStack::Subwayrat,
            "subwayrat/crates/rat-widgets/src/select_list.rs",
            LISTBOX_DELEGATIONS,
            LISTBOX_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::ListboxSelectCombobox,
            AdapterStack::Meteorite,
            "meteorite/crates/met-widgets/src/searchable_select.rs",
            LISTBOX_DELEGATIONS,
            LISTBOX_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::ListboxSelectCombobox,
            AdapterStack::Iced,
            "iced/crates/iced-widgets/src/listbox.rs",
            LISTBOX_DELEGATIONS,
            LISTBOX_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::Tree,
            AdapterStack::Subwayrat,
            "subwayrat/crates/rat-tree/src/state.rs",
            TREE_DELEGATIONS,
            TREE_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::Tree,
            AdapterStack::Meteorite,
            "meteorite/crates/met-tree/src/tree.rs",
            TREE_DELEGATIONS,
            TREE_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::Tree,
            AdapterStack::Iced,
            "iced/crates/iced-widgets/src/tree.rs",
            TREE_DELEGATIONS,
            TREE_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::DateTimeValidatedInputs,
            AdapterStack::Subwayrat,
            "subwayrat/crates/rat-datepicker/src/calendar.rs",
            DATE_PICKER_DELEGATIONS,
            DATE_PICKER_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::DateTimeValidatedInputs,
            AdapterStack::Meteorite,
            "meteorite/crates/met-datepicker/src/datepicker.rs",
            DATE_PICKER_DELEGATIONS,
            DATE_PICKER_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::DateTimeValidatedInputs,
            AdapterStack::Iced,
            "iced/crates/iced-widgets/src/date_picker.rs",
            DATE_PICKER_DELEGATIONS,
            DATE_PICKER_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::DateTimeValidatedInputs,
            AdapterStack::Subwayrat,
            "subwayrat/crates/rat-datepicker/src/time_input.rs",
            TIME_INPUT_DELEGATIONS,
            TIME_INPUT_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::DateTimeValidatedInputs,
            AdapterStack::Meteorite,
            "meteorite/crates/met-datepicker/src/time_input.rs",
            TIME_INPUT_DELEGATIONS,
            TIME_INPUT_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::DateTimeValidatedInputs,
            AdapterStack::Iced,
            "iced/crates/iced-widgets/src/time_input.rs",
            TIME_INPUT_DELEGATIONS,
            TIME_INPUT_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::MenuContextMenuPopover,
            AdapterStack::Iced,
            "iced/crates/iced-widgets/src/menu.rs",
            MENU_DELEGATIONS,
            MENU_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::DialogSheet,
            AdapterStack::Iced,
            "iced/crates/iced-widgets/src/dialog.rs",
            DIALOG_DELEGATIONS,
            DIALOG_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::CommandPalette,
            AdapterStack::Meteorite,
            "meteorite/crates/met-command-palette/src/palette.rs",
            COMMAND_PALETTE_DELEGATIONS,
            COMMAND_PALETTE_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::VirtualizedTableDataGrid,
            AdapterStack::Subwayrat,
            "subwayrat/crates/rat-table/src/virtualization.rs",
            TABLE_DELEGATIONS,
            TABLE_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::VirtualizedTableDataGrid,
            AdapterStack::Meteorite,
            "meteorite/crates/met-table/src/virtualization.rs",
            TABLE_DELEGATIONS,
            TABLE_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::VirtualizedTableDataGrid,
            AdapterStack::Iced,
            "iced/crates/iced-widgets/src/virtualized_table.rs",
            TABLE_DELEGATIONS,
            TABLE_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::NotificationsActivityCenter,
            AdapterStack::Subwayrat,
            "subwayrat/crates/rat-widgets/src/notification_paint.rs",
            NOTIFICATIONS_DELEGATIONS,
            NOTIFICATIONS_FORBIDDEN,
        ),
        expectation(
            CoreTenFamily::DockingSplitPane,
            AdapterStack::Subwayrat,
            "crates/rats-workbench/src/projection.rs",
            DOCKING_DELEGATIONS,
            DOCKING_FORBIDDEN,
        ),
];

/// Validates one adapter source against its reviewed expectation.
#[must_use]
pub fn validate_adapter_source(
    expectation: &AdapterExpectation,
    adapter_name: &str,
    source: &str,
) -> Vec<AdapterRailIssue> {
    let mut issues = Vec::with_capacity(MAX_RAIL_ISSUES);
    if source.trim().is_empty() {
        issues.push(issue(
            AdapterRailIssueCode::MissingAdapterSource,
            expectation,
            adapter_name,
            "adapter source",
        ));
        return issues;
    }
    for required in expectation.delegations {
        if !source.contains(required.needle) {
            issues.push(issue(
                AdapterRailIssueCode::MissingSharedDelegation,
                expectation,
                adapter_name,
                required.behavior,
            ));
        }
    }
    for local in expectation.forbidden {
        if source.contains(local.needle) {
            issues.push(issue(
                AdapterRailIssueCode::RecomputedSharedBehavior,
                expectation,
                adapter_name,
                local.behavior,
            ));
        }
    }
    for trait_name in ["HeadlessComponent", "HeadlessReducer", "HeadlessRuntime"] {
        if source.contains(&format!("trait {trait_name}")) {
            issues.push(issue(
                AdapterRailIssueCode::UniversalComponentTrait,
                expectation,
                adapter_name,
                trait_name,
            ));
        }
    }
    issues.sort();
    issues.dedup();
    debug_assert!(issues.len() <= MAX_RAIL_ISSUES);
    issues
}

fn issue(
    code: AdapterRailIssueCode,
    expectation: &AdapterExpectation,
    adapter_name: &str,
    behavior: &str,
) -> AdapterRailIssue {
    AdapterRailIssue {
        code,
        family: expectation.family,
        stack: expectation.stack,
        adapter: adapter_name.chars().take(MAX_RAIL_TEXT_BYTES).collect(),
        behavior: behavior.chars().take(MAX_RAIL_TEXT_BYTES).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_listbox_adapter_computing_selection_fails_naming_adapter_and_behavior() {
        let expectation = expectation(
            CoreTenFamily::ListboxSelectCombobox,
            AdapterStack::Iced,
            "iced-showcase::probe-listbox",
            LISTBOX_DELEGATIONS,
            LISTBOX_FORBIDDEN,
        );
        let probe = r#"
            pub struct ProbeListboxAdapter { selected: usize, len: usize }
            impl ProbeListboxAdapter {
                fn next_selection(&self) -> usize { (self.selected + 1) % self.len }
            }
        "#;
        let issues = validate_adapter_source(&expectation, "probe-listbox", probe);
        let rendered = issues.iter().map(AdapterRailIssue::render).collect::<Vec<_>>();
        assert!(issues.iter().any(|issue| {
            issue.code == AdapterRailIssueCode::RecomputedSharedBehavior
                && issue.adapter == "probe-listbox"
                && issue.family == CoreTenFamily::ListboxSelectCombobox
                && issue.behavior.contains("selection")
        }), "{rendered:?}");
        assert!(issues.iter().any(|issue| {
            issue.code == AdapterRailIssueCode::MissingSharedDelegation
                && issue.behavior.contains("reduction")
        }), "{rendered:?}");
    }

    #[test]
    fn delegating_probe_passes() {
        let expectation = expectation(
            CoreTenFamily::ListboxSelectCombobox,
            AdapterStack::Iced,
            "probe-listbox",
            LISTBOX_DELEGATIONS,
            LISTBOX_FORBIDDEN,
        );
        let probe = r#"
            fn apply(state: &mut ListboxState, message: ListboxMessage) -> ListboxTransition {
                reduce_listbox(state, message)
            }
            fn view(state: &ListboxState) -> ListboxProjection { project_listbox(state) }
        "#;
        assert!(validate_adapter_source(&expectation, "probe-listbox", probe).is_empty());
    }

    #[test]
    fn empty_source_fails_closed() {
        let expectation = expectation(
            CoreTenFamily::Tabs,
            AdapterStack::Iced,
            "probe-tabs",
            TABS_DELEGATIONS,
            TABS_FORBIDDEN,
        );
        let issues = validate_adapter_source(&expectation, "probe-tabs", "  ");
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].code, AdapterRailIssueCode::MissingAdapterSource);
    }
}
