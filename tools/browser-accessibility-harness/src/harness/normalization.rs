fn normalize_ax_node(
    key: &str,
    expected: &Value,
    expected_nodes: &[Value],
    result: &Value,
    allowlist: &BTreeSet<String>,
    total_text: &mut usize,
) -> Result<Value, String> {
    let node = result["nodes"]
        .as_array()
        .and_then(|nodes| nodes.first())
        .ok_or_else(|| format!("accessibility.tree-missing:{key}"))?;
    let ignored = node["ignored"].as_bool().unwrap_or(false);
    let expected_hidden = expected["attributes"]["aria-hidden"] == "true";
    if expected_hidden && !ignored {
        return Err(format!("accessibility.hidden-node-exposed:{key}"));
    }
    if !expected_hidden && ignored {
        return Err(format!("accessibility.unexpected-ignored:{key}"));
    }
    let role = ax_value(node.get("role"));
    if !ignored && role.as_deref() != expected["role"].as_str() {
        return Err(format!("accessibility.role-mismatch:{key}"));
    }
    let name = ax_value(node.get("name"));
    let description = ax_value(node.get("description"));
    for text in [name.as_ref(), description.as_ref()].into_iter().flatten() {
        *total_text = total_text.saturating_add(text.len());
        if *total_text > MAX_TEXT_BYTES || !allowlist.contains(text) {
            return Err(format!("privacy.unexpected-text:{key}"));
        }
    }
    if !ignored {
        let expected_name =
            expected_accessible_text(expected, expected_nodes, "aria-labelledby", "name");
        if expected_name
            .as_deref()
            .is_some_and(|value| name.as_deref() != Some(value))
        {
            return Err(format!("accessibility.name-mismatch:{key}"));
        }
        let expected_description =
            expected_accessible_text(expected, expected_nodes, "aria-describedby", "description");
        if expected_description
            .as_deref()
            .is_some_and(|value| description.as_deref() != Some(value))
        {
            return Err(format!("accessibility.description-mismatch:{key}"));
        }
    }
    let properties = normalized_properties(node);
    if !ignored {
        verify_required_properties(key, expected, &properties)?;
    }
    Ok(json!({
        "semantic_key": key,
        "semantic_id": expected["id"],
        "ignored": ignored,
        "role": role,
        "name": name,
        "description": description,
        "properties": properties,
    }))
}

fn expected_accessible_text(
    expected: &Value,
    expected_nodes: &[Value],
    relation: &str,
    fallback_field: &str,
) -> Option<String> {
    let related = expected["attributes"][relation].as_str().map(|targets| {
        targets
            .split_whitespace()
            .filter_map(|target| {
                expected_nodes
                    .iter()
                    .find(|node| node["id"] == target)
                    .and_then(|node| node["name"].as_str())
            })
            .collect::<Vec<_>>()
            .join(" ")
    });
    related
        .filter(|text| !text.is_empty())
        .or_else(|| expected[fallback_field].as_str().map(ToString::to_string))
}

fn normalized_properties(node: &Value) -> BTreeMap<String, Value> {
    const ALLOWED: &[&str] = &[
        "disabled",
        "selected",
        "checked",
        "expanded",
        "required",
        "invalid",
        "valuemin",
        "valuemax",
        "valuenow",
        "valuetext",
        "level",
        "posinset",
        "setsize",
        "focused",
        "live",
        "atomic",
        "relevant",
    ];
    let mut properties = node["properties"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|property| {
            let name = property["name"].as_str()?;
            ALLOWED
                .contains(&name)
                .then(|| (name.to_string(), property["value"]["value"].clone()))
        })
        .collect::<BTreeMap<_, _>>();
    if let Some(value) = node.get("value").and_then(|entry| entry.get("value")) {
        properties.insert("valuenow".to_string(), value.clone());
    }
    properties
}

fn verify_required_properties(
    key: &str,
    expected: &Value,
    observed: &BTreeMap<String, Value>,
) -> Result<(), String> {
    const REQUIRED: &[(&str, &str)] = &[
        ("aria-disabled", "disabled"),
        ("aria-expanded", "expanded"),
        ("aria-checked", "checked"),
        ("aria-required", "required"),
        ("aria-invalid", "invalid"),
        ("aria-valuemin", "valuemin"),
        ("aria-valuemax", "valuemax"),
        ("aria-valuenow", "valuenow"),
        ("aria-valuetext", "valuetext"),
    ];
    if expected["attributes"].get("aria-level").is_some() && expected["role"] == "treeitem" {
        let level = observed
            .get("level")
            .ok_or_else(|| format!("accessibility.property-missing:{key}:level"))?;
        if !equivalent_value(&expected["attributes"]["aria-level"], level) {
            return Err(format!("accessibility.property-mismatch:{key}:level"));
        }
    }
    if expected["attributes"].get("aria-selected").is_some()
        && matches!(expected["role"].as_str(), Some("treeitem" | "tab"))
    {
        let selected = observed
            .get("selected")
            .ok_or_else(|| format!("accessibility.property-missing:{key}:selected"))?;
        if !equivalent_value(&expected["attributes"]["aria-selected"], selected) {
            return Err(format!("accessibility.property-mismatch:{key}:selected"));
        }
    }
    for (aria, property) in REQUIRED {
        let Some(expected_value) = expected["attributes"].get(*aria) else {
            continue;
        };
        let Some(observed_value) = observed.get(*property) else {
            return Err(format!("accessibility.property-missing:{key}:{property}"));
        };
        if !equivalent_value(expected_value, observed_value) {
            return Err(format!("accessibility.property-mismatch:{key}:{property}"));
        }
    }
    Ok(())
}

fn equivalent_value(expected: &Value, observed: &Value) -> bool {
    let expected = expected.as_str().unwrap_or_default();
    match observed {
        Value::Bool(value) => expected == value.to_string(),
        Value::Number(value) => expected == value.to_string(),
        Value::String(value) => expected == value,
        _ => false,
    }
}

fn ax_value(value: Option<&Value>) -> Option<String> {
    value?.get("value")?.as_str().map(ToString::to_string)
}

fn fixture_text_allowlist(manifest: &Value) -> Result<BTreeSet<String>, String> {
    let mut allowed = BTreeSet::new();
    allowed.insert(String::new());
    for fixture in manifest["fixtures"]
        .as_array()
        .ok_or_else(|| "manifest.fixtures-missing".to_string())?
    {
        for node in fixture["nodes"]
            .as_array()
            .ok_or_else(|| "manifest.nodes-missing".to_string())?
        {
            for field in ["name", "description", "live_region"] {
                if let Some(text) = node[field].as_str() {
                    allowed.insert(text.to_string());
                }
            }
        }
    }
    Ok(allowed)
}
