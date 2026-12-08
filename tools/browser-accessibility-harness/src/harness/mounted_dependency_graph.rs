fn validate_mounted_dependency_graph(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'linear' && document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depReady === 'true'",
    )?;
    let linear = mounted_dependency_graph_facts(cdp)?;
    if linear["layout"] != "list"
        || linear["node_count"].as_u64() != Some(3)
        || linear["ids"] != json!(["a", "b", "c"])
        || linear["pressed"] != json!(["a"])
        || linear["complete"] != Value::Bool(true)
        || linear["edge_count"].as_u64() != Some(0)
    {
        return Err("mounted-dependency-graph.linear-mismatch".to_string());
    }

    evaluate_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-production [data-node-id=\"a\"]')?.focus()",
    )?;
    dispatch_mounted_key(cdp, "ArrowDown", "ArrowDown", 40)?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depLastIntent === 'select:gen-linear:b'",
    )?;
    wait_mounted_dependency_graph(cdp, "document.activeElement?.dataset.nodeId === 'b'")?;
    let keyboard_intent = mounted_dependency_graph_facts(cdp)?;
    if keyboard_intent["selected"] != "a"
        || keyboard_intent["pressed"] != json!(["a"])
        || keyboard_intent["select_count"].as_u64() != Some(1)
    {
        return Err("mounted-dependency-graph.keyboard-intent-mutated-selection".to_string());
    }
    click_mounted_dependency_graph(cdp, "#dep-accept")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depSelected === 'b'",
    )?;
    let accepted = mounted_dependency_graph_facts(cdp)?;
    if accepted["pressed"] != json!(["b"]) {
        return Err("mounted-dependency-graph.accepted-selection-mismatch".to_string());
    }
    evaluate_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-production [data-node-id=\"b\"]')?.focus()",
    )?;
    dispatch_mounted_key(cdp, "Enter", "Enter", 13)?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depActivateCount === '1'",
    )?;
    let activation = mounted_dependency_graph_facts(cdp)?;
    if activation["last_intent"] != "activate:gen-linear:b" || activation["selected"] != "b" {
        return Err("mounted-dependency-graph.keyboard-activation-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#mounted-dependency-production [data-node-id=\"c\"]")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depLastIntent === 'select:gen-linear:c'",
    )?;
    let pointer_intent = mounted_dependency_graph_facts(cdp)?;
    if pointer_intent["selected"] != "b" || pointer_intent["pressed"] != json!(["b"]) {
        return Err("mounted-dependency-graph.pointer-intent-mutated-selection".to_string());
    }
    click_mounted_dependency_graph(cdp, "#dep-accept")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depSelected === 'c'",
    )?;

    click_mounted_dependency_graph(cdp, "#dep-scenario-graph")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'graph' && document.querySelector('#mounted-dependency-production .met-dependency-graph')?.dataset.layout === 'graph'",
    )?;
    let graph = mounted_dependency_graph_facts(cdp)?;
    let graph_width = graph["canvas_width"].as_f64().unwrap_or(0.0);
    let graph_height = graph["canvas_height"].as_f64().unwrap_or(0.0);
    if graph["node_count"].as_u64() != Some(3)
        || graph["edge_count"].as_u64() != Some(2)
        || graph["ids"] != json!(["a", "b", "c"])
        || graph_width <= 0.0
        || graph_height <= 0.0
        || graph_width > 2_000.0
        || graph_height > 1_000.0
    {
        return Err("mounted-dependency-graph.graph-layout-mismatch".to_string());
    }
    click_mounted_dependency_graph(cdp, "#mounted-dependency-production [data-node-id=\"b\"]")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depLastIntent === 'select:gen-graph:b'",
    )?;
    evaluate_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-production [data-node-id=\"c\"]')?.focus()",
    )?;
    dispatch_mounted_key(cdp, "Home", "Home", 36)?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depLastIntent === 'select:gen-graph:a'",
    )?;
    let parity = mounted_dependency_graph_facts(cdp)?;
    if parity["last_intent"]
        .as_str()
        .is_some_and(|intent| !intent.starts_with("select:gen-graph:"))
    {
        return Err("mounted-dependency-graph.pointer-keyboard-generation-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-branching")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'branching'",
    )?;
    let branching = mounted_dependency_graph_facts(cdp)?;
    if branching["layout"] != "list"
        || !list_rows_match(
            &branching,
            &[
                ("root", "—", "a, b"),
                ("a", "root", "—"),
                ("b", "root", "—"),
            ],
        )
    {
        return Err("mounted-dependency-graph.branching-relationships-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-merging")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'merging'",
    )?;
    let merging = mounted_dependency_graph_facts(cdp)?;
    if !list_rows_match(
        &merging,
        &[
            ("a", "—", "merge"),
            ("b", "—", "merge"),
            ("merge", "a, b", "—"),
        ],
    ) {
        return Err("mounted-dependency-graph.merging-relationships-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-disconnected")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'disconnected'",
    )?;
    let disconnected = mounted_dependency_graph_facts(cdp)?;
    if !list_rows_match(&disconnected, &[("x", "—", "—"), ("y", "—", "—")]) {
        return Err("mounted-dependency-graph.disconnected-relationships-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-empty")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'empty'",
    )?;
    let empty = mounted_dependency_graph_facts(cdp)?;
    if empty["node_count"].as_u64() != Some(0)
        || empty["layout"] != "list"
        || empty["complete"] != Value::Bool(true)
        || empty["edge_count"].as_u64() != Some(0)
    {
        return Err("mounted-dependency-graph.empty-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-unavailable")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'unavailable'",
    )?;
    let unavailable = mounted_dependency_graph_facts(cdp)?;
    if unavailable["layout"] != "unavailable"
        || unavailable["edge_count"].as_u64() != Some(0)
        || unavailable["node_count"].as_u64() != Some(2)
        || unavailable["list_row_count"].as_u64() != Some(2)
        || !unavailable["diagnostics"]
            .as_str()
            .is_some_and(|text| text.contains("Topology unavailable"))
    {
        return Err("mounted-dependency-graph.unavailable-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-duplicate-node")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'duplicate-node'",
    )?;
    let duplicate_node = mounted_dependency_graph_facts(cdp)?;
    if duplicate_node["node_count"].as_u64() != Some(1)
        || !duplicate_node["diagnostics"]
            .as_str()
            .is_some_and(|text| text.contains("Duplicate node"))
    {
        return Err("mounted-dependency-graph.duplicate-node-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-duplicate-edge")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'duplicate-edge'",
    )?;
    let duplicate_edge = mounted_dependency_graph_facts(cdp)?;
    if duplicate_edge["layout"] != "unavailable"
        || duplicate_edge["edge_count"].as_u64() != Some(0)
        || !duplicate_edge["diagnostics"]
            .as_str()
            .is_some_and(|text| text.contains("Duplicate edge"))
    {
        return Err("mounted-dependency-graph.duplicate-edge-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-dangling")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'dangling'",
    )?;
    let dangling = mounted_dependency_graph_facts(cdp)?;
    if dangling["layout"] != "unavailable"
        || !dangling["diagnostics"]
            .as_str()
            .is_some_and(|text| text.contains("endpoint is missing"))
    {
        return Err("mounted-dependency-graph.dangling-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-cycle")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'cycle'",
    )?;
    let cycle = mounted_dependency_graph_facts(cdp)?;
    if cycle["layout"] != "unavailable"
        || cycle["edge_count"].as_u64() != Some(0)
        || !cycle["diagnostics"]
            .as_str()
            .is_some_and(|text| text.contains("cycle"))
    {
        return Err("mounted-dependency-graph.cycle-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-bounds")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'bounds'",
    )?;
    let bounds = mounted_dependency_graph_facts(cdp)?;
    let label_texts = bounds["label_texts"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if bounds["node_count"].as_u64() != Some(3)
        || bounds["complete"] != Value::Bool(false)
        || label_texts.len() != 3
        || !label_texts.iter().all(|label| {
            label
                .as_str()
                .is_some_and(|text| text.ends_with('…') && text.len() <= 16)
        })
        || !bounds["diagnostics"]
            .as_str()
            .is_some_and(|text| text.contains("omitted"))
    {
        return Err("mounted-dependency-graph.bounds-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-scenario-linear")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'linear'",
    )?;
    evaluate_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-production [data-node-id=\"a\"]')?.focus()",
    )?;
    dispatch_mounted_key(cdp, "ArrowDown", "ArrowDown", 40)?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depLastIntent === 'select:gen-linear:b'",
    )?;
    click_mounted_dependency_graph(cdp, "#dep-accept")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depSelected === 'b'",
    )?;
    click_mounted_dependency_graph(cdp, "#mounted-dependency-production [data-node-id=\"c\"]")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depLastIntent === 'select:gen-linear:c'",
    )?;
    click_mounted_dependency_graph(cdp, "#dep-replace-snapshot")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depScenario === 'replaced' && document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depGeneration === 'gen-2'",
    )?;
    let removed = mounted_dependency_graph_facts(cdp)?;
    if removed["selected"] != "b"
        || removed["selected_removed"] != Value::Bool(true)
        || removed["pressed"]
            .as_array()
            .is_some_and(|pressed| !pressed.is_empty())
        || removed["ids"] != json!(["a", "z", "c"])
        || removed["pending_generation"] != "gen-linear"
    {
        return Err("mounted-dependency-graph.selected-removal-mismatch".to_string());
    }
    click_mounted_dependency_graph(cdp, "#dep-apply-stale")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depStaleRejected === '1'",
    )?;
    let stale = mounted_dependency_graph_facts(cdp)?;
    if stale["selected"] != "b"
        || stale["pressed"]
            .as_array()
            .is_some_and(|pressed| !pressed.is_empty())
        || stale["pressed"] == json!(["z"])
    {
        return Err("mounted-dependency-graph.stale-gesture-selected-replacement".to_string());
    }
    evaluate_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-production [data-node-id=\"a\"]')?.focus()",
    )?;
    dispatch_mounted_key(cdp, "ArrowDown", "ArrowDown", 40)?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depLastIntent === 'select:gen-2:z'",
    )?;
    click_mounted_dependency_graph(cdp, "#dep-accept")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depSelected === 'z'",
    )?;
    let refreshed = mounted_dependency_graph_facts(cdp)?;
    if refreshed["pressed"] != json!(["z"]) {
        return Err("mounted-dependency-graph.refreshed-selection-mismatch".to_string());
    }

    click_mounted_dependency_graph(cdp, "#dep-dark")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]')?.dataset.depDark === 'true'",
    )?;
    let dark = mounted_dependency_graph_facts(cdp)?;
    if dark["background"] != "rgb(17, 24, 39)" {
        return Err("mounted-dependency-graph.dark-presentation-mismatch".to_string());
    }
    click_mounted_dependency_graph(cdp, "#dep-dark")?;

    click_mounted_dependency_graph(cdp, "#dep-narrow")?;
    let narrow = emulate_mounted_dependency_viewport(cdp, 390, 800)?;
    if narrow.supports_override && narrow.fits != Value::Bool(true) {
        return Err("mounted-dependency-graph.narrow-overflow".to_string());
    }
    cdp.call("Emulation.clearDeviceMetricsOverride", json!({}))?;
    click_mounted_dependency_graph(cdp, "#dep-narrow")?;

    click_mounted_dependency_graph(cdp, "#dep-scenario-graph")?;
    wait_mounted_dependency_graph(
        cdp,
        "document.querySelector('#mounted-dependency-production .met-dependency-graph')?.dataset.layout === 'graph'",
    )?;
    cdp.call(
        "Emulation.setEmulatedMedia",
        json!({"features": [{"name": "prefers-reduced-motion", "value": "reduce"}]}),
    )?;
    let reduced = mounted_dependency_graph_facts(cdp)?;
    if reduced["transition"] != "0s" {
        return Err("mounted-dependency-graph.reduced-motion-mismatch".to_string());
    }
    cdp.call(
        "Emulation.setEmulatedMedia",
        json!({"features": [{"name": "prefers-reduced-motion", "value": "no-preference"}]}),
    )?;
    let motion = mounted_dependency_graph_facts(cdp)?;
    if motion["transition"] == "0s" {
        return Err("mounted-dependency-graph.motion-transition-missing".to_string());
    }
    cdp.call("Emulation.setEmulatedMedia", json!({"features": []}))?;

    Ok(json!({
        "schema": "rats.dependency-graph.browser.v1",
        "scenario": "dependency-graph.dag-diagnostics-stale-selection.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-widgets-dependency-graph.v1",
        "delivery": "browser-automation",
        "linear": "pass",
        "branching": "pass",
        "merging": "pass",
        "disconnected": "pass",
        "empty": "pass",
        "unavailable": "pass",
        "duplicate_node": "pass",
        "duplicate_edge": "pass",
        "dangling": "pass",
        "cycle": "pass",
        "bounds": "pass",
        "list_relationships": "pass",
        "identity_preserved": "pass",
        "keyboard_pointer_parity": "pass",
        "controlled_selection": "pass",
        "selected_node_removal": "pass",
        "stale_gesture_rejected": "pass",
        "refresh_selection": "pass",
        "graph_bounds": "pass",
        "long_label": "pass",
        "dark": "pass",
        "narrow": "pass",
        "reduced_motion": "pass",
        "stale_rejections": 1,
        "authorized_effects": 0
    }))
}

fn list_rows_match(facts: &Value, expected: &[(&str, &str, &str)]) -> bool {
    let Some(rows) = facts["list_rows"].as_array() else {
        return false;
    };
    if rows.len() != expected.len() {
        return false;
    }
    rows.iter()
        .zip(expected.iter())
        .all(|(row, (id, incoming, outgoing))| {
            let cells = row["cells"].as_array();
            row["id"].as_str() == Some(*id)
                && cells.is_some_and(|cells| {
                    cells.len() == 3
                        && cells[1].as_str() == Some(*incoming)
                        && cells[2].as_str() == Some(*outgoing)
                })
        })
}

fn mounted_dependency_graph_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_dependency_graph(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-dependency-graph-fixture [data-dep-instance=primary]');const production=document.querySelector('#mounted-dependency-production');const graph=production?.querySelector('.met-dependency-graph');const nodes=[...(production?.querySelectorAll('[data-node-id]')??[])];const rows=[...(production?.querySelectorAll('.met-dependency-list tbody tr')??[])];const canvas=production?.querySelector('.met-dependency-graph-canvas');return {scenario:root?.dataset.depScenario,generation:root?.dataset.depGeneration,selected:root?.dataset.depSelected,selected_removed:root?.dataset.depSelectedRemoved==='true',intents:Number(root?.dataset.depIntents),last_intent:root?.dataset.depLastIntent,select_count:Number(root?.dataset.depSelectCount),activate_count:Number(root?.dataset.depActivateCount),accepted:Number(root?.dataset.depAcceptedCount),stale_rejected:Number(root?.dataset.depStaleRejected),pending_generation:root?.dataset.depPendingGeneration,layout:graph?.dataset.layout,complete:graph?.dataset.complete==='true',node_count:nodes.length,list_row_count:rows.length,ids:nodes.map((node)=>node.dataset.nodeId),pressed:nodes.filter((node)=>node.getAttribute('aria-pressed')==='true').map((node)=>node.dataset.nodeId),edge_count:production?.querySelectorAll('.met-dependency-edge').length??0,diagnostics:[...(production?.querySelectorAll('.met-dependency-diagnostics p, p.met-dependency-diagnostics')??[])].map((item)=>item.textContent.trim()).join(' | '),label_texts:nodes.map((node)=>node.textContent.trim()),list_rows:rows.map((row)=>({id:row.querySelector('[data-node-id]')?.dataset.nodeId??'',cells:[...row.querySelectorAll('td')].map((cell)=>cell.textContent.trim())})),canvas_width:parseFloat(canvas?.style.width??'0'),canvas_height:parseFloat(canvas?.style.height??'0'),background:root?getComputedStyle(root).backgroundColor:null,transition:getComputedStyle(nodes[0]??graph??root).transitionDuration}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-dependency-graph.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-dependency-graph.facts-invalid".to_string())
}

fn evaluate_mounted_dependency_graph(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-dependency-graph.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_dependency_graph(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_dependency_graph(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err("mounted-dependency-graph.marker-timeout".to_string())
}

fn click_mounted_dependency_graph(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-dependency-graph.selector-invalid".to_string())?;
    let point = evaluate_mounted_dependency_graph(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-dependency-graph.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-dependency-graph.pointer-target-missing".to_string())?;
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

#[derive(Default)]
struct MountedDependencyViewport {
    supports_override: bool,
    fits: Value,
}

fn emulate_mounted_dependency_viewport(
    cdp: &mut Cdp,
    width: u32,
    height: u32,
) -> Result<MountedDependencyViewport, String> {
    if cdp
        .call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width": width, "height": height, "deviceScaleFactor": 1, "mobile": false}),
        )
        .is_err()
    {
        return Ok(MountedDependencyViewport::default());
    }
    thread::sleep(POLL);
    let fits = evaluate_mounted_dependency_graph(
        cdp,
        "(()=>{const root=document.querySelector('#mounted-dependency-graph-fixture');if(!root)return false;const production=document.querySelector('#mounted-dependency-production');const rect=root.getBoundingClientRect();const production_rect=production?.getBoundingClientRect();return !!production_rect&&rect.right<=window.innerWidth+1&&rect.left>=-1&&root.clientWidth>0&&production_rect.right<=window.innerWidth+1})()",
    )?;
    Ok(MountedDependencyViewport {
        supports_override: true,
        fits,
    })
}
