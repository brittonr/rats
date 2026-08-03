struct BrowserRuntimeCapture {
    browser_identity: Value,
    fixtures: Vec<Value>,
    rejected_diagnostic: String,
}

fn capture_browser_runtime(
    cdp: &mut Cdp,
    manifest: &Value,
) -> Result<BrowserRuntimeCapture, String> {
    let browser_identity = cdp.call("Browser.getVersion", json!({}))?;
    validate_browser_identity(&browser_identity)?;
    cdp.call("Runtime.enable", json!({}))?;
    cdp.call("DOM.enable", json!({}))?;
    cdp.call("Accessibility.enable", json!({}))?;
    wait_for_readiness(cdp)?;
    validate_portability_interaction(cdp)?;
    let rejected_diagnostic = validate_failure_shell(cdp)?;
    validate_fixture_metadata(cdp, manifest)?;
    let focused_key = focus_first_linked_node(cdp, manifest)?;
    let document = cdp.call("DOM.getDocument", json!({"depth": 0}))?;
    let root_node_id = document["root"]["nodeId"]
        .as_u64()
        .ok_or_else(|| "dom.root-missing".to_string())?;
    let allowlist = fixture_text_allowlist(manifest)?;
    let fixtures = capture_fixtures(cdp, root_node_id, manifest, &allowlist, &focused_key)?;
    Ok(BrowserRuntimeCapture {
        browser_identity,
        fixtures,
        rejected_diagnostic,
    })
}

fn validate_portability_interaction(cdp: &mut Cdp) -> Result<(), String> {
    cdp.call(
        "Runtime.evaluate",
        json!({
            "expression": "document.querySelector('[data-portability-interaction=activate]')?.click()",
            "returnByValue": true
        }),
    )?;
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let result = cdp.call(
            "Runtime.evaluate",
            json!({
                "expression": "document.querySelector('[data-portability-status=true]')?.textContent",
                "returnByValue": true
            }),
        )?;
        if result["result"]["value"].as_str() == Some("activated") {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("fixture.interaction-timeout".to_string());
        }
        thread::sleep(POLL);
    }
}

fn capture_fixtures(
    cdp: &mut Cdp,
    root_node_id: u64,
    manifest: &Value,
    allowlist: &BTreeSet<String>,
    focused_key: &str,
) -> Result<Vec<Value>, String> {
    let mut total_text = 0_usize;
    manifest["fixtures"]
        .as_array()
        .ok_or_else(|| "manifest.fixtures-missing".to_string())?
        .iter()
        .map(|fixture| {
            let fixture_id = fixture["fixture_id"]
                .as_str()
                .ok_or_else(|| "manifest.fixture-id".to_string())?;
            let expected_nodes = fixture["nodes"]
                .as_array()
                .ok_or_else(|| "manifest.nodes-missing".to_string())?;
            let nodes = expected_nodes
                .iter()
                .map(|expected| {
                    let id = expected["id"]
                        .as_str()
                        .ok_or_else(|| "manifest.node-id".to_string())?;
                    let key = format!("{fixture_id}:{id}");
                    let selector = format!(
                        "[data-semantic-key={}]",
                        serde_json::to_string(&key).unwrap_or_default()
                    );
                    let query = cdp.call(
                        "DOM.querySelectorAll",
                        json!({"nodeId": root_node_id, "selector": selector}),
                    )?;
                    let node_ids = query["nodeIds"]
                        .as_array()
                        .ok_or_else(|| format!("correlation.invalid:{key}"))?;
                    if node_ids.len() != 1 {
                        return Err(format!("correlation.non-unique:{key}"));
                    }
                    let node_id = node_ids[0]
                        .as_u64()
                        .filter(|id| *id != 0)
                        .ok_or_else(|| format!("correlation.missing:{key}"))?;
                    let result = cdp.call(
                        "Accessibility.getPartialAXTree",
                        json!({"nodeId": node_id, "fetchRelatives": false}),
                    )?;
                    let observed = normalize_ax_node(
                        &key,
                        expected,
                        expected_nodes,
                        &result,
                        allowlist,
                        &mut total_text,
                    )?;
                    if key == focused_key && observed["properties"]["focused"] != Value::Bool(true)
                    {
                        return Err(format!("accessibility.focus-missing:{key}"));
                    }
                    Ok(observed)
                })
                .collect::<Result<Vec<_>, String>>()?;
            Ok(json!({
                "fixture_id": fixture_id,
                "generation": fixture["generation"],
                "semantic_hash": fixture["semantic_hash"],
                "nodes": nodes,
            }))
        })
        .collect()
}
