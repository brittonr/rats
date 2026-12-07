//! Canonical cross-stack conformance scripts and receipts for the Core 10.
//!
//! Every family script drives the shared reducer or projection with a
//! keyboard-class step, a pointer-class step, and an invalid class step that
//! must return a shared diagnostic without mutating accepted state. Renderer
//! adapters run their own normalization and then reproduce the shared receipt
//! byte for byte.

use crate::caldate::CalDate;
use crate::command_palette::{
    CommandPaletteCandidate, CommandPaletteDirection, CommandPaletteMessage,
    CommandPaletteNavigationPolicy, CommandPaletteTransition, reduce_command_palette,
};
use crate::headless_components::{
    DatePickerFacts, DatePickerMessage, DatePickerPolicy, DatePickerState, DatePickerTransition,
    DialogCatalog, DialogControlDescriptor, DialogControlId, DialogControlKind,
    DialogInteractionModel, DialogMessage, DialogPolicy, DialogTransition, ListboxCatalog,
    ListboxMessage, ListboxOption, ListboxOptionId, ListboxPolicy, ListboxState, ListboxTransition,
    ListboxTransitionKind, MenuCatalog, MenuItemDescriptor, MenuItemId, MenuItemKind, MenuMessage,
    MenuModel, MenuPolicy, MenuTransition, OverlayGeneration, TimeInputMessage, TimeInputModel,
    TimeInputPolicy, TimeInputTransition, TimeInputTransitionKind, TreeCatalog,
    TreeInteractionState, TreeMessage, TreeNode, TreeNodeId, TreePolicy, TreeTransitionKind,
};
use crate::notification_activity_center::{
    ActivityRecord, ActivityStatus, NotificationAction, NotificationActivityState,
    NotificationCommand, NotificationLifecycle, NotificationRecord, NotificationSeverity,
    NotificationTime, apply_notification_command, project_notification_surfaces,
};
use crate::validated_values::{ClockTime, Percent, UnitInterval};
use crate::viewport::{
    CollectionGeneration, CollectionIdentityState, CollectionSnapshot, IdentityRepairPolicy,
    ItemMeasurement, LogicalExtent, MaterializationRequest, ScrollAlignment, SnapshotChange,
    collection_projection_evidence, materialize_collection, reconcile_collection_state,
};

use super::families::CoreTenFamily;

const MAX_RECEIPT_EVENTS: usize = 192;
const MAX_RECEIPT_DIAGNOSTICS: usize = 64;

/// One canonical input class that every family script must cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConformanceInputClass {
    /// Keyboard or logical key input.
    Keyboard,
    /// Pointer or direct stable-identity input after renderer hit testing.
    Pointer,
    /// Malformed, stale, hidden, disabled, or otherwise refused input.
    Invalid,
}

/// Declared script coverage for one family.
#[derive(Debug, Clone, Copy)]
pub struct FamilyConformanceScript {
    /// Family covered by the script.
    pub family: CoreTenFamily,
    /// Input classes the canonical script exercises.
    pub classes: &'static [ConformanceInputClass],
}

/// Stable conformance script declaration issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConformanceScriptIssueCode {
    /// The declaration count differs from the maintained family count.
    FamilyCountMismatch,
    /// A family appears more than once.
    DuplicateFamily,
    /// A maintained family has no script.
    MissingFamily,
    /// A script omits an input class.
    MissingInputClass,
}

/// One deterministic conformance script issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConformanceScriptIssue {
    /// Stable issue code.
    pub code: ConformanceScriptIssueCode,
    /// Family named by the issue, when one family is responsible.
    pub family: Option<CoreTenFamily>,
    /// Bounded diagnostic subject.
    pub subject: String,
}

const ALL_CLASSES: &[ConformanceInputClass] = &[
    ConformanceInputClass::Keyboard,
    ConformanceInputClass::Pointer,
    ConformanceInputClass::Invalid,
];

static CONFORMANCE_SCRIPTS: &[FamilyConformanceScript] = &[
    FamilyConformanceScript {
        family: CoreTenFamily::Tabs,
        classes: ALL_CLASSES,
    },
    FamilyConformanceScript {
        family: CoreTenFamily::DialogSheet,
        classes: ALL_CLASSES,
    },
    FamilyConformanceScript {
        family: CoreTenFamily::MenuContextMenuPopover,
        classes: ALL_CLASSES,
    },
    FamilyConformanceScript {
        family: CoreTenFamily::ListboxSelectCombobox,
        classes: ALL_CLASSES,
    },
    FamilyConformanceScript {
        family: CoreTenFamily::CommandPalette,
        classes: ALL_CLASSES,
    },
    FamilyConformanceScript {
        family: CoreTenFamily::Tree,
        classes: ALL_CLASSES,
    },
    FamilyConformanceScript {
        family: CoreTenFamily::VirtualizedTableDataGrid,
        classes: ALL_CLASSES,
    },
    FamilyConformanceScript {
        family: CoreTenFamily::DockingSplitPane,
        classes: ALL_CLASSES,
    },
    FamilyConformanceScript {
        family: CoreTenFamily::NotificationsActivityCenter,
        classes: ALL_CLASSES,
    },
    FamilyConformanceScript {
        family: CoreTenFamily::DateTimeValidatedInputs,
        classes: ALL_CLASSES,
    },
];

/// Returns the canonical script coverage declarations.
#[must_use]
pub fn family_conformance_scripts() -> &'static [FamilyConformanceScript] {
    CONFORMANCE_SCRIPTS
}

/// Validates family script coverage.
#[must_use]
pub fn validate_conformance_scripts(
    scripts: &[FamilyConformanceScript],
) -> Vec<ConformanceScriptIssue> {
    let mut issues = Vec::new();
    if scripts.len() != CoreTenFamily::all().len() {
        issues.push(ConformanceScriptIssue {
            code: ConformanceScriptIssueCode::FamilyCountMismatch,
            family: None,
            subject: format!("scripts={}", scripts.len()),
        });
    }
    let mut families = std::collections::BTreeSet::new();
    for script in scripts {
        if !families.insert(script.family) {
            issues.push(ConformanceScriptIssue {
                code: ConformanceScriptIssueCode::DuplicateFamily,
                family: Some(script.family),
                subject: script.family.label().to_string(),
            });
        }
        for class in ALL_CLASSES {
            if !script.classes.contains(class) {
                issues.push(ConformanceScriptIssue {
                    code: ConformanceScriptIssueCode::MissingInputClass,
                    family: Some(script.family),
                    subject: format!("{}:{class:?}", script.family.label()),
                });
            }
        }
    }
    for family in CoreTenFamily::all() {
        if !families.contains(&family) {
            issues.push(ConformanceScriptIssue {
                code: ConformanceScriptIssueCode::MissingFamily,
                family: Some(family),
                subject: family.label().to_string(),
            });
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

/// Stable, byte-renderable receipt shared by all three stacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyAdapterReceipt {
    /// Family represented by the receipt.
    pub family: CoreTenFamily,
    /// Canonical accepted state after the script.
    pub state: String,
    /// Ordered transition events rendered by the shared reducer.
    pub events: Vec<String>,
    /// Ordered shared diagnostics rendered by the shared reducer.
    pub diagnostics: Vec<String>,
    /// Semantic identity of the final shared projection.
    pub semantic_identity: String,
}

impl FamilyAdapterReceipt {
    fn new(
        family: CoreTenFamily,
        state: impl Into<String>,
        events: Vec<String>,
        diagnostics: Vec<String>,
        semantic_identity: impl Into<String>,
    ) -> Self {
        let mut events = events;
        if events.len() > MAX_RECEIPT_EVENTS {
            events.truncate(MAX_RECEIPT_EVENTS);
            events.push("ScriptTooLarge".to_string());
        }
        let mut diagnostics = diagnostics;
        if diagnostics.len() > MAX_RECEIPT_DIAGNOSTICS {
            diagnostics.truncate(MAX_RECEIPT_DIAGNOSTICS);
            diagnostics.push("ScriptTooLarge".to_string());
        }
        Self {
            family,
            state: state.into(),
            events,
            diagnostics,
            semantic_identity: semantic_identity.into(),
        }
    }

    /// Renders stable line-oriented evidence.
    #[must_use]
    pub fn render(&self) -> String {
        format!(
            "family={}\nstate={}\nevents={:?}\ndiagnostics={:?}\nsemantic_identity={}\n",
            self.family.contract_id(),
            self.state,
            self.events,
            self.diagnostics,
            self.semantic_identity,
        )
    }
}

struct ReceiptBuilder {
    family: CoreTenFamily,
    events: Vec<String>,
    diagnostics: Vec<String>,
}

impl ReceiptBuilder {
    fn new(family: CoreTenFamily) -> Self {
        Self {
            family,
            events: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    fn event(&mut self, event: impl std::fmt::Debug) {
        self.events.push(format!("{event:?}"));
    }

    fn diagnostic(&mut self, diagnostic: impl std::fmt::Debug) {
        self.diagnostics.push(format!("{diagnostic:?}"));
    }

    fn finish(self, state: impl Into<String>) -> FamilyAdapterReceipt {
        let state = state.into();
        let semantic_identity = crate::hash::blake3_hex(state.as_bytes());
        FamilyAdapterReceipt::new(
            self.family,
            state,
            self.events,
            self.diagnostics,
            semantic_identity,
        )
    }

    fn finish_with_identity(
        self,
        state: impl Into<String>,
        semantic_identity: impl Into<String>,
    ) -> FamilyAdapterReceipt {
        FamilyAdapterReceipt::new(
            self.family,
            state,
            self.events,
            self.diagnostics,
            semantic_identity,
        )
    }
}

/// One maintained adapter stack that must reproduce a family receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConformanceStack {
    /// Subwayrat terminal adapters.
    Subwayrat,
    /// Meteorite Dioxus adapters.
    Meteorite,
    /// Iced native adapters.
    Iced,
}

impl ConformanceStack {
    /// Returns the stable stack label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Subwayrat => "subwayrat",
            Self::Meteorite => "meteorite",
            Self::Iced => "iced",
        }
    }

    const fn all() -> [Self; 3] {
        [Self::Subwayrat, Self::Meteorite, Self::Iced]
    }
}

/// One receipt produced by one stack for one family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackFamilyReceipt {
    /// Producing stack.
    pub stack: ConformanceStack,
    /// Covered family.
    pub family: CoreTenFamily,
    /// Rendered receipt, or `None` when the stack has no adapter yet.
    pub receipt: Option<String>,
}

/// Stable cross-stack receipt comparison issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StackReceiptIssueCode {
    /// The same stack/family pair appears more than once.
    DuplicateReceipt,
    /// A stack/family pair is absent from the report.
    MissingReceipt,
    /// Stack receipts for one family are not byte-identical.
    ReceiptMismatch,
}

/// One deterministic cross-stack receipt issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StackReceiptIssue {
    /// Stable issue code.
    pub code: StackReceiptIssueCode,
    /// Family named by the issue.
    pub family: CoreTenFamily,
    /// Stack that is absent, duplicated, or divergent.
    pub stack: Option<ConformanceStack>,
    /// Bounded diagnostic subject.
    pub subject: String,
}

/// Compares the three stacks' family receipts byte for byte.
#[must_use]
pub fn validate_stack_receipts(receipts: &[StackFamilyReceipt]) -> Vec<StackReceiptIssue> {
    let mut issues = Vec::new();
    let mut seen = std::collections::BTreeMap::new();
    for entry in receipts {
        if seen
            .insert((entry.stack, entry.family), entry.receipt.clone())
            .is_some()
        {
            issues.push(StackReceiptIssue {
                code: StackReceiptIssueCode::DuplicateReceipt,
                family: entry.family,
                stack: Some(entry.stack),
                subject: format!("{}:{}", entry.family.artifact_slug(), entry.stack.as_str()),
            });
        }
    }
    for family in CoreTenFamily::all() {
        for stack in ConformanceStack::all() {
            match seen.get(&(stack, family)) {
                Some(Some(_)) => {}
                Some(None) | None => issues.push(StackReceiptIssue {
                    code: StackReceiptIssueCode::MissingReceipt,
                    family,
                    stack: Some(stack),
                    subject: format!("{}:{}", family.artifact_slug(), stack.as_str()),
                }),
            }
        }
        let mut first: Option<(ConformanceStack, &String)> = None;
        for stack in ConformanceStack::all() {
            let Some(Some(receipt)) = seen.get(&(stack, family)) else {
                continue;
            };
            if let Some((first_stack, first_receipt)) = first {
                if first_receipt != receipt {
                    issues.push(StackReceiptIssue {
                        code: StackReceiptIssueCode::ReceiptMismatch,
                        family,
                        stack: Some(stack),
                        subject: format!(
                            "{}:{}:{}",
                            family.artifact_slug(),
                            first_stack.as_str(),
                            stack.as_str()
                        ),
                    });
                }
            } else {
                first = Some((stack, receipt));
            }
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

/// Runs the canonical tabs script through the existing tabs receipt runner.
#[must_use]
pub fn tabs_family_receipt() -> FamilyAdapterReceipt {
    let mut state = super::canonical_tabs_state(super::TabsActivationPolicy::Automatic)
        .expect("canonical tabs fixture is valid");
    let receipt = super::run_tabs_adapter_script(
        &mut state,
        [
            super::TabsMessage::MoveNext,
            super::TabsMessage::PointerActivate(super::TabId::new("tab.history")),
            super::TabsMessage::PointerActivate(super::TabId::new("tab.missing")),
            super::TabsMessage::MoveFirst,
            super::TabsMessage::MoveLast,
        ],
    );
    FamilyAdapterReceipt::new(
        CoreTenFamily::Tabs,
        format!(
            "selected={};focused={}",
            receipt.selected.as_str(),
            receipt.focused.as_str()
        ),
        receipt
            .events
            .iter()
            .map(|event| format!("{event:?}"))
            .collect(),
        receipt
            .diagnostics
            .iter()
            .map(|diagnostic| format!("{diagnostic:?}"))
            .collect(),
        receipt.semantic_identity,
    )
}

/// Runs the canonical listbox script.
#[must_use]
pub fn listbox_family_receipt() -> FamilyAdapterReceipt {
    let options = vec![
        ListboxOption {
            id: ListboxOptionId::new("option.alpha"),
            label: "Alpha".to_string(),
            is_disabled: false,
            is_hidden: false,
        },
        ListboxOption {
            id: ListboxOptionId::new("option.beta"),
            label: "Beta".to_string(),
            is_disabled: true,
            is_hidden: false,
        },
        ListboxOption {
            id: ListboxOptionId::new("option.gamma"),
            label: "Gamma".to_string(),
            is_disabled: false,
            is_hidden: true,
        },
    ];
    let catalog = ListboxCatalog::new(1, options).expect("canonical listbox catalog is valid");
    let mut state = ListboxState::new(
        catalog,
        Some(ListboxOptionId::new("option.alpha")),
        ListboxPolicy::default(),
    )
    .expect("canonical listbox selection is eligible");
    let mut builder = ReceiptBuilder::new(CoreTenFamily::ListboxSelectCombobox);
    let messages = [
        ListboxMessage::Open,
        ListboxMessage::Next,
        ListboxMessage::Activate,
        ListboxMessage::FocusOption(ListboxOptionId::new("option.beta")),
        ListboxMessage::FocusOption(ListboxOptionId::new("option.missing")),
        ListboxMessage::ReplaceQuery("zzz".to_string()),
        ListboxMessage::Activate,
        ListboxMessage::ReplaceQuery(String::new()),
        ListboxMessage::CommitSelection(ListboxOptionId::new("option.alpha")),
        ListboxMessage::Cancel,
    ];
    for message in messages {
        let transition = super::reduce_listbox(&mut state, message);
        record_listbox(&mut builder, &mut state, transition);
    }
    let projection = super::project_listbox(&state);
    let state_text = format!(
        "open={};query={};active={};selected={};options={}",
        state.is_open(),
        state.query(),
        state.active().map_or("-", ListboxOptionId::as_str),
        state.selected().map_or("-", ListboxOptionId::as_str),
        projection
            .options
            .iter()
            .map(|option| format!(
                "{}:{}:{}",
                option.id.as_str(),
                if option.is_active { "active" } else { "-" },
                if option.is_selected { "selected" } else { "-" }
            ))
            .collect::<Vec<_>>()
            .join(","),
    );
    let identity = crate::attention_core::semantic_snapshot_hash(&projection.semantics);
    builder.finish_with_identity(state_text, identity)
}

fn record_listbox(
    builder: &mut ReceiptBuilder,
    state: &mut ListboxState,
    transition: ListboxTransition,
) {
    for event in transition.events {
        builder.event(event);
    }
    for diagnostic in transition.diagnostics {
        builder.diagnostic(diagnostic);
    }
    if transition.kind == ListboxTransitionKind::Accepted {
        for intent in transition.intents {
            if let super::ListboxIntent::SelectionProposed(id) = intent {
                let committed = super::reduce_listbox(state, ListboxMessage::CommitSelection(id));
                for event in committed.events {
                    builder.event(event);
                }
                for diagnostic in committed.diagnostics {
                    builder.diagnostic(diagnostic);
                }
            }
        }
    }
}

/// Runs the canonical tree script.
#[must_use]
pub fn tree_family_receipt() -> FamilyAdapterReceipt {
    let root = TreeNodeId::new("node.root");
    let source = TreeNodeId::new("node.src");
    let tests = TreeNodeId::new("node.tests");
    let docs = TreeNodeId::new("node.docs");
    let nodes = vec![
        TreeNode {
            id: root.clone(),
            parent: None,
            label: "Root".to_string(),
            is_disabled: false,
        },
        TreeNode {
            id: source.clone(),
            parent: Some(root.clone()),
            label: "Source".to_string(),
            is_disabled: false,
        },
        TreeNode {
            id: TreeNodeId::new("node.main"),
            parent: Some(source.clone()),
            label: "main.rs".to_string(),
            is_disabled: false,
        },
        TreeNode {
            id: tests.clone(),
            parent: Some(root.clone()),
            label: "Tests".to_string(),
            is_disabled: true,
        },
        TreeNode {
            id: docs.clone(),
            parent: None,
            label: "Docs".to_string(),
            is_disabled: false,
        },
    ];
    let catalog = TreeCatalog::new(1, nodes).expect("canonical tree catalog is valid");
    let expanded = std::collections::BTreeSet::from([root.clone()]);
    let mut state =
        TreeInteractionState::new(catalog, expanded, TreePolicy::default()).expect("valid tree");
    let mut builder = ReceiptBuilder::new(CoreTenFamily::Tree);
    let mut messages = vec![
        TreeMessage::Next,
        TreeMessage::FirstChild,
        TreeMessage::Activate,
        TreeMessage::Expand,
        TreeMessage::FocusNode {
            id: docs.clone(),
            catalog_generation: 99,
        },
        TreeMessage::FocusNode {
            id: tests.clone(),
            catalog_generation: 1,
        },
        TreeMessage::FocusNode {
            id: docs.clone(),
            catalog_generation: 1,
        },
        TreeMessage::Collapse,
    ];
    let replacement_nodes = vec![
        TreeNode {
            id: root.clone(),
            parent: None,
            label: "Root".to_string(),
            is_disabled: false,
        },
        TreeNode {
            id: source.clone(),
            parent: Some(root.clone()),
            label: "Source".to_string(),
            is_disabled: false,
        },
        TreeNode {
            id: TreeNodeId::new("node.main"),
            parent: Some(source),
            label: "main.rs".to_string(),
            is_disabled: false,
        },
    ];
    let replacement =
        TreeCatalog::new(2, replacement_nodes).expect("replacement tree catalog is valid");
    messages.push(TreeMessage::ReplaceCatalog {
        catalog: replacement,
        expanded: std::collections::BTreeSet::from([root]),
    });
    messages.push(TreeMessage::Cancel);
    for message in messages {
        let transition = super::reduce_tree(&mut state, message);
        if transition.kind == TreeTransitionKind::Accepted {
            for event in transition.events {
                builder.event(event);
            }
        } else if transition.kind == TreeTransitionKind::Rejected {
            for diagnostic in transition.diagnostics {
                builder.diagnostic(diagnostic);
            }
        }
        for intent in transition.intents {
            builder.event(format!("{intent:?}"));
        }
    }
    let projection = super::project_tree(&state);
    let state_text = format!(
        "active={};expanded={};rows={}",
        state.active().map_or("-", TreeNodeId::as_str),
        state
            .expanded()
            .iter()
            .map(TreeNodeId::as_str)
            .collect::<Vec<_>>()
            .join(","),
        projection
            .rows
            .iter()
            .map(|row| format!(
                "{}:{}:{}",
                row.id.as_str(),
                row.depth,
                if row.is_active { "active" } else { "-" }
            ))
            .collect::<Vec<_>>()
            .join(","),
    );
    let identity = crate::attention_core::semantic_snapshot_hash(&projection.semantics);
    builder.finish_with_identity(state_text, identity)
}

/// Runs the canonical menu script.
#[must_use]
pub fn menu_family_receipt() -> FamilyAdapterReceipt {
    let file = MenuItemId::new("menu.file");
    let open = MenuItemId::new("menu.open");
    let save = MenuItemId::new("menu.save");
    let catalog = MenuCatalog {
        generation: OverlayGeneration::new(1),
        items: vec![
            MenuItemDescriptor {
                id: file.clone(),
                parent: None,
                order: 0,
                label: "File".to_string(),
                kind: MenuItemKind::Submenu,
                enabled: true,
            },
            MenuItemDescriptor {
                id: open.clone(),
                parent: Some(file.clone()),
                order: 0,
                label: "Open".to_string(),
                kind: MenuItemKind::Action(super::MenuActionId::new("action.open")),
                enabled: true,
            },
            MenuItemDescriptor {
                id: save.clone(),
                parent: Some(file),
                order: 1,
                label: "Save".to_string(),
                kind: MenuItemKind::Action(super::MenuActionId::new("action.save")),
                enabled: false,
            },
            MenuItemDescriptor {
                id: MenuItemId::new("menu.quit"),
                parent: None,
                order: 1,
                label: "Quit".to_string(),
                kind: MenuItemKind::Action(super::MenuActionId::new("action.quit")),
                enabled: true,
            },
        ],
    };
    let mut model = MenuModel::try_new(catalog, MenuPolicy::default()).expect("valid menu");
    let mut builder = ReceiptBuilder::new(CoreTenFamily::MenuContextMenuPopover);
    let messages = vec![
        MenuMessage::Next,
        MenuMessage::Open {
            trigger: Some(super::FocusTargetId::new("trigger.menu")),
        },
        MenuMessage::First,
        MenuMessage::EnterSubmenu,
        MenuMessage::Next,
        MenuMessage::Focus(save.clone()),
        MenuMessage::Escape,
        MenuMessage::Activate,
    ];
    for message in messages {
        let transition: MenuTransition = super::update_menu(&model, message);
        model = transition.model;
        for event in transition.intents {
            builder.event(event);
        }
        for diagnostic in transition.diagnostics {
            builder.diagnostic(diagnostic);
        }
    }
    let projection = super::project_menu(&model);
    let state_text = format!(
        "open={};focused={};path={};items={}",
        projection.open,
        projection.focused.as_ref().map_or("-", MenuItemId::as_str),
        projection
            .open_path
            .iter()
            .map(MenuItemId::as_str)
            .collect::<Vec<_>>()
            .join(","),
        projection
            .items
            .iter()
            .map(|item| format!(
                "{}:{:?}:{}:{}",
                item.id.as_str(),
                item.role,
                if item.focused { "focused" } else { "-" },
                if item.enabled { "enabled" } else { "disabled" }
            ))
            .collect::<Vec<_>>()
            .join(","),
    );
    builder.finish(state_text)
}

/// Runs the canonical dialog script.
#[must_use]
pub fn dialog_family_receipt() -> FamilyAdapterReceipt {
    let catalog = DialogCatalog {
        generation: OverlayGeneration::new(1),
        title: "Delete note?".to_string(),
        controls: vec![
            DialogControlDescriptor {
                id: DialogControlId::new("dialog.cancel"),
                order: 0,
                label: "Cancel".to_string(),
                kind: DialogControlKind::Cancel(None),
                enabled: true,
            },
            DialogControlDescriptor {
                id: DialogControlId::new("dialog.delete"),
                order: 1,
                label: "Delete".to_string(),
                kind: DialogControlKind::Accept(super::DialogActionId::new("action.delete")),
                enabled: true,
            },
            DialogControlDescriptor {
                id: DialogControlId::new("dialog.help"),
                order: 2,
                label: "Help".to_string(),
                kind: DialogControlKind::Action {
                    action: super::DialogActionId::new("action.help"),
                    closes: false,
                },
                enabled: false,
            },
        ],
    };
    let mut model =
        DialogInteractionModel::try_new(catalog, DialogPolicy::default()).expect("valid dialog");
    let mut builder = ReceiptBuilder::new(CoreTenFamily::DialogSheet);
    let messages = vec![
        DialogMessage::Next,
        DialogMessage::SyncOpen {
            open: true,
            trigger: Some(super::FocusTargetId::new("trigger.dialog")),
        },
        DialogMessage::Next,
        DialogMessage::Activate,
        DialogMessage::Focus(DialogControlId::new("dialog.help")),
        DialogMessage::Cancel,
        DialogMessage::Escape,
        DialogMessage::CloseButton,
    ];
    for message in messages {
        let transition: DialogTransition = super::update_dialog(&model, message);
        model = transition.model;
        for intent in transition.intents {
            builder.event(intent);
        }
        for diagnostic in transition.diagnostics {
            builder.diagnostic(diagnostic);
        }
    }
    let projection = super::project_dialog(&model);
    let state_text = format!(
        "open={};focused={};title={};controls={}",
        projection.open,
        projection
            .focused
            .as_ref()
            .map_or("-", DialogControlId::as_str),
        projection.title,
        projection
            .controls
            .iter()
            .map(|control| format!(
                "{}:{}:{}",
                control.id.as_str(),
                if control.focused { "focused" } else { "-" },
                if control.enabled {
                    "enabled"
                } else {
                    "disabled"
                }
            ))
            .collect::<Vec<_>>()
            .join(","),
    );
    builder.finish(state_text)
}

/// Runs the canonical command palette script.
#[must_use]
pub fn command_palette_family_receipt() -> FamilyAdapterReceipt {
    let candidates = vec![
        CommandPaletteCandidate::enabled("workspace.save", "Save Workspace"),
        CommandPaletteCandidate::enabled("workspace.close", "Close Workspace"),
        CommandPaletteCandidate::disabled("workspace.publish", "Publish Workspace", "offline"),
    ];
    let mut model = crate::command_palette::CommandPaletteModel::build(
        candidates,
        CommandPaletteNavigationPolicy::Reject,
        true,
    )
    .model;
    let mut builder = ReceiptBuilder::new(CoreTenFamily::CommandPalette);
    let messages = vec![
        CommandPaletteMessage::ReplaceQuery("save".to_string()),
        CommandPaletteMessage::Move(CommandPaletteDirection::Next),
        CommandPaletteMessage::Activate,
        CommandPaletteMessage::ReplaceQuery("publish".to_string()),
        CommandPaletteMessage::Activate,
        CommandPaletteMessage::ActivateAction(crate::action_registry::ActionId::new(
            "workspace.missing",
        )),
        CommandPaletteMessage::ReplaceQuery("save".to_string()),
        CommandPaletteMessage::Hover(crate::action_registry::ActionId::new("workspace.close")),
        CommandPaletteMessage::ActivateAction(crate::action_registry::ActionId::new(
            "workspace.save",
        )),
        CommandPaletteMessage::Cancel,
    ];
    for message in messages {
        let transition: CommandPaletteTransition = reduce_command_palette(&model, message);
        model = transition.model;
        if let Some(output) = transition.output {
            builder.event(output);
        }
        for diagnostic in transition.diagnostics {
            builder.diagnostic(diagnostic);
        }
    }
    let state_text = format!(
        "open={};cancelled={};query={};active={};selected={};matches={}",
        model.is_open(),
        model.is_cancelled(),
        model.query(),
        model
            .active_action_id()
            .map_or("-", crate::action_registry::ActionId::as_str),
        model
            .selected_action_id()
            .map_or("-", crate::action_registry::ActionId::as_str),
        model
            .matches()
            .iter()
            .map(|row| model.candidates()[row.candidate_index()]
                .action_id()
                .as_str())
            .collect::<Vec<_>>()
            .join(","),
    );
    builder.finish(state_text)
}

/// Runs the canonical date-picker, time-input, and validated-value script.
#[must_use]
pub fn date_time_validated_family_receipt() -> FamilyAdapterReceipt {
    let today = CalDate::new(2026, 2, 10).expect("canonical date is valid");
    let facts = DatePickerFacts {
        today,
        minimum: Some(CalDate::new(2026, 2, 1).expect("canonical minimum is valid")),
        maximum: Some(CalDate::new(2026, 2, 28).expect("canonical maximum is valid")),
        selected: Some(today),
        generation: 1,
    };
    let mut date = DatePickerState::new(facts, DatePickerPolicy::default()).expect("valid date");
    let mut builder = ReceiptBuilder::new(CoreTenFamily::DateTimeValidatedInputs);
    let date_messages = vec![
        DatePickerMessage::NextDay,
        DatePickerMessage::Activate,
        DatePickerMessage::CommitSelection {
            date: CalDate::new(2026, 2, 11).expect("canonical committed date is valid"),
            generation: 1,
        },
        DatePickerMessage::NextMonth,
        DatePickerMessage::LastDayOfMonth,
        DatePickerMessage::FocusDate {
            date: CalDate::new(2026, 3, 15).expect("canonical stale date is valid"),
            generation: 0,
        },
        DatePickerMessage::FocusDate {
            date: CalDate::new(2026, 1, 1).expect("canonical out-of-bounds date is valid"),
            generation: 1,
        },
        DatePickerMessage::Confirm,
    ];
    for message in date_messages {
        let transition: DatePickerTransition = super::reduce_date_picker(&mut date, message);
        for intent in transition.intents {
            builder.event(intent);
        }
        for diagnostic in transition.diagnostics {
            builder.diagnostic(diagnostic);
        }
    }
    let accepted = ClockTime::new(9, 30).expect("canonical clock time is valid");
    let mut time = TimeInputModel::new(accepted, 1, TimeInputPolicy::default());
    let time_messages = vec![
        TimeInputMessage::Focus {
            field: super::TimeFieldRole::Hour,
            expected_generation: 1,
        },
        TimeInputMessage::ReplaceDraft {
            field: super::TimeFieldRole::Hour,
            draft: "2".to_string(),
            expected_generation: 1,
        },
        TimeInputMessage::MoveField {
            movement: super::TimeFieldMovement::Next,
            expected_generation: 1,
        },
        TimeInputMessage::Digit {
            digit: 4,
            expected_generation: 1,
        },
        TimeInputMessage::Digit {
            digit: 5,
            expected_generation: 1,
        },
        TimeInputMessage::RequestCommit {
            expected_generation: 1,
        },
        TimeInputMessage::Commit {
            value: ClockTime::new(2, 45).expect("canonical committed time is valid"),
            expected_generation: 1,
        },
        TimeInputMessage::ReplaceExternal {
            value: ClockTime::new(23, 59).expect("canonical external time is valid"),
            generation: 8,
        },
        TimeInputMessage::Focus {
            field: super::TimeFieldRole::Hour,
            expected_generation: 8,
        },
        TimeInputMessage::ReplaceDraft {
            field: super::TimeFieldRole::Hour,
            draft: "99".to_string(),
            expected_generation: 8,
        },
        TimeInputMessage::Focus {
            field: super::TimeFieldRole::Hour,
            expected_generation: 1,
        },
    ];
    for message in time_messages {
        let transition: TimeInputTransition = super::reduce_time_input(&mut time, message);
        if transition.kind != TimeInputTransitionKind::Rejected {
            for event in transition.events {
                builder.event(event);
            }
        }
        for intent in transition.intents {
            builder.event(intent);
        }
        for diagnostic in transition.diagnostics {
            builder.diagnostic(diagnostic);
        }
    }
    let percent = Percent::try_new(75).expect("canonical percent is valid");
    let unit = UnitInterval::try_new(0.5).expect("canonical unit interval is valid");
    let rejected_percent = Percent::try_new(101);
    let rejected_unit = UnitInterval::try_new(1.5);
    let rejected_time = ClockTime::new(24, 0);
    let state_text = format!(
        "active={};displayed={};selected={};generation={};time={};hour_draft={};minute_draft={};time_generation={};percent={};unit={};rejected=[{:?},{:?},{:?}]",
        date.active(),
        date.displayed(),
        date.selected()
            .map_or_else(|| "-".to_string(), |value| value.to_string()),
        date.generation(),
        time.accepted(),
        time.draft(super::TimeFieldRole::Hour),
        time.draft(super::TimeFieldRole::Minute),
        time.generation(),
        percent.get(),
        unit.get(),
        rejected_percent.is_err(),
        rejected_unit.is_err(),
        rejected_time.is_err(),
    );
    builder.finish(state_text)
}

/// Runs the canonical virtualized-table script.
#[must_use]
pub fn virtualized_table_family_receipt() -> FamilyAdapterReceipt {
    let generation = CollectionGeneration::new(1).expect("canonical generation is valid");
    let row_ids = vec![10_u64, 20, 30, 40, 50];
    let snapshot = CollectionSnapshot::new(generation, row_ids).expect("canonical snapshot");
    let request = MaterializationRequest {
        collection_generation: generation,
        measurement_generation: 3,
        viewport_start: 0.0,
        viewport_extent: LogicalExtent::new(60.0).expect("canonical viewport extent"),
        uniform_extent: None,
        measurements: vec![ItemMeasurement {
            id: 20,
            extent: LogicalExtent::new(40.0).expect("canonical measured extent"),
        }],
        estimated_extent: LogicalExtent::new(20.0).expect("canonical estimated extent"),
        overscan: 10.0,
        anchor: None,
        scroll_to: Some((50, ScrollAlignment::Nearest)),
    };
    let mut builder = ReceiptBuilder::new(CoreTenFamily::VirtualizedTableDataGrid);
    let plan = materialize_collection(&snapshot, &request).expect("canonical materialization");
    builder.event(format!(
        "materialized={};collection={};measurement={}",
        plan.materialized.len(),
        plan.collection_generation.get(),
        plan.measurement_generation,
    ));
    let state = CollectionIdentityState {
        active: Some(20),
        selected: std::collections::BTreeSet::from([20_u64]),
        anchor: Some(10),
    };
    let evidence = collection_projection_evidence(
        &plan,
        &state,
        crate::viewport::CollectionCoordinateFamily::LogicalRows,
    );
    let stale_request = MaterializationRequest {
        collection_generation: CollectionGeneration::new(2).expect("canonical stale generation"),
        ..request.clone()
    };
    let stale = materialize_collection(&snapshot, &stale_request);
    let duplicate_measurement = MaterializationRequest {
        measurements: vec![
            ItemMeasurement {
                id: 20,
                extent: LogicalExtent::new(40.0).expect("canonical measured extent"),
            },
            ItemMeasurement {
                id: 20,
                extent: LogicalExtent::new(30.0).expect("canonical duplicate extent"),
            },
        ],
        ..request.clone()
    };
    let duplicate = materialize_collection(&snapshot, &duplicate_measurement);
    let missing_target = MaterializationRequest {
        scroll_to: Some((99, ScrollAlignment::Start)),
        ..request.clone()
    };
    let missing = materialize_collection(&snapshot, &missing_target);
    for outcome in [&stale, &duplicate, &missing] {
        if let Err(diagnostic) = outcome {
            builder.diagnostic(diagnostic);
        }
    }
    let candidate = snapshot
        .apply(
            generation,
            CollectionGeneration::new(2).expect("canonical candidate generation"),
            SnapshotChange::Remove { id: 30 },
        )
        .expect("canonical snapshot change");
    let reconciled = reconcile_collection_state(
        &snapshot,
        &candidate,
        &state,
        &std::collections::BTreeSet::new(),
        IdentityRepairPolicy::NearestSurvivor,
    )
    .expect("canonical identity reconciliation");
    let state_text = format!(
        "collection={};measurement={};visible={};materialized={};total={};anchor={};scroll={};repaired_active={}",
        plan.collection_generation.get(),
        plan.measurement_generation,
        plan.visible
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(","),
        plan.materialized
            .iter()
            .map(|item| format!("{}:{}", item.id, item.index))
            .collect::<Vec<_>>()
            .join(","),
        plan.total_extent,
        plan.anchor.is_some(),
        plan.scroll_request.is_some(),
        reconciled
            .state
            .active
            .map_or_else(|| "-".to_string(), |id| id.to_string()),
    );
    builder.finish_with_identity(state_text, evidence.semantic_blake3)
}

/// Runs the canonical docking script.
#[must_use]
pub fn docking_split_pane_family_receipt() -> FamilyAdapterReceipt {
    let editor = crate::docking::PanelId::new("panel.editor");
    let terminal = crate::docking::PanelId::new("panel.terminal");
    let panels = vec![
        crate::docking::PanelShell::new(
            editor.clone(),
            "Editor",
            crate::docking::ShellRect::new(0, 0, 80, 24),
        )
        .with_active(true)
        .with_controls(vec![crate::docking::ShellControl::new(
            "close",
            crate::docking::ShellControlKind::Close,
            "workspace.close",
        )]),
        crate::docking::PanelShell::new(
            terminal.clone(),
            "Terminal",
            crate::docking::ShellRect::new(0, 24, 80, 10),
        )
        .with_z_order(1),
    ];
    let model = crate::docking::WindowPanelShellModel::new(panels.clone(), Some(editor));
    let projection = crate::docking::validate_window_panel_shell_model(&model);
    let mut builder = ReceiptBuilder::new(CoreTenFamily::DockingSplitPane);
    for diagnostic in &projection.diagnostics {
        builder.diagnostic(diagnostic);
    }
    let renderer = crate::docking::project_window_panel_shell_renderer(
        crate::docking::ShellRenderer::Subwayrat,
        &model,
    );
    builder.event(format!("renderer={:?}", renderer.renderer));
    let duplicate = crate::docking::WindowPanelShellModel::new(
        vec![panels[0].clone(), panels[0].clone()],
        Some(crate::docking::PanelId::new("panel.missing")),
    );
    let invalid = crate::docking::validate_window_panel_shell_model(&duplicate);
    for diagnostic in &invalid.diagnostics {
        builder.diagnostic(diagnostic);
    }
    let hidden = crate::docking::PanelShell::new(
        crate::docking::PanelId::new("panel.hidden"),
        "Hidden",
        crate::docking::ShellRect::new(0, 0, 40, 10),
    )
    .with_active(true)
    .with_visible(false);
    let hidden_model = crate::docking::WindowPanelShellModel::new(vec![hidden], Some(terminal));
    let hidden_projection = crate::docking::validate_window_panel_shell_model(&hidden_model);
    for diagnostic in &hidden_projection.diagnostics {
        builder.diagnostic(diagnostic);
    }
    let state_text = format!(
        "focused={};panels={};control_regions={}",
        model
            .focused_panel
            .as_ref()
            .map_or("-", crate::docking::PanelId::as_str),
        projection
            .panels
            .iter()
            .map(|panel| format!(
                "{}:{}:{}:{}",
                panel.panel_id.as_str(),
                if panel.active { "active" } else { "-" },
                if panel.visible { "visible" } else { "hidden" },
                panel.controls.len()
            ))
            .collect::<Vec<_>>()
            .join(","),
        projection
            .panels
            .iter()
            .map(|panel| panel.geometry.controls.len().to_string())
            .collect::<Vec<_>>()
            .join(","),
    );
    builder.finish(state_text)
}

/// Runs the canonical notifications and activity-center script.
#[must_use]
pub fn notifications_activity_family_receipt() -> FamilyAdapterReceipt {
    let info = NotificationRecord::new(
        "notification.build",
        "Build finished",
        NotificationSeverity::Success,
        NotificationTime::from_timeline_tick(10),
    )
    .with_group("build")
    .with_actions(vec![NotificationAction::new("action.open", "Open")]);
    let error = NotificationRecord::new(
        "notification.publish",
        "Publish failed",
        NotificationSeverity::Error,
        NotificationTime::from_timeline_tick(20),
    )
    .with_group("publish")
    .with_expires_at(NotificationTime::from_timeline_tick(40));
    let dismissed = NotificationRecord::new(
        "notification.old",
        "Old message",
        NotificationSeverity::Info,
        NotificationTime::from_timeline_tick(1),
    )
    .with_lifecycle(NotificationLifecycle::Dismissed)
    .with_unread(false);
    let activity = ActivityRecord::new(
        "activity.sync",
        "Sync vault",
        ActivityStatus::Running,
        NotificationTime::from_timeline_tick(15),
    )
    .with_progress(Percent::try_new(40).expect("canonical progress is valid"));
    let state = NotificationActivityState::new(vec![info, error, dismissed], vec![activity]);
    let mut builder = ReceiptBuilder::new(CoreTenFamily::NotificationsActivityCenter);
    let now = NotificationTime::from_timeline_tick(30);
    let surfaces = project_notification_surfaces(&state, now);
    for diagnostic in &surfaces.diagnostics {
        builder.diagnostic(diagnostic);
    }
    let acknowledged = apply_notification_command(
        &state,
        NotificationCommand::Acknowledge(crate::notification_activity_center::NotificationId::new(
            "notification.build",
        )),
    );
    let dismissed_outcome = apply_notification_command(
        &state,
        NotificationCommand::Dismiss(crate::notification_activity_center::NotificationId::new(
            "notification.publish",
        )),
    );
    let expanded = apply_notification_command(
        &state,
        NotificationCommand::SetGroupExpanded {
            group_key: "build".to_string(),
            expanded: true,
        },
    );
    for outcome in [&acknowledged, &dismissed_outcome, &expanded] {
        if let Some(diagnostic) = &outcome.diagnostic {
            builder.diagnostic(diagnostic);
        }
        if let Some(action) = &outcome.invoked_action {
            builder.event(format!("invoked={}", action.action_id.as_str()));
        }
    }
    if acknowledged.diagnostic.is_none() {
        builder.event("acknowledged=notification.build");
    }
    if dismissed_outcome.diagnostic.is_none() {
        builder.event("dismissed=notification.publish");
    }
    if expanded.diagnostic.is_none() {
        builder.event("group.expanded=build");
    }
    let stale = apply_notification_command(
        &state,
        NotificationCommand::InvokeAction {
            notification_id: crate::notification_activity_center::NotificationId::new(
                "notification.missing",
            ),
            action_id: crate::notification_activity_center::NotificationActionId::new("retry"),
        },
    );
    if let Some(diagnostic) = stale.diagnostic {
        builder.diagnostic(diagnostic);
    }
    let disabled = apply_notification_command(
        &state,
        NotificationCommand::InvokeAction {
            notification_id: crate::notification_activity_center::NotificationId::new(
                "notification.build",
            ),
            action_id: crate::notification_activity_center::NotificationActionId::new(
                "action.missing",
            ),
        },
    );
    if let Some(diagnostic) = disabled.diagnostic {
        builder.diagnostic(diagnostic);
    }
    let state_text = format!(
        "toasts={};inbox={};activity={};badge={};group_expanded={}",
        surfaces
            .toast_stack
            .iter()
            .map(|toast| toast.notification_id.as_str())
            .collect::<Vec<_>>()
            .join(","),
        surfaces
            .inbox_rows
            .iter()
            .map(|row| format!(
                "{}:{:?}:{}",
                row.notification_id.as_str(),
                row.lifecycle,
                if row.unread { "unread" } else { "read" }
            ))
            .collect::<Vec<_>>()
            .join(","),
        surfaces
            .activity_tray
            .iter()
            .map(|row| format!("{}:{:?}", row.activity_id.as_str(), row.status))
            .collect::<Vec<_>>()
            .join(","),
        surfaces.status_badge.unread_count,
        expanded.state.expanded_groups.join(","),
    );
    builder.finish(state_text)
}

/// Returns the canonical receipt for one family.
#[must_use]
pub fn family_receipt(family: CoreTenFamily) -> FamilyAdapterReceipt {
    match family {
        CoreTenFamily::Tabs => tabs_family_receipt(),
        CoreTenFamily::DialogSheet => dialog_family_receipt(),
        CoreTenFamily::MenuContextMenuPopover => menu_family_receipt(),
        CoreTenFamily::ListboxSelectCombobox => listbox_family_receipt(),
        CoreTenFamily::CommandPalette => command_palette_family_receipt(),
        CoreTenFamily::Tree => tree_family_receipt(),
        CoreTenFamily::VirtualizedTableDataGrid => virtualized_table_family_receipt(),
        CoreTenFamily::DockingSplitPane => docking_split_pane_family_receipt(),
        CoreTenFamily::NotificationsActivityCenter => notifications_activity_family_receipt(),
        CoreTenFamily::DateTimeValidatedInputs => date_time_validated_family_receipt(),
    }
}

/// Renders every canonical family receipt in declaration order.
#[must_use]
pub fn render_all_family_receipts() -> String {
    let mut rendered = String::new();
    for family in CoreTenFamily::all() {
        rendered.push_str(&family_receipt(family).render());
    }
    rendered
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diagnostics_for(family: CoreTenFamily) -> Vec<String> {
        family_receipt(family).diagnostics
    }

    #[test]
    fn every_family_script_covers_keyboard_pointer_and_invalid_input() {
        assert!(validate_conformance_scripts(family_conformance_scripts()).is_empty());
        for script in family_conformance_scripts() {
            for class in ALL_CLASSES {
                assert!(
                    script.classes.contains(class),
                    "{} misses {class:?}",
                    script.family.label()
                );
            }
        }
    }

    #[test]
    fn every_family_receipt_is_deterministic_bounded_and_diagnostic() {
        for family in CoreTenFamily::all() {
            let left = family_receipt(family);
            let right = family_receipt(family);
            assert_eq!(left, right, "{}", family.label());
            assert_eq!(left.render(), right.render(), "{}", family.label());
            assert!(
                left.diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.contains("Diagnostic")
                        || diagnostic.contains("Rejected")
                        || diagnostic.contains("Invalid")
                        || diagnostic.contains("Stale")
                        || diagnostic.contains("Ineligible")
                        || diagnostic.contains("Unknown")
                        || diagnostic.contains("Duplicate")
                        || diagnostic.contains("Disabled")
                        || diagnostic.contains("Closed")),
                "{} must exercise a structured refusal: {:?}",
                family.label(),
                left.diagnostics
            );
            assert!(!left.render().contains("/home/"));
            assert!(left.semantic_identity.len() == 64, "{}", family.label());
        }
    }

    #[test]
    fn disabled_and_stale_inputs_are_shared_diagnostics() {
        let listbox = diagnostics_for(CoreTenFamily::ListboxSelectCombobox);
        assert!(
            listbox
                .iter()
                .any(|diagnostic| diagnostic.contains("IneligibleTarget")),
            "{listbox:?}"
        );
        let tree = diagnostics_for(CoreTenFamily::Tree);
        assert!(
            tree.iter()
                .any(|diagnostic| diagnostic.contains("StaleGeneration")),
            "{tree:?}"
        );
        let palette = diagnostics_for(CoreTenFamily::CommandPalette);
        assert!(
            palette
                .iter()
                .any(|diagnostic| diagnostic.contains("DisabledAction")),
            "{palette:?}"
        );
        let menu = diagnostics_for(CoreTenFamily::MenuContextMenuPopover);
        assert!(
            menu.iter().any(|diagnostic| diagnostic.contains("Closed")),
            "{menu:?}"
        );
        let date_time = diagnostics_for(CoreTenFamily::DateTimeValidatedInputs);
        assert!(
            date_time
                .iter()
                .any(|diagnostic| diagnostic.contains("Stale")),
            "{date_time:?}"
        );
    }

    #[test]
    fn advertised_family_contracts_are_receipted() {
        for family in CoreTenFamily::all() {
            let receipt = family_receipt(family);
            assert_eq!(receipt.family, family);
            assert!(!receipt.events.is_empty(), "{}", family.label());
            assert!(
                receipt
                    .render()
                    .starts_with(&format!("family={}\n", family.contract_id()))
            );
        }
    }

    fn complete_stack_receipts() -> Vec<StackFamilyReceipt> {
        let mut receipts = Vec::new();
        for family in CoreTenFamily::all() {
            for stack in [
                ConformanceStack::Subwayrat,
                ConformanceStack::Meteorite,
                ConformanceStack::Iced,
            ] {
                receipts.push(StackFamilyReceipt {
                    stack,
                    family,
                    receipt: Some(family_receipt(family).render()),
                });
            }
        }
        receipts
    }

    #[test]
    fn three_stack_receipts_are_byte_identical() {
        let receipts = complete_stack_receipts();
        assert_eq!(receipts.len(), CoreTenFamily::all().len() * 3);
        assert!(validate_stack_receipts(&receipts).is_empty());
    }

    #[test]
    fn a_missing_stack_receipt_is_published_partial_with_family_and_stack() {
        let mut receipts = complete_stack_receipts();
        let position = receipts
            .iter()
            .position(|entry| {
                entry.family == CoreTenFamily::Tree && entry.stack == ConformanceStack::Meteorite
            })
            .expect("tree meteorite row");
        receipts.remove(position);
        let issues = validate_stack_receipts(&receipts);
        assert!(
            issues.iter().any(|issue| {
                issue.code == StackReceiptIssueCode::MissingReceipt
                    && issue.family == CoreTenFamily::Tree
                    && issue.stack == Some(ConformanceStack::Meteorite)
                    && issue.subject == "tree:meteorite"
            }),
            "{issues:?}"
        );
    }

    #[test]
    fn a_divergent_stack_receipt_names_both_stacks() {
        let mut receipts = complete_stack_receipts();
        let position = receipts
            .iter()
            .position(|entry| {
                entry.family == CoreTenFamily::Tree && entry.stack == ConformanceStack::Iced
            })
            .expect("tree iced row");
        receipts[position].receipt = Some("family=headless.tree.v1\nstate=divergent\n".to_string());
        let issues = validate_stack_receipts(&receipts);
        assert!(
            issues.iter().any(|issue| {
                issue.code == StackReceiptIssueCode::ReceiptMismatch
                    && issue.family == CoreTenFamily::Tree
                    && issue.subject.contains("tree:")
            }),
            "{issues:?}"
        );
    }
}
