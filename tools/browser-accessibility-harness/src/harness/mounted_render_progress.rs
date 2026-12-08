// Mounted-browser validation for the caller-folded render progress surface.
//
// The scenario drives only the fixture's controls: out-of-order accepted
// regions, duplicate deliveries, superseded generations, cancellation phases,
// keyboard activation and a narrow viewport. It reads the projection facts the
// production view paints; it never talks to a render backend.

const RENDER_FACTS_JS: &str = r#"(() => {
    const root = document.querySelector(__SELECTOR__);
    if (!root) return null;
    const component = root.matches('[data-met-component="render-progress"]')
        ? root
        : root.querySelector('[data-met-component="render-progress"]');
    if (!component) return null;
    const stage = component.querySelector('.met-render-stage');
    const tiles = [...stage.querySelectorAll('[data-region-id]')].map(tile => {
        const rect = tile.getBoundingClientRect();
        return {
            id: tile.dataset.regionId,
            painted: tile.dataset.painted === 'true',
            x: rect.x,
            y: rect.y,
            width: rect.width,
            height: rect.height,
        };
    });
    const meter = component.querySelector('progress');
    return {
        phase: component.dataset.phase,
        connection: component.dataset.connection,
        completion: component.dataset.completion,
        artifact: component.dataset.artifact,
        watermark: Number(component.dataset.watermark),
        value: Number(meter.value),
        max: Number(meter.max),
        valuetext: meter.getAttribute('aria-valuetext'),
        tiles,
        intents: [...component.querySelectorAll('[data-render-intent]')]
            .map(button => button.dataset.renderIntent),
        sectionWidth: component.getBoundingClientRect().width,
        sectionRight: component.getBoundingClientRect().right,
        stageWidth: stage.getBoundingClientRect().width,
        stageHeight: stage.getBoundingClientRect().height,
        stageRight: stage.getBoundingClientRect().right,
        stageBottom: stage.getBoundingClientRect().bottom,
    };
})()"#;

const NARROW_FACTS_JS: &str = r#"(() => {
    const component = document.querySelector('#mounted-render-primary [data-met-component="render-progress"]');
    if (!component) return null;
    const section = component.getBoundingClientRect();
    const stage = component.querySelector('.met-render-stage').getBoundingClientRect();
    const descendants = [...component.querySelectorAll('*')]
        .map(element => element.getBoundingClientRect())
        .filter(rect => rect.width > 0)
        .map(rect => rect.right);
    return {
        sectionRight: section.right,
        viewportWidth: window.innerWidth,
        overflowRight: descendants.length === 0 ? 0 : Math.max(...descendants),
        stageWidth: stage.width,
        stageHeight: stage.height,
        scrollWidth: component.scrollWidth,
        clientWidth: component.clientWidth,
    };
})()"#;

fn validate_mounted_render_progress(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_render(
        cdp,
        "document.querySelector('#mounted-render-progress-runtime-fixture')?.dataset.mountedRenderProgressReady === 'true'",
    )?;

    let initial = render_view_facts(cdp, "#mounted-render-primary")?;
    if initial["value"] != 28_800
        || initial["max"] != 57_600
        || initial["watermark"] != 2
        || initial["completion"] != "awaiting-completion"
        || initial["phase"] != "rendering"
        || initial["connection"] != "connected"
        || initial["artifact"] != "available"
    {
        return Err("mounted-render.initial-projection-mismatch".to_string());
    }
    if initial["valuetext"] != "50.00% of 57600 pixels accepted" {
        return Err("mounted-render.valuetext-mismatch".to_string());
    }
    let initial_tiles = initial["tiles"]
        .as_array()
        .ok_or_else(|| "mounted-render.tiles-missing".to_string())?;
    if initial_tiles.len() != 2 {
        return Err("mounted-render.duplicate-buffers".to_string());
    }
    let ids = initial_tiles
        .iter()
        .filter_map(|tile| tile["id"].as_str())
        .collect::<Vec<_>>();
    if ids != ["tile-a", "tile-b"] {
        return Err("mounted-render.identity-order-mismatch".to_string());
    }
    let painted_area = initial_tiles
        .iter()
        .filter(|tile| tile["painted"] == Value::Bool(true))
        .map(|tile| {
            let width = tile["width"].as_f64().unwrap_or(0.0);
            let height = tile["height"].as_f64().unwrap_or(0.0);
            width * height
        })
        .sum::<f64>();
    let stage_area = initial["stageWidth"].as_f64().unwrap_or(0.0)
        * initial["stageHeight"].as_f64().unwrap_or(0.0);
    if stage_area <= 0.0 || (painted_area / stage_area - 0.5).abs() > 0.01 {
        return Err("mounted-render.painted-union-mismatch".to_string());
    }
    validate_replay_facts(cdp)?;

    click_mounted_render(cdp, "#mounted-render-duplicate")?;
    wait_mounted_render(
        cdp,
        "document.querySelector('#mounted-render-primary [data-met-component=\"render-progress\"]')?.dataset.watermark === '3'",
    )?;
    let duplicated = render_view_facts(cdp, "#mounted-render-primary")?;
    if duplicated["value"] != 28_800
        || duplicated["tiles"].as_array().map(Vec::len) != Some(2)
    {
        return Err("mounted-render.duplicate-region-changed-coverage".to_string());
    }

    click_mounted_render(cdp, "#mounted-render-duplicate-event")?;
    let duplicate_event = render_view_facts(cdp, "#mounted-render-primary")?;
    if duplicate_event["value"] != 28_800
        || duplicate_event["watermark"] != 3
        || duplicate_event["tiles"].as_array().map(Vec::len) != Some(2)
    {
        return Err("mounted-render.duplicate-event-changed-coverage".to_string());
    }

    click_mounted_render(cdp, "#mounted-render-stale")?;
    let stale = render_view_facts(cdp, "#mounted-render-primary")?;
    if stale["watermark"] != 3
        || stale["value"] != 28_800
        || stale["tiles"]
            .as_array()
            .is_some_and(|tiles| tiles.iter().any(|tile| tile["id"] == "tile-late"))
    {
        return Err("mounted-render.stale-generation-applied".to_string());
    }

    let gap = render_view_facts(cdp, "#mounted-render-gap")?;
    if gap["connection"] != "resnapshot-required"
        || gap["completion"] != "awaiting-completion"
        || gap["watermark"] != 0
        || gap["intents"]
            .as_array()
            .is_none_or(|intents| !intents.iter().any(|intent| intent == "request-resnapshot"))
    {
        return Err("mounted-render.retention-gap-not-explicit".to_string());
    }

    let artifact = render_view_facts(cdp, "#mounted-render-artifact")?;
    let artifact_tiles = artifact["tiles"]
        .as_array()
        .ok_or_else(|| "mounted-render.artifact-tiles-missing".to_string())?;
    if artifact["artifact"] != "unavailable"
        || artifact["value"] != 14_400
        || artifact_tiles.len() != 2
        || !artifact_tiles
            .iter()
            .any(|tile| tile["painted"] == Value::Bool(false))
    {
        return Err("mounted-render.unavailable-artifact-painted".to_string());
    }

    let coverage = render_view_facts(cdp, "#mounted-render-coverage")?;
    if coverage["completion"] != "coverage-full-awaiting-completion"
        || coverage["value"] != 57_600
        || coverage["max"] != 57_600
    {
        return Err("mounted-render.coverage-only-state-mismatch".to_string());
    }
    let completion = render_view_facts(cdp, "#mounted-render-completion")?;
    if completion["completion"] != "authoritative-complete-with-missing-regions"
        || completion["value"] != 28_800
        || completion["phase"] != "completed"
        || completion["intents"]
            .as_array()
            .is_none_or(|intents| intents.iter().any(|intent| intent == "cancel"))
    {
        return Err("mounted-render.completion-missing-state-mismatch".to_string());
    }

    let phases = [
        ("rendering", true),
        ("cancelling", false),
        ("acknowledged", false),
        ("failed", false),
        ("uncertain", true),
        ("confirmed", false),
        ("completed", false),
    ];
    for (control, cancel_allowed) in phases {
        click_mounted_render(cdp, &format!("#mounted-render-phase-{control}"))?;
        wait_mounted_render(
            cdp,
            &format!(
                "document.querySelector('#mounted-render-primary [data-met-component=\"render-progress\"]')?.dataset.phase === '{}'",
                phase_label(control)
            ),
        )?;
        let facts = render_view_facts(cdp, "#mounted-render-primary")?;
        let cancel_present = facts["intents"]
            .as_array()
            .is_some_and(|intents| intents.iter().any(|intent| intent == "cancel"));
        if cancel_present != cancel_allowed {
            return Err(format!("mounted-render.phase-intent-mismatch:{control}"));
        }
    }
    click_mounted_render(cdp, "#mounted-render-reset")?;
    wait_mounted_render(
        cdp,
        "document.querySelector('#mounted-render-primary [data-met-component=\"render-progress\"]')?.dataset.phase === 'rendering'",
    )?;

    let intent_before = fixture_intent_count(cdp)?;
    evaluate_mounted_render(
        cdp,
        "document.querySelector('#mounted-render-primary [data-render-intent=\"export\"]')?.focus()",
    )?;
    let focused = evaluate_mounted_render(
        cdp,
        "document.activeElement?.dataset?.renderIntent",
    )?;
    if focused != "export" {
        return Err("mounted-render.keyboard-focus-missing".to_string());
    }
    dispatch_mounted_key(cdp, " ", "Space", 32)?;
    wait_mounted_render(
        cdp,
        &format!("document.querySelector('#mounted-render-progress-runtime-fixture')?.dataset.intentCount === '{}'", intent_before + 1),
    )?;
    click_mounted_render(cdp, "#mounted-render-primary [data-render-intent=\"cancel\"]")?;
    wait_mounted_render(
        cdp,
        &format!("document.querySelector('#mounted-render-progress-runtime-fixture')?.dataset.intentCount === '{}'", intent_before + 2),
    )?;
    let last_intent = evaluate_mounted_render(
        cdp,
        "document.querySelector('#mounted-render-progress-runtime-fixture')?.dataset.lastIntent",
    )?;
    if last_intent.as_str() != Some("cancel") {
        return Err("mounted-render.intent-not-forwarded".to_string());
    }

    cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": 390, "height": 844, "deviceScaleFactor": 1, "mobile": false}),
    )?;
    wait_mounted_render(cdp, "window.innerWidth === 390")?;
    let narrow = evaluate_mounted_render(cdp, NARROW_FACTS_JS)?;
    cdp.call("Emulation.clearDeviceMetricsOverride", json!({}))?;
    let section_right = narrow["sectionRight"]
        .as_f64()
        .ok_or_else(|| "mounted-render.narrow-missing".to_string())?;
    let viewport_width = narrow["viewportWidth"].as_f64().unwrap_or(0.0);
    let overflow_right = narrow["overflowRight"].as_f64().unwrap_or(0.0);
    let stage_width = narrow["stageWidth"].as_f64().unwrap_or(0.0);
    let stage_height = narrow["stageHeight"].as_f64().unwrap_or(0.0);
    if section_right > viewport_width + 1.0
        || overflow_right > viewport_width + 1.0
        || narrow["scrollWidth"] != narrow["clientWidth"]
        || stage_width <= 0.0
        || (stage_height / stage_width - 180.0 / 320.0).abs() > 0.02
    {
        return Err("mounted-render.narrow-layout-overflow".to_string());
    }

    let final_facts = render_view_facts(cdp, "#mounted-render-primary")?;
    Ok(json!({
        "schema": "rats.render-progress.browser.v1",
        "scenario": "render-progress.out-of-order-replay-retention.v1",
        "target": "meteorite.chromium-linux",
        "delivery": "browser-automation",
        "painted_union": final_facts["value"],
        "total_pixels": final_facts["max"],
        "region_buffers": 2,
        "identity_order": "tile-a,tile-b",
        "duplicate_delivery": "pass",
        "stale_generation": "pass",
        "snapshot_watermark_replay": "pass",
        "retention_gap": "pass",
        "artifact_unavailable": "pass",
        "completion_distinct": "pass",
        "cancel_pending": "distinct",
        "cancel_acknowledged": "distinct",
        "cancel_confirmed": "distinct",
        "cancel_failed": "distinct",
        "cancel_uncertain": "distinct",
        "keyboard_activation": "pass",
        "narrow_layout": "pass",
        "intent_count": intent_before + 2,
        "intent_effects": "count-only",
        "valuetext": final_facts["valuetext"],
    }))
}

fn validate_replay_facts(cdp: &mut Cdp) -> Result<(), String> {
    let facts = evaluate_mounted_render(
        cdp,
        "(() => { const root = document.querySelector('#mounted-render-progress-runtime-fixture'); if (!root) return null; return { equal: root.dataset.replayEqual, covered: root.dataset.replayCovered, watermark: root.dataset.replayWatermark, stale: root.dataset.staleOutcome, staleWatermark: root.dataset.staleWatermark, duplicateUnion: root.dataset.duplicateUnion }; })()",
    )?;
    if facts["equal"] != "true"
        || facts["covered"] != "28800"
        || facts["watermark"] != "3"
        || facts["stale"] != "stale-generation"
        || facts["staleWatermark"] != "2"
        || facts["duplicateUnion"] != "28800"
    {
        return Err("mounted-render.replay-facts-mismatch".to_string());
    }
    Ok(())
}

fn phase_label(control: &str) -> &'static str {
    match control {
        "rendering" => "rendering",
        "cancelling" => "cancellation-requested",
        "acknowledged" => "cancellation-acknowledged",
        "failed" => "failed",
        "uncertain" => "uncertain",
        "confirmed" => "cancellation-confirmed",
        "completed" => "completed",
        _ => "rendering",
    }
}

fn fixture_intent_count(cdp: &mut Cdp) -> Result<u64, String> {
    let value = evaluate_mounted_render(
        cdp,
        "document.querySelector('#mounted-render-progress-runtime-fixture')?.dataset.intentCount",
    )?;
    value
        .as_str()
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or_else(|| "mounted-render.intent-count-missing".to_string())
}

fn render_view_facts(cdp: &mut Cdp, selector: &str) -> Result<Value, String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-render.selector-invalid".to_string())?;
    evaluate_mounted_render(cdp, &RENDER_FACTS_JS.replace("__SELECTOR__", &selector))
}

fn evaluate_mounted_render(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-render.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_render(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_render(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-render.marker-timeout:{expression}"))
}

fn click_mounted_render(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector =
        serde_json::to_string(selector).map_err(|_| "mounted-render.selector-invalid".to_string())?;
    let clicked = evaluate_mounted_render(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return false;element.scrollIntoView({{block:'center',inline:'center'}});element.click();return true;}})()"
        ),
    )?;
    if clicked != Value::Bool(true) {
        return Err("mounted-render.control-target-missing".to_string());
    }
    Ok(())
}
