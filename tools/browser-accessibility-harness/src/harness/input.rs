fn validate_matrix(bytes: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "matrix.invalid-utf8".to_string())?;
    let mut lines = text.lines();
    if lines.next() != Some("fact\tbrowser_observation\tstatus\treason\tnext_action") {
        return Err("matrix.invalid-header".to_string());
    }
    let mut rows = 0_usize;
    let mut facts = BTreeSet::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let columns = line.split('\t').collect::<Vec<_>>();
        if columns.len() != 5 {
            return Err("matrix.invalid-row".to_string());
        }
        if columns[0].is_empty() || columns[1].is_empty() || !facts.insert(columns[0]) {
            return Err("matrix.invalid-fact".to_string());
        }
        let status = columns[2];
        if !matches!(
            status,
            "direct"
                | "transformed"
                | "omitted-by-design"
                | "unsupported"
                | "volatile-unreliable"
                | "untested"
        ) {
            return Err("matrix.invalid-status".to_string());
        }
        if status == "direct" && !DIRECT_BROWSER_FACTS.contains(&columns[0]) {
            return Err("matrix.unsupported-direct-claim".to_string());
        }
        if status != "direct" && (columns[3].is_empty() || columns[4].is_empty()) {
            return Err("matrix.missing-reason-or-next-action".to_string());
        }
        rows = rows.saturating_add(1);
    }
    if rows != REQUIRED_MATRIX_FACTS.len()
        || REQUIRED_MATRIX_FACTS
            .iter()
            .any(|fact| !facts.contains(fact))
    {
        return Err("matrix.incomplete".to_string());
    }
    Ok(())
}

const DIRECT_BROWSER_FACTS: &[&str] = &[
    "role.dialog",
    "role.menu",
    "role.menu-item",
    "role.tree",
    "role.tree-item",
    "role.heading",
    "role.progress",
    "role.status",
    "name.aria-label",
    "state.disabled",
    "state.selected.tree-item",
    "state.expanded",
    "value.range",
    "collection.level.tree-item",
    "focus.join",
    "live.polite-structure",
];

const REQUIRED_MATRIX_FACTS: &[&str] = &[
    "role.application",
    "role.dialog",
    "role.menu",
    "role.menu-item",
    "role.tree",
    "role.tree-item",
    "role.heading",
    "role.description",
    "role.group",
    "role.button",
    "role.progress",
    "role.status",
    "role.list-box",
    "role.option",
    "role.tab-list",
    "role.tab",
    "role.tab-panel",
    "name.aria-label",
    "name.labelled-by",
    "property.description",
    "state.disabled",
    "state.hidden",
    "state.selected.tree-item",
    "state.selected.menu-item",
    "state.checked",
    "state.expanded",
    "state.current",
    "state.required",
    "state.invalid",
    "value.range",
    "value.text",
    "collection.level.tree-item",
    "collection.position",
    "collection.set-size",
    "relation.labelled-by",
    "relation.described-by",
    "relation.owns",
    "relation.controls",
    "collection.reading-order",
    "action.activate",
    "action.increment",
    "action.decrement",
    "action.expand",
    "action.collapse",
    "action.dismiss",
    "action.select",
    "action.focus",
    "action.set-value",
    "focus.join",
    "live.polite-structure",
    "live.assertive-structure",
    "live.atomic",
    "live.relevant",
    "live.delivery",
];
fn validate_manifest(manifest: &Value) -> Result<(), String> {
    if manifest["schema"] != "meteorite-browser-accessibility-manifest-v1" {
        return Err("manifest.unsupported-schema".to_string());
    }
    let fixtures = manifest["fixtures"]
        .as_array()
        .ok_or_else(|| "manifest.fixtures-missing".to_string())?;
    let mut fixture_ids = BTreeSet::new();
    let mut semantic_keys = BTreeSet::new();
    let mut count = 0_usize;
    let mut relation_count = 0_usize;
    let mut text_bytes = 0_usize;
    for fixture in fixtures {
        let fixture_id = fixture["fixture_id"]
            .as_str()
            .ok_or_else(|| "manifest.fixture-id-missing".to_string())?;
        if !fixture_id.starts_with("accessibility.") || !fixture_ids.insert(fixture_id) {
            return Err("manifest.fixture-id-invalid".to_string());
        }
        if fixture["generation"].as_u64().is_none() || !is_content_hash(&fixture["semantic_hash"]) {
            return Err("manifest.semantic-identity-invalid".to_string());
        }
        let nodes = fixture["nodes"]
            .as_array()
            .ok_or_else(|| "manifest.nodes-missing".to_string())?;
        let ids = nodes
            .iter()
            .map(|node| {
                node["id"]
                    .as_str()
                    .ok_or_else(|| "manifest.node-id-missing".to_string())
            })
            .collect::<Result<BTreeSet<_>, _>>()?;
        if ids.len() != nodes.len() {
            return Err("manifest.node-id-duplicate".to_string());
        }
        let parents = nodes
            .iter()
            .map(|node| {
                let id = node["id"]
                    .as_str()
                    .ok_or_else(|| "manifest.node-id-missing".to_string())?;
                Ok((id, node["parent"].as_str()))
            })
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        for node in nodes {
            let id = node["id"]
                .as_str()
                .ok_or_else(|| "manifest.node-id-missing".to_string())?;
            if id.is_empty() {
                return Err("manifest.node-id-invalid".to_string());
            }
            let semantic_key = format!("{fixture_id}:{id}");
            if !semantic_keys.insert(semantic_key) {
                return Err("manifest.semantic-key-duplicate".to_string());
            }
            if let Some(parent) = node["parent"].as_str()
                && (parent == id || !ids.contains(parent))
            {
                return Err("manifest.parent-invalid".to_string());
            }
            let role = node["role"]
                .as_str()
                .ok_or_else(|| "manifest.role-missing".to_string())?;
            if !matches!(
                role,
                "application"
                    | "dialog"
                    | "menu"
                    | "menuitem"
                    | "tree"
                    | "treeitem"
                    | "heading"
                    | "group"
                    | "button"
                    | "progressbar"
                    | "status"
                    | "tablist"
                    | "tab"
                    | "tabpanel"
            ) {
                return Err("manifest.role-unsupported".to_string());
            }
            let attributes = node["attributes"]
                .as_object()
                .ok_or_else(|| "manifest.attributes-missing".to_string())?;
            for relation in [
                "aria-labelledby",
                "aria-describedby",
                "aria-owns",
                "aria-controls",
            ] {
                if let Some(targets) = attributes.get(relation).and_then(Value::as_str) {
                    if targets.trim().is_empty()
                        || targets
                            .split_whitespace()
                            .any(|target| !ids.contains(target))
                    {
                        return Err("manifest.relationship-invalid".to_string());
                    }
                    relation_count =
                        relation_count.saturating_add(targets.split_whitespace().count());
                }
            }
            for field in ["name", "description"] {
                if let Some(text) = node[field].as_str() {
                    text_bytes = text_bytes.saturating_add(text.len());
                } else if !node[field].is_null() {
                    return Err("manifest.text-invalid".to_string());
                }
            }
        }
        for id in &ids {
            let mut current = *id;
            let mut visited = BTreeSet::new();
            let mut depth = 0_usize;
            while let Some(parent) = parents.get(current).copied().flatten() {
                if !visited.insert(current) {
                    return Err("manifest.parent-cycle".to_string());
                }
                depth = depth.saturating_add(1);
                if depth > MAX_DEPTH {
                    return Err("manifest.depth-bound".to_string());
                }
                current = parent;
            }
        }
        count = count.saturating_add(nodes.len());
    }
    if count == 0 || count > MAX_NODES {
        return Err("manifest.node-bound".to_string());
    }
    if text_bytes > MAX_TEXT_BYTES {
        return Err("manifest.text-bound".to_string());
    }
    if relation_count > MAX_RELATIONS {
        return Err("manifest.relation-bound".to_string());
    }
    Ok(())
}

fn is_content_hash(value: &Value) -> bool {
    value.as_str().is_some_and(|hash| {
        hash.len() == 64
            && hash
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    })
}

fn validate_browser_identity(identity: &Value) -> Result<(), String> {
    if identity["product"] != PINNED_BROWSER_PRODUCT {
        return Err("browser.product-mismatch".to_string());
    }
    if identity["protocolVersion"] != PINNED_PROTOCOL_VERSION {
        return Err("browser.protocol-mismatch".to_string());
    }
    Ok(())
}
