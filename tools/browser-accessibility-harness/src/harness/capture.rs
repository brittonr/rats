struct BrowserRuntimeCapture {
    browser_identity: Value,
    fixtures: Vec<Value>,
    mounted_tabs: Value,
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
    let mounted_tabs = validate_mounted_tabs(cdp)?;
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
        mounted_tabs,
        rejected_diagnostic,
    })
}

fn validate_mounted_tabs(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-runtime-fixture')?.dataset.mountedTabsReady === 'true'",
    )?;
    evaluate_mounted_tabs(
        cdp,
        "document.querySelector('[data-mounted-tab-id=\"tab.overview\"]')?.focus()",
    )?;
    let initial = mounted_tabs_facts(cdp)?;
    if initial["generation"].as_u64() != Some(1)
        || initial["selected"] != "tab.overview"
        || initial["focused"] != "tab.overview"
        || initial["active"] != "tab.overview"
    {
        return Err("mounted-tabs.initial-state-mismatch".to_string());
    }

    dispatch_mounted_key(cdp, "ArrowRight", "ArrowRight", 39)?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsFocused === 'tab.details' && document.activeElement?.dataset.mountedTabId === 'tab.details'",
    )?;
    let manual = mounted_tabs_facts(cdp)?;
    if manual["selected"] != "tab.overview" || manual["focused"] != "tab.details" {
        return Err("mounted-tabs.manual-selection-mutated".to_string());
    }

    dispatch_mounted_key(cdp, "Enter", "Enter", 13)?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsSelected === 'tab.details'",
    )?;
    click_mounted_tabs(cdp, "[data-mounted-tab-id=\"tab.history\"]")?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsSelected === 'tab.history' && document.activeElement?.dataset.mountedTabId === 'tab.history'",
    )?;
    let accepted = mounted_tabs_facts(cdp)?;
    if accepted["focused"] != "tab.history"
        || accepted["transitions"]
            != "focus-changed,selection-proposed,selection-committed,focus-changed,selection-proposed,selection-committed"
        || !accepted["semantic_hash"]
            .as_str()
            .is_some_and(|hash| hash.len() == 64)
    {
        return Err("mounted-tabs.production-order-mismatch".to_string());
    }

    let generation = accepted["generation"]
        .as_u64()
        .ok_or_else(|| "mounted-tabs.generation-missing".to_string())?;
    dispatch_mounted_key(cdp, "ArrowUp", "ArrowUp", 38)?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsTransitions?.endsWith('rejected')",
    )?;
    let rejected = mounted_tabs_facts(cdp)?;
    if rejected["generation"].as_u64() != Some(generation)
        || rejected["selected"] != "tab.history"
        || rejected["focused"] != "tab.history"
    {
        return Err("mounted-tabs.rejection-mutated-state".to_string());
    }

    click_mounted_tabs(cdp, "#mounted-tabs-cleanup")?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-cleanup-marker')?.dataset.mountedTabsCleanup === 'pass' && !document.querySelector('[data-mounted-tab-id]')",
    )?;
    click_mounted_tabs(cdp, "#mounted-tabs-remount")?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsSelected === 'tab.overview' && document.querySelector('#mounted-tabs-runtime-fixture')?.dataset.mountedTabsLifecycle === 'remounted'",
    )?;
    click_mounted_tabs(cdp, "#mounted-tabs-cleanup")?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-cleanup-marker')?.dataset.mountedTabsCleanup === 'pass'",
    )?;

    Ok(json!({
        "schema": "rats.mounted-tabs.browser.v1",
        "scenario": "tabs.horizontal-manual.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "meteorite-tabs-adapter.v1",
        "delivery": "browser-automation",
        "initial_generation": 1,
        "final_generation": generation,
        "selected": "tab.history",
        "focused": "tab.history",
        "transition_order": "focus-proposal-commit",
        "semantic_hash": accepted["semantic_hash"],
        "focus_observation": "dom-active-element",
        "disabled_hidden_skip": "pass",
        "manual_selection_preserved": "pass",
        "rejected_input_preserved": "pass",
        "remount": "pass",
        "cleanup": "pass"
    }))
}

fn mounted_tabs_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_tabs(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-tabs-production-path');return {generation:Number(root?.dataset.mountedTabsGeneration),selected:root?.dataset.mountedTabsSelected,focused:root?.dataset.mountedTabsFocused,semantic_hash:root?.dataset.mountedTabsSemanticHash,transitions:root?.dataset.mountedTabsTransitions,active:document.activeElement?.dataset.mountedTabId??'none'}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-tabs.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-tabs.facts-invalid".to_string())
}

fn evaluate_mounted_tabs(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-tabs.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_tabs(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_tabs(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err("mounted-tabs.marker-timeout".to_string())
}

fn dispatch_mounted_key(
    cdp: &mut Cdp,
    key: &str,
    code: &str,
    virtual_key: u16,
) -> Result<(), String> {
    for event_type in ["keyDown", "keyUp"] {
        cdp.call(
            "Input.dispatchKeyEvent",
            json!({
                "type": event_type,
                "key": key,
                "code": code,
                "windowsVirtualKeyCode": virtual_key,
                "nativeVirtualKeyCode": virtual_key
            }),
        )?;
    }
    Ok(())
}

fn click_mounted_tabs(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector =
        serde_json::to_string(selector).map_err(|_| "mounted-tabs.selector-invalid".to_string())?;
    let point = evaluate_mounted_tabs(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-tabs.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-tabs.pointer-target-missing".to_string())?;
    cdp.call(
        "Input.dispatchMouseEvent",
        json!({"type":"mousePressed","x":x,"y":y,"button":"left","clickCount":1}),
    )?;
    cdp.call(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseReleased","x":x,"y":y,"button":"left","clickCount":1}),
    )?;
    Ok(())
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
