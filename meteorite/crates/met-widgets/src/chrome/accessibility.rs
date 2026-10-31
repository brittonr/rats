//! Meteorite-owned DOM accessibility projection.

/// Checked Meteorite DOM semantic projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomSemanticProjection {
    /// DOM-facing node metadata; empty when validation rejects the snapshot.
    pub nodes: Vec<DomSemanticNode>,
    /// Shared semantic validation diagnostics.
    pub issues: Vec<ratcore::focus::SemanticIssue>,
}

/// DOM accessibility metadata for one shared semantic node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomSemanticNode {
    /// Stable shared node identity used for relationships and event routing.
    pub id: ratcore::focus::SemanticNodeId,
    /// Checked DOM role.
    pub role: String,
    /// DOM accessibility attributes excluding renderer geometry.
    pub attributes: std::collections::BTreeMap<String, String>,
    /// Shared semantic actions eligible for DOM event mapping.
    pub actions: Vec<ratcore::focus::SemanticAction>,
    /// Optional live-region text.
    pub live_region: Option<String>,
}

/// Projects a valid shared snapshot into Meteorite-owned DOM metadata.
#[must_use]
pub fn project_dom_semantics(snapshot: &ratcore::focus::SemanticSnapshot) -> DomSemanticProjection {
    let validation = ratcore::focus::validate_semantic_snapshot(snapshot, None);
    if !validation.is_valid() {
        return DomSemanticProjection {
            nodes: Vec::new(),
            issues: validation.issues,
        };
    }
    DomSemanticProjection {
        nodes: snapshot.nodes.iter().map(project_node).collect(),
        issues: Vec::new(),
    }
}

fn project_node(node: &ratcore::focus::SemanticNode) -> DomSemanticNode {
    let mut attributes = node_attributes(node);
    let live_region = insert_announcement(&mut attributes, node.announcement.as_ref());
    DomSemanticNode {
        id: node.id.clone(),
        role: dom_role(node.role).to_string(),
        attributes,
        actions: node.actions.keys().copied().collect(),
        live_region,
    }
}

fn node_attributes(node: &ratcore::focus::SemanticNode) -> std::collections::BTreeMap<String, String> {
    let mut attributes = descriptive_attributes(node);
    insert_state_attributes(&mut attributes, node);
    insert_collection(&mut attributes, node.collection);
    insert_value(&mut attributes, node.value.as_ref());
    insert_relations(&mut attributes, node);
    attributes
}

fn descriptive_attributes(node: &ratcore::focus::SemanticNode) -> std::collections::BTreeMap<String, String> {
    let mut attributes = std::collections::BTreeMap::new();
    if !node.name.is_empty() {
        attributes.insert("aria-label".to_string(), node.name.clone());
    }
    if let Some(description) = &node.description {
        attributes.insert("aria-description".to_string(), description.clone());
    }
    attributes
}

fn insert_state_attributes(
    attributes: &mut std::collections::BTreeMap<String, String>,
    node: &ratcore::focus::SemanticNode,
) {
    insert_bool(attributes, "aria-disabled", node.state.is_disabled());
    insert_bool(attributes, "aria-hidden", node.state.is_hidden());
    insert_optional_bool(attributes, "aria-selected", node.state.selected);
    insert_optional_bool(attributes, "aria-expanded", node.state.expanded);
    insert_optional_checked(attributes, node.state.checked);
    insert_bool(attributes, "aria-required", node.state.is_required());
    insert_bool(attributes, "aria-invalid", node.state.is_invalid());
    if let Some(current) = node.state.current {
        // `aria-current` takes true/false/page/step/location/date/time; there is no
        // "item" token, so a plain current item is `true`.
        let token = match current {
            ratcore::focus::SemanticCurrent::Item => "true",
            ratcore::focus::SemanticCurrent::Page => "page",
            ratcore::focus::SemanticCurrent::Step => "step",
        };
        attributes.insert("aria-current".to_string(), token.to_string());
    }
}

fn insert_bool(attributes: &mut std::collections::BTreeMap<String, String>, name: &str, is_present: bool) {
    if is_present {
        attributes.insert(name.to_string(), "true".to_string());
    }
}

fn insert_optional_bool(attributes: &mut std::collections::BTreeMap<String, String>, name: &str, value: Option<bool>) {
    if let Some(value) = value {
        attributes.insert(name.to_string(), value.to_string());
    }
}

fn insert_optional_checked(
    attributes: &mut std::collections::BTreeMap<String, String>,
    value: Option<ratcore::focus::SemanticChecked>,
) {
    if let Some(value) = value {
        let text = match value {
            ratcore::focus::SemanticChecked::False => "false",
            ratcore::focus::SemanticChecked::True => "true",
            ratcore::focus::SemanticChecked::Mixed => "mixed",
        };
        attributes.insert("aria-checked".to_string(), text.to_string());
    }
}

fn insert_collection(
    attributes: &mut std::collections::BTreeMap<String, String>,
    collection: Option<ratcore::focus::SemanticCollection>,
) {
    if let Some(collection) = collection {
        attributes.insert("aria-level".to_string(), collection.level.to_string());
        attributes.insert("aria-posinset".to_string(), collection.position.to_string());
        attributes.insert("aria-setsize".to_string(), collection.set_size.to_string());
    }
}

fn insert_value(
    attributes: &mut std::collections::BTreeMap<String, String>,
    value: Option<&ratcore::focus::SemanticValue>,
) {
    match value {
        Some(ratcore::focus::SemanticValue::Text(text)) => {
            attributes.insert("aria-valuetext".to_string(), text.clone());
        }
        Some(ratcore::focus::SemanticValue::Range(range)) => {
            attributes.insert("aria-valuemin".to_string(), range.minimum.to_string());
            attributes.insert("aria-valuemax".to_string(), range.maximum.to_string());
            attributes.insert("aria-valuenow".to_string(), range.current.to_string());
        }
        None => {}
    }
}

fn insert_relations(attributes: &mut std::collections::BTreeMap<String, String>, node: &ratcore::focus::SemanticNode) {
    for (kind, name) in relation_mappings() {
        let targets = relation_targets(node, kind);
        if !targets.is_empty() {
            attributes.insert(name.to_string(), targets);
        }
    }
}

fn relation_targets(node: &ratcore::focus::SemanticNode, kind: ratcore::focus::SemanticRelationKind) -> String {
    node.relations
        .iter()
        .filter(|relation| relation.kind == kind)
        .map(|relation| relation.target.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

const fn relation_mappings() -> [(ratcore::focus::SemanticRelationKind, &'static str); 4] {
    [
        (ratcore::focus::SemanticRelationKind::Owns, "aria-owns"),
        (ratcore::focus::SemanticRelationKind::Controls, "aria-controls"),
        (ratcore::focus::SemanticRelationKind::LabelledBy, "aria-labelledby"),
        (ratcore::focus::SemanticRelationKind::DescribedBy, "aria-describedby"),
    ]
}

fn insert_announcement(
    attributes: &mut std::collections::BTreeMap<String, String>,
    announcement: Option<&ratcore::focus::SemanticAnnouncement>,
) -> Option<String> {
    announcement.map(|announcement| {
        let politeness = match announcement.politeness {
            ratcore::focus::SemanticPoliteness::Polite => "polite",
            ratcore::focus::SemanticPoliteness::Assertive => "assertive",
        };
        attributes.insert("aria-live".to_string(), politeness.to_string());
        announcement.message.clone()
    })
}

const fn dom_role(role: ratcore::focus::SemanticRole) -> &'static str {
    match role {
        ratcore::focus::SemanticRole::Application => "application",
        ratcore::focus::SemanticRole::Dialog => "dialog",
        ratcore::focus::SemanticRole::Menu => "menu",
        ratcore::focus::SemanticRole::MenuItem => "menuitem",
        ratcore::focus::SemanticRole::Tree => "tree",
        ratcore::focus::SemanticRole::TreeItem => "treeitem",
        ratcore::focus::SemanticRole::Heading => "heading",
        ratcore::focus::SemanticRole::Description | ratcore::focus::SemanticRole::Group => "group",
        ratcore::focus::SemanticRole::Grid => "grid",
        ratcore::focus::SemanticRole::GridCell => "gridcell",
        ratcore::focus::SemanticRole::Button => "button",
        ratcore::focus::SemanticRole::Progress => "progressbar",
        ratcore::focus::SemanticRole::Status => "status",
        ratcore::focus::SemanticRole::Listbox => "listbox",
        ratcore::focus::SemanticRole::Option => "option",
        ratcore::focus::SemanticRole::TabList => "tablist",
        ratcore::focus::SemanticRole::Tab => "tab",
        ratcore::focus::SemanticRole::TabPanel => "tabpanel",
    }
}

#[cfg(test)]
mod tests;
