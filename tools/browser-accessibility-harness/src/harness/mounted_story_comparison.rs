//! Mounted-browser validation for side-by-side story comparison.
//!
//! The scenario drives the production [`StoryRouteView`] through the fixture's
//! controls: pane-local theme, width and state changes, per-pane revision
//! resets through the production pane keys, duplicate-story DOM identity,
//! keyboard reachability, explicit invalid/unsupported/unverified states, a
//! narrow viewport, cleanup and one-versus-two-pane timing observations.

const PANE_FACTS_JS: &str = r#"(() => {
    const pane = (side) => {
        const element = document.querySelector('[data-pane="' + side + '"]');
        if (!element) return null;
        const identity = element.querySelector('[data-build-verified]');
        const style = getComputedStyle(element);
        return {
            story: element.dataset.story,
            state: element.dataset.state,
            viewport: element.dataset.viewport,
            theme: element.dataset.paneTheme,
            motion: element.dataset.motion,
            buildVerified: identity ? identity.dataset.buildVerified : null,
            buildSource: identity ? identity.dataset.buildSource : null,
            buildCommand: identity ? identity.dataset.buildCommand : null,
            buildTarget: identity ? identity.dataset.buildTarget : null,
            metBg: style.getPropertyValue('--met-bg').trim(),
            pressedLines: [...element.querySelectorAll('.met-code-line-number[aria-pressed="true"]')]
                .map(button => button.getAttribute('aria-label')),
            alert: element.querySelector('[role="alert"]')?.textContent?.trim() ?? null,
        };
    };
    return { left: pane('left'), right: pane('right') };
})()"#;

const DOM_IDENTITY_JS: &str = r#"(() => {
    const surface = document.querySelector('#mounted-story-comparison-surface');
    if (!surface) return null;
    const ids = [...surface.querySelectorAll('[id]')].map(element => element.id);
    const seen = new Set();
    const duplicates = [];
    for (const id of ids) {
        if (seen.has(id)) duplicates.push(id);
        seen.add(id);
    }
    const attributes = ['aria-labelledby', 'aria-describedby', 'aria-controls', 'aria-owns'];
    const unresolved = [];
    for (const element of surface.querySelectorAll(attributes.map(name => '[' + name + ']').join(','))) {
        for (const attribute of attributes) {
            const value = element.getAttribute(attribute);
            if (!value) continue;
            for (const id of value.split(/\s+/).filter(Boolean)) {
                const matches = document.querySelectorAll('#' + CSS.escape(id));
                if (matches.length !== 1) unresolved.push(id);
            }
        }
    }
    const panes = [...surface.querySelectorAll('[data-pane]')];
    const stories = [...surface.querySelectorAll('.met-code-viewer')];
    return {
        idCount: ids.length,
        duplicateIds: [...new Set(duplicates)],
        unresolvedReferences: [...new Set(unresolved)],
        paneCount: panes.length,
        storyViewerCount: stories.length,
        paneBuildSources: panes.map(pane => pane.querySelector('[data-build-source]')?.dataset.buildSource ?? null),
        paneBuildTargets: panes.map(pane => pane.querySelector('[data-build-target]')?.dataset.buildTarget ?? null),
    };
})()"#;

const ACTIVE_FOCUS_JS: &str = r#"(() => {
    const element = document.activeElement;
    const pane = element?.closest?.('[data-pane]');
    return {
        pane: pane ? pane.dataset.pane : null,
        tag: element ? element.tagName : null,
        role: element?.getAttribute?.('role') ?? null,
        label: element?.getAttribute?.('aria-label') ?? null,
    };
})()"#;

const NARROW_FACTS_JS: &str = r#"(() => {
    const surface = document.querySelector('#mounted-story-comparison-surface');
    const left = document.querySelector('[data-pane="left"]');
    const right = document.querySelector('[data-pane="right"]');
    if (!surface || !left || !right) return null;
    const surfaceRect = surface.getBoundingClientRect();
    const leftRect = left.getBoundingClientRect();
    const rightRect = right.getBoundingClientRect();
    return {
        surfaceRight: surfaceRect.right,
        surfaceScrollWidth: surface.scrollWidth,
        surfaceClientWidth: surface.clientWidth,
        viewportWidth: window.innerWidth,
        leftRight: leftRect.right,
        leftBottom: leftRect.bottom,
        rightTop: rightRect.top,
        rightRight: rightRect.right,
    };
})()"#;

fn validate_mounted_story_comparison(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_story(
        cdp,
        "document.querySelector('#mounted-story-comparison-runtime-fixture')?.dataset.mountedStoryComparisonReady === 'true'",
    )?;
    wait_mounted_story(
        cdp,
        "document.querySelectorAll('[data-pane]').length === 2",
    )?;

    let initial = story_panes(cdp)?;
    validate_pane_identities(&initial)?;
    let identity = evaluate_mounted_story(cdp, DOM_IDENTITY_JS)?;
    if identity["paneCount"] != 2
        || identity["storyViewerCount"] != 2
        || identity["duplicateIds"]
            .as_array()
            .is_none_or(|ids| !ids.is_empty())
        || identity["unresolvedReferences"]
            .as_array()
            .is_none_or(|ids| !ids.is_empty())
    {
        return Err("mounted-story.duplicate-story-dom-collision".to_string());
    }

    let right_baseline = initial["right"].clone();
    click_mounted_story(cdp, "#mounted-story-comparison-left-theme")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"left\"]')?.dataset.paneTheme === 'light'",
    )?;
    let after_theme = story_panes(cdp)?;
    if after_theme["left"]["metBg"] == initial["left"]["metBg"]
        || after_theme["right"] != right_baseline
    {
        return Err("mounted-story.pane-theme-leaked".to_string());
    }

    let right_before_width = after_theme["right"].clone();
    click_mounted_story(cdp, "#mounted-story-comparison-left-width")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"left\"]')?.dataset.viewport === '720x720'",
    )?;
    let after_width = story_panes(cdp)?;
    if after_width["right"] != right_before_width {
        return Err("mounted-story.pane-width-leaked".to_string());
    }

    let right_before_state = after_width["right"].clone();
    click_mounted_story(cdp, "#mounted-story-comparison-left-state")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"left\"]')?.dataset.state === 'highlighted'",
    )?;
    let after_state = story_panes(cdp)?;
    if after_state["right"] != right_before_state {
        return Err("mounted-story.pane-state-leaked".to_string());
    }

    evaluate_mounted_story(
        cdp,
        "document.querySelectorAll('[data-pane=\"right\"] .met-code-line-number')[1]?.click()",
    )?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"right\"] .met-code-line-number[aria-pressed=\"true\"]')?.getAttribute('aria-label') === 'Select line 2'",
    )?;
    click_mounted_story(cdp, "#mounted-story-comparison-reset-left")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"left\"]')?.dataset.state === 'default'",
    )?;
    let after_left_reset = story_panes(cdp)?;
    if after_left_reset["left"]["pressedLines"]
        .as_array()
        .is_none_or(|lines| !lines.is_empty())
        || !pressed(after_left_reset["right"].clone(), "Select line 2")
    {
        return Err("mounted-story.left-reset-crossed-pane".to_string());
    }

    evaluate_mounted_story(
        cdp,
        "document.querySelectorAll('[data-pane=\"left\"] .met-code-line-number')[2]?.click()",
    )?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"left\"] .met-code-line-number[aria-pressed=\"true\"]')?.getAttribute('aria-label') === 'Select line 3'",
    )?;
    click_mounted_story(cdp, "#mounted-story-comparison-reset-right")?;
    wait_mounted_story(
        cdp,
        "document.querySelectorAll('[data-pane=\"right\"] .met-code-line-number[aria-pressed=\"true\"]').length === 0",
    )?;
    let after_right_reset = story_panes(cdp)?;
    if !pressed(after_right_reset["left"].clone(), "Select line 3") {
        return Err("mounted-story.right-reset-crossed-pane".to_string());
    }

    let keyboard = keyboard_reachability(cdp)?;
    if keyboard["panes"] != "left,right" || keyboard["controls"] != 2 {
        return Err("mounted-story.keyboard-panes-unreachable".to_string());
    }

    click_mounted_story(cdp, "#mounted-story-comparison-invalid")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-met-route=\"invalid\"][role=\"alert\"]') !== null",
    )?;
    click_mounted_story(cdp, "#mounted-story-comparison-restore")?;
    wait_mounted_story(cdp, "document.querySelectorAll('[data-pane]').length === 2")?;

    click_mounted_story(cdp, "#mounted-story-comparison-unsupported")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"left\"] [role=\"alert\"]')?.textContent?.includes('No mounted preset') === true",
    )?;
    let unsupported = story_panes(cdp)?;
    if unsupported["right"]["alert"].is_string() {
        return Err("mounted-story.unsupported-leaked".to_string());
    }
    click_mounted_story(cdp, "#mounted-story-comparison-restore")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"left\"]')?.dataset.state === 'default'",
    )?;

    click_mounted_story(cdp, "#mounted-story-comparison-unverified")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"right\"] [data-build-verified=\"false\"]') !== null",
    )?;
    let unverified = story_panes(cdp)?;
    if unverified["left"]["buildVerified"] != "true"
        || unverified["right"]["buildSource"].is_string()
    {
        return Err("mounted-story.unverified-identity-leaked".to_string());
    }
    click_mounted_story(cdp, "#mounted-story-comparison-restore")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"right\"] [data-build-verified=\"true\"]') !== null",
    )?;

    cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": 390, "height": 844, "deviceScaleFactor": 1, "mobile": false}),
    )?;
    wait_mounted_story(cdp, "window.innerWidth === 390")?;
    let narrow = evaluate_mounted_story(cdp, NARROW_FACTS_JS)?;
    cdp.call("Emulation.clearDeviceMetricsOverride", json!({}))?;
    let left_bottom = narrow["leftBottom"].as_f64().unwrap_or(0.0);
    let right_top = narrow["rightTop"].as_f64().unwrap_or(0.0);
    let surface_right = narrow["surfaceRight"].as_f64().unwrap_or(0.0);
    let viewport_width = narrow["viewportWidth"].as_f64().unwrap_or(0.0);
    if narrow["surfaceScrollWidth"] != narrow["surfaceClientWidth"]
        || narrow["leftRight"].as_f64().unwrap_or(f64::MAX) > surface_right + 1.0
        || narrow["rightRight"].as_f64().unwrap_or(f64::MAX) > viewport_width + 1.0
        || left_bottom > right_top + 2.0
    {
        return Err("mounted-story.narrow-layout-overflow".to_string());
    }

    let timing = measure_story_timing(cdp)?;
    if timing["single_pane_cold_mount"] == "over-2000ms"
        || timing["two_pane_cold_mount"] == "over-2000ms"
        || timing["single_pane_interaction"] == "over-2000ms"
        || timing["two_pane_interaction"] == "over-2000ms"
    {
        return Err("mounted-story.timing-outside-observation-budget".to_string());
    }

    click_mounted_story(cdp, "#mounted-story-comparison-cleanup")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('#mounted-story-comparison-cleanup-marker')?.dataset.mountedStoryComparisonCleanup === 'pass' && document.querySelectorAll('[data-pane]').length === 0",
    )?;
    click_mounted_story(cdp, "#mounted-story-comparison-remount")?;
    wait_mounted_story(
        cdp,
        "document.querySelectorAll('[data-pane]').length === 2 && document.querySelector('#mounted-story-comparison-runtime-fixture')?.dataset.mountedStoryComparisonLifecycle === 'remounted'",
    )?;
    click_mounted_story(cdp, "#mounted-story-comparison-restore")?;
    wait_mounted_story(
        cdp,
        "document.querySelector('[data-pane=\"left\"]')?.dataset.state === 'default' && document.querySelector('[data-pane=\"right\"]')?.dataset.state === 'default'",
    )?;

    let final_panes = story_panes(cdp)?;
    Ok(json!({
        "schema": "rats.story-comparison.browser.v1",
        "scenario": "story-comparison.two-pane-revision-reset.v1",
        "target": "meteorite.chromium-linux",
        "delivery": "browser-automation",
        "pane_count": 2,
        "identity_verified": "pass",
        "identity_distinct": "pass",
        "left_build_source": initial["left"]["buildSource"],
        "right_build_source": initial["right"]["buildSource"],
        "left_build_target": initial["left"]["buildTarget"],
        "right_build_target": initial["right"]["buildTarget"],
        "pane_isolation": "pass",
        "pane_reset": "pass",
        "duplicate_story_dom_ids": "pass",
        "accessibility_references": "pass",
        "keyboard_panes": "pass",
        "unsupported_explicit": "pass",
        "failed_explicit": "pass",
        "unavailable_explicit": "pass",
        "narrow_layout": "pass",
        "cleanup": "pass",
        "pane_theme_after_reset": final_panes["left"]["theme"],
        "timing_measurement": timing,
        "timing_class": "observed-browser-automation-timing",
        "not_gpu_cost": true,
        "not_physical_input_latency": true,
    }))
}

fn validate_pane_identities(panes: &Value) -> Result<(), String> {
    let left = &panes["left"];
    let right = &panes["right"];
    for side in [left, right] {
        let source = side["buildSource"]
            .as_str()
            .ok_or_else(|| "mounted-story.build-source-missing".to_string())?;
        let command = side["buildCommand"]
            .as_str()
            .ok_or_else(|| "mounted-story.build-command-missing".to_string())?;
        if side["buildVerified"] != "true"
            || source.len() != 64
            || command.len() != 64
            || !source.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        {
            return Err("mounted-story.build-identity-invalid".to_string());
        }
    }
    if left["buildSource"] == right["buildSource"]
        || left["buildCommand"] == right["buildCommand"]
        || left["buildTarget"] == right["buildTarget"]
        || left["buildTarget"] != "meteorite.chromium-linux"
        || right["buildTarget"] != "meteorite.wasm32-web"
    {
        return Err("mounted-story.build-identities-not-distinct".to_string());
    }
    Ok(())
}

fn pressed(pane: Value, label: &str) -> bool {
    pane["pressedLines"]
        .as_array()
        .is_some_and(|lines| lines.iter().any(|line| line == label))
}

fn keyboard_reachability(cdp: &mut Cdp) -> Result<Value, String> {
    evaluate_mounted_story(
        cdp,
        "document.querySelector('#mounted-story-comparison-mode-compare')?.focus()",
    )?;
    let mut seen_left = false;
    let mut seen_right = false;
    let mut left_controls = 0_u32;
    let mut right_controls = 0_u32;
    for _ in 0..80 {
        dispatch_mounted_key(cdp, "Tab", "Tab", 9)?;
        let focus = evaluate_mounted_story(cdp, ACTIVE_FOCUS_JS)?;
        match focus["pane"].as_str() {
            Some("left") => {
                seen_left = true;
                if focus["tag"] == "BUTTON" {
                    left_controls += 1;
                }
            }
            Some("right") => {
                seen_right = true;
                if focus["tag"] == "BUTTON" {
                    right_controls += 1;
                }
            }
            _ => {}
        }
        if seen_left && seen_right && left_controls > 0 && right_controls > 0 {
            break;
        }
    }
    Ok(json!({
        "panes": if seen_left && seen_right { "left,right" } else if seen_left { "left" } else if seen_right { "right" } else { "none" },
        "controls": u32::from(left_controls > 0) + u32::from(right_controls > 0),
        "left_controls": left_controls,
        "right_controls": right_controls,
    }))
}

fn measure_story_timing(cdp: &mut Cdp) -> Result<Value, String> {
    let mut single_mount = Vec::new();
    let mut compare_mount = Vec::new();
    let mut single_interaction = Vec::new();
    let mut compare_interaction = Vec::new();
    for (mode, kind) in [
        ("single", "mount"),
        ("compare", "mount"),
        ("single", "interaction"),
        ("compare", "interaction"),
    ] {
        let samples = timing_samples(cdp, mode, kind, 3)?;
        let median = median(&samples);
        match (mode, kind) {
            ("single", "mount") => single_mount.push(median),
            ("compare", "mount") => compare_mount.push(median),
            ("single", "interaction") => single_interaction.push(median),
            _ => compare_interaction.push(median),
        }
    }
    click_mounted_story(cdp, "#mounted-story-comparison-restore")?;
    wait_mounted_story(cdp, "document.querySelectorAll('[data-pane]').length === 2")?;
    Ok(json!({
        "class": "observed-browser-automation-timing",
        "sample_count": 3,
        "frame_clock": "requestAnimationFrame",
        "single_pane_cold_mount": timing_class(single_mount[0]),
        "two_pane_cold_mount": timing_class(compare_mount[0]),
        "single_pane_interaction": timing_class(single_interaction[0]),
        "two_pane_interaction": timing_class(compare_interaction[0]),
        "not_gpu_cost": true,
        "not_physical_input_latency": true,
    }))
}

fn timing_samples(
    cdp: &mut Cdp,
    mode: &str,
    kind: &str,
    samples: usize,
) -> Result<Vec<f64>, String> {
    let mode_literal = serde_json::to_string(mode).map_err(|_| "mounted-story.mode-invalid".to_string())?;
    let kind_literal = serde_json::to_string(kind).map_err(|_| "mounted-story.kind-invalid".to_string())?;
    evaluate_mounted_story(
        cdp,
        &format!(
            "(window.__ratsStoryTiming = window.__ratsStoryTiming || {{}}) && (window.__ratsStoryTiming[{mode_literal}] = []) && true"
        ),
    )?;
    for _ in 0..samples {
        let before = evaluate_mounted_story(
            cdp,
            &format!("window.__ratsStoryTiming?.[{mode_literal}]?.length ?? 0"),
        )?
        .as_u64()
        .unwrap_or(0);
        evaluate_mounted_story(
            cdp,
            &format!(
                "(() => {{ const mode = {mode_literal}; const kind = {kind_literal}; const other = mode === 'compare' ? 'single' : 'compare'; document.querySelector('#mounted-story-comparison-mode-' + other)?.click(); requestAnimationFrame(() => {{ const start = performance.now(); if (kind === 'mount') {{ document.querySelector('#mounted-story-comparison-mode-' + mode)?.click(); }} else {{ document.querySelector('#mounted-story-comparison-left-theme')?.click(); }} requestAnimationFrame(() => {{ (window.__ratsStoryTiming[mode] = window.__ratsStoryTiming[mode] || []).push(performance.now() - start); }}); }}); return true; }})()"
            ),
        )?;
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let value = evaluate_mounted_story(
                cdp,
                &format!("window.__ratsStoryTiming?.[{mode_literal}]?.length ?? 0"),
            )?;
            if value.as_u64().unwrap_or(0) > before {
                break;
            }
            if Instant::now() >= deadline {
                return Err("mounted-story.timing-sample-timeout".to_string());
            }
            thread::sleep(POLL);
        }
    }
    let values = evaluate_mounted_story(
        cdp,
        &format!("window.__ratsStoryTiming?.[{mode_literal}] ?? []"),
    )?;
    values
        .as_array()
        .ok_or_else(|| "mounted-story.timing-values-missing".to_string())?
        .iter()
        .map(|value| {
            value
                .as_f64()
                .ok_or_else(|| "mounted-story.timing-value-invalid".to_string())
        })
        .collect()
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted
        .get(sorted.len() / 2)
        .copied()
        .unwrap_or(f64::MAX)
}

fn timing_class(milliseconds: f64) -> &'static str {
    if milliseconds < 50.0 {
        "under-50ms"
    } else if milliseconds < 100.0 {
        "under-100ms"
    } else if milliseconds < 250.0 {
        "under-250ms"
    } else if milliseconds < 500.0 {
        "under-500ms"
    } else if milliseconds < 1_000.0 {
        "under-1000ms"
    } else if milliseconds < 2_000.0 {
        "under-2000ms"
    } else {
        "over-2000ms"
    }
}

fn story_panes(cdp: &mut Cdp) -> Result<Value, String> {
    evaluate_mounted_story(cdp, PANE_FACTS_JS)
}

fn evaluate_mounted_story(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-story.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_story(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_story(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-story.marker-timeout:{expression}"))
}

fn click_mounted_story(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector =
        serde_json::to_string(selector).map_err(|_| "mounted-story.selector-invalid".to_string())?;
    let point = evaluate_mounted_story(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-story.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-story.pointer-target-missing".to_string())?;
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
