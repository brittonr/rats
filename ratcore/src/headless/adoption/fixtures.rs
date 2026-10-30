/// Returns the reviewed component-family inventory used by documentation and tests.
#[must_use]
pub fn built_in_headless_inventory() -> Vec<super::model::HeadlessComponentInventoryRow> {
    vec![
        conforming_tabs_row("ratcore"),
        adapter_tabs_row("meteorite"),
        adapter_tabs_row("subwayrat"),
        iced_adapter_row(
            "headless.tabs.v1",
            "headless-tabs.iced.v1",
            IcedSemantics::Mapped,
        ),
        iced_adapter_row(
            "headless.date-picker.v1",
            "headless-date-picker.iced.v1",
            IcedSemantics::Mapped,
        ),
        iced_adapter_row(
            "headless.time-input.v1",
            "headless-time-input.iced.v1",
            IcedSemantics::NoSharedSnapshot,
        ),
        iced_adapter_row(
            "headless.tree.v1",
            "headless-tree.iced.v1",
            IcedSemantics::Mapped,
        ),
        iced_adapter_row(
            "headless.listbox.v1",
            "headless-listbox.iced.v1",
            IcedSemantics::Mapped,
        ),
        iced_adapter_row(
            "headless.menu.v1",
            "headless-menu.iced.v1",
            IcedSemantics::NoSharedSnapshot,
        ),
        iced_adapter_row(
            "headless.dialog.v1",
            "headless-dialog.iced.v1",
            IcedSemantics::NoSharedSnapshot,
        ),
        incomplete_row(IncompleteRow {
            component_id: "headless.command-palette.v1",
            owner: "ratcore",
            classification: super::model::HeadlessComponentClassification::Candidate,
            reason: None,
            next_action: "add named parts and semantic-tree association evidence",
        }),
        incomplete_row(IncompleteRow {
            component_id: "headless.overlay-positioning.v1",
            owner: "renderers",
            classification: super::model::HeadlessComponentClassification::RendererOwned,
            reason: Some("placement depends on renderer measurement and viewport geometry"),
            next_action: "retain renderer ownership and share only accepted dismissal intents",
        }),
        incomplete_row(IncompleteRow {
            component_id: "headless.date-picker.v1",
            owner: "renderers",
            classification: super::model::HeadlessComponentClassification::IntentionallyDivergent,
            reason: Some("terminal and browser date entry expose different interaction strengths"),
            next_action: "review calendar selection separately from physical entry widgets",
        }),
        incomplete_row(IncompleteRow {
            component_id: "headless.listbox.v1",
            owner: "workspace",
            classification: super::model::HeadlessComponentClassification::Blocked,
            reason: None,
            next_action: "first reconcile existing select and searchable-select authorities",
        }),
    ]
}

fn conforming_tabs_row(owner: &str) -> super::model::HeadlessComponentInventoryRow {
    super::model::HeadlessComponentInventoryRow {
        component_id: "headless.tabs.v1".to_string(),
        owner: owner.to_string(),
        classification: super::model::HeadlessComponentClassification::Conforming
            .as_str()
            .to_string(),
        reason: None,
        next_action: None,
        capabilities: direct_capabilities(owner),
    }
}

fn direct_capabilities(owner: &str) -> Vec<super::model::HeadlessCapabilityEntry> {
    super::model::HeadlessComponentCapability::all()
        .into_iter()
        .map(|capability| super::model::HeadlessCapabilityEntry {
            capability,
            support: super::model::HeadlessCapabilitySupport::Direct,
            evidence: Some(format!("headless-tabs.{owner}.v1")),
            reason: None,
            next_action: None,
        })
        .collect()
}

fn adapter_tabs_row(owner: &str) -> super::model::HeadlessComponentInventoryRow {
    super::model::HeadlessComponentInventoryRow {
        component_id: "headless.tabs.v1".to_string(),
        owner: owner.to_string(),
        classification: super::model::HeadlessComponentClassification::Conforming
            .as_str()
            .to_string(),
        reason: None,
        next_action: None,
        capabilities: adapter_capabilities(owner),
    }
}

fn adapter_capabilities(owner: &str) -> Vec<super::model::HeadlessCapabilityEntry> {
    super::model::HeadlessComponentCapability::all()
        .into_iter()
        .map(|capability| super::model::HeadlessCapabilityEntry {
            capability,
            support: super::model::HeadlessCapabilitySupport::Direct,
            evidence: Some(
                if capability == super::model::HeadlessComponentCapability::Focus {
                    format!("mounted-tabs.{owner}.v1")
                } else {
                    format!("headless-tabs.{owner}.v1")
                },
            ),
            reason: None,
            next_action: None,
        })
        .collect()
}

/// Inventory owner of the Iced adapters in the `iced-widgets` package.
const ICED_OWNER: &str = "iced";
const ICED_FOCUS_REASON: &str = "roving focus is shared state drawn as a focus ring, but no mounted native-window receipt proves keyboard focus reaching it";
const ICED_FOCUS_NEXT_ACTION: &str =
    "add a mounted native-window focus receipt for each claimed windowing path";
const ICED_SEMANTICS_REASON: &str = "the shared projection carries named parts but no semantic snapshot, so the Iced projection has nothing to map, and Iced 0.14 has no accessibility API";
const ICED_SEMANTICS_NEXT_ACTION: &str = "add a shared semantic snapshot to the Ratcore projection and expose it through the Iced semantic projection with its explicit non-native limitation";
const ICED_MAPPED_ROW_NEXT_ACTION: &str =
    "close the partial focus cell with a mounted native-window focus receipt";
const ICED_UNMAPPED_ROW_NEXT_ACTION: &str = "close the partial cells: a mounted native-window focus receipt and a shared semantic snapshot for the Iced projection";

/// Whether a family's shared projection carries a semantic snapshot for Iced to map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IcedSemantics {
    /// The projection carries a snapshot that the Iced semantic projection maps by identity.
    Mapped,
    /// The projection has named parts but no snapshot, so there is nothing to map yet.
    NoSharedSnapshot,
}

/// Builds one Iced adapter row graded by the evidence that exists.
///
/// Keyboard, pointer, dynamic replacement, and fixtures are direct because the
/// adapter tests exercise them through a real Iced interface loop. Physical
/// focus is partial for every family, so every row is a candidate rather than
/// conforming: focus stays partial until a mounted native-window receipt closes
/// it the way the Subwayrat and Meteorite rows are closed. Semantics is direct
/// where the shared projection carries a snapshot that the Iced projection maps,
/// and partial where it does not.
fn iced_adapter_row(
    component_id: &str,
    evidence: &str,
    semantics: IcedSemantics,
) -> super::model::HeadlessComponentInventoryRow {
    super::model::HeadlessComponentInventoryRow {
        component_id: component_id.to_string(),
        owner: ICED_OWNER.to_string(),
        classification: super::model::HeadlessComponentClassification::Candidate
            .as_str()
            .to_string(),
        reason: None,
        next_action: Some(
            match semantics {
                IcedSemantics::Mapped => ICED_MAPPED_ROW_NEXT_ACTION,
                IcedSemantics::NoSharedSnapshot => ICED_UNMAPPED_ROW_NEXT_ACTION,
            }
            .to_string(),
        ),
        capabilities: super::model::HeadlessComponentCapability::all()
            .into_iter()
            .map(|capability| {
                let gap = iced_gap(capability, semantics);
                super::model::HeadlessCapabilityEntry {
                    capability,
                    support: if gap.is_some() {
                        super::model::HeadlessCapabilitySupport::Partial
                    } else {
                        super::model::HeadlessCapabilitySupport::Direct
                    },
                    evidence: Some(evidence.to_string()),
                    reason: gap.map(|(reason, _)| reason.to_string()),
                    next_action: gap.map(|(_, next_action)| next_action.to_string()),
                }
            })
            .collect(),
    }
}

/// Returns the reason and next action for a capability the Iced adapters do not yet evidence.
fn iced_gap(
    capability: super::model::HeadlessComponentCapability,
    semantics: IcedSemantics,
) -> Option<(&'static str, &'static str)> {
    match capability {
        super::model::HeadlessComponentCapability::Focus => {
            Some((ICED_FOCUS_REASON, ICED_FOCUS_NEXT_ACTION))
        }
        super::model::HeadlessComponentCapability::Semantics
            if semantics == IcedSemantics::NoSharedSnapshot =>
        {
            Some((ICED_SEMANTICS_REASON, ICED_SEMANTICS_NEXT_ACTION))
        }
        super::model::HeadlessComponentCapability::Semantics
        | super::model::HeadlessComponentCapability::Keyboard
        | super::model::HeadlessComponentCapability::Pointer
        | super::model::HeadlessComponentCapability::DynamicCollection
        | super::model::HeadlessComponentCapability::Fixtures => None,
    }
}

#[derive(Debug, Clone, Copy)]
struct IncompleteRow<'a> {
    component_id: &'a str,
    owner: &'a str,
    classification: super::model::HeadlessComponentClassification,
    reason: Option<&'a str>,
    next_action: &'a str,
}

fn incomplete_row(input: IncompleteRow<'_>) -> super::model::HeadlessComponentInventoryRow {
    super::model::HeadlessComponentInventoryRow {
        component_id: input.component_id.to_string(),
        owner: input.owner.to_string(),
        classification: input.classification.as_str().to_string(),
        reason: input.reason.map(str::to_string),
        next_action: Some(input.next_action.to_string()),
        capabilities: Vec::new(),
    }
}
