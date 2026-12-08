//! Mounted-browser validation for theme context, scoped variables, external
//! stylesheet policy and the standard provider.
//!
//! The fixture hosts an authored root, a context-only provider, two scoped
//! instances with independent extra-variant rules, an application-served
//! stylesheet with a context-only provider, and a portal root outside the
//! provider subtree. The scenario proves style-node stability, layout
//! equivalence, scope isolation and update/unmount lifecycle behaviour.

const THEME_FACTS_JS: &str = r#"(() => {
    const host = document.querySelector('#mounted-theme-host-root');
    const baseline = document.querySelector('#mounted-theme-host-baseline');
    const standard = document.querySelector('#mounted-theme-standard-root');
    const external = document.querySelector('#mounted-theme-external-root');
    const portal = document.querySelector('#mounted-theme-portal');
    const scopeA = document.querySelector('.mounted-theme-scope-a');
    const scopeB = document.querySelector('.mounted-theme-scope-b');
    if (!host || !baseline || !standard || !external || !portal || !scopeA || !scopeB) return null;
    const snapshot = (element) => {
        const style = getComputedStyle(element);
        const rect = element.getBoundingClientRect();
        return {
            metBg: style.getPropertyValue('--met-bg').trim(),
            metFg: style.getPropertyValue('--met-fg').trim(),
            colorScheme: style.colorScheme,
            fontFamily: style.fontFamily,
            hostAccent: style.getPropertyValue('--host-accent').trim(),
            width: rect.width,
            height: rect.height,
            top: rect.top,
            left: rect.left,
        };
    };
    const variant = (selector) => {
        const style = getComputedStyle(document.querySelector(selector));
        return { color: style.getPropertyValue('--_c').trim(), background: style.getPropertyValue('--_bg').trim() };
    };
    const directStyles = (element) => [...element.children].filter(child => child.tagName === 'STYLE').length;
    const styles = [...document.querySelectorAll('#mounted-theme-scope-runtime-fixture style')];
    const observers = [...document.querySelectorAll('[data-theme-observer]')].map(observer => ({
        slot: observer.dataset.themeObserver,
        theme: observer.dataset.observedTheme,
        runs: Number(observer.dataset.effectRuns),
        x: observer.getBoundingClientRect().x,
        y: observer.getBoundingClientRect().y,
    }));
    const childOrigin = (element) => {
        const child = element.querySelector('[data-host-child]');
        if (!child) return null;
        const rect = child.getBoundingClientRect();
        return { x: rect.x, y: rect.y };
    };
    return {
        host: snapshot(host),
        baseline: snapshot(baseline),
        scopeA: snapshot(scopeA),
        scopeB: snapshot(scopeB),
        standard: snapshot(standard),
        portal: snapshot(portal),
        hostDirectStyles: directStyles(host),
        hostStyles: host.querySelectorAll('style').length,
        baselineStyles: baseline.querySelectorAll('style').length,
        standardStyles: directStyles(standard),
        externalStyles: external.querySelectorAll('style').length,
        portalStyles: portal.querySelectorAll('style').length,
        totalStyles: styles.length,
        importantCount: styles.filter(style => style.textContent.includes('!important')).length,
        observers,
        hostChildOrigin: childOrigin(host),
        baselineChildOrigin: childOrigin(baseline),
        variantA: variant('.mounted-theme-scope-a .met-accent-a'),
        variantACross: variant('.mounted-theme-scope-a .met-accent-b'),
        variantB: variant('.mounted-theme-scope-b .met-accent-b'),
        variantBCross: variant('.mounted-theme-scope-b .met-accent-a'),
        standardButtonBox: getComputedStyle(standard.querySelector('[data-standard-button]')).boxSizing,
        externalButtonBox: getComputedStyle(external.querySelector('[data-external-button]')).boxSizing,
        externalStylesheet: external.querySelector('style')?.dataset.externalStylesheet ?? null,
    };
})()"#;

fn validate_mounted_theme_scope(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_theme(
        cdp,
        "document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.mountedThemeScopeReady === 'true'",
    )?;

    let initial = theme_facts(cdp)?;
    if initial["hostDirectStyles"] != 0
        || initial["hostStyles"] != 2
        || initial["baselineStyles"] != 0
        || initial["totalStyles"] != 6
        || initial["importantCount"] != 0
    {
        return Err("mounted-theme.context-only-style-nodes".to_string());
    }
    if initial["host"]["colorScheme"] != "dark"
        || initial["host"]["fontFamily"]
            .as_str()
            .is_none_or(|family| !family.contains("monospace"))
        || initial["host"]["hostAccent"] != "rgb(1, 2, 3)"
    {
        return Err("mounted-theme.host-authored-style-changed".to_string());
    }
    if !rect_equal(&initial["host"], &initial["baseline"]) {
        return Err("mounted-theme.host-geometry-changed".to_string());
    }
    if initial["host"]["metBg"] != initial["baseline"]["metBg"]
        || initial["host"]["metFg"] != initial["baseline"]["metFg"]
    {
        return Err("mounted-theme.context-only-variables-leaked".to_string());
    }
    let host_child = &initial["hostChildOrigin"];
    let baseline_child = &initial["baselineChildOrigin"];
    if (host_child["x"].as_f64().unwrap_or(0.0) - baseline_child["x"].as_f64().unwrap_or(0.0)).abs()
        > 0.5
        || (host_child["y"].as_f64().unwrap_or(0.0) - baseline_child["y"].as_f64().unwrap_or(0.0))
            .abs()
            > 0.5
    {
        return Err("mounted-theme.context-only-layout-wrapper".to_string());
    }
    let host_observer = observer(&initial, "host")?;
    if host_observer["theme"] != "dark" {
        return Err("mounted-theme.context-observer-initial".to_string());
    }
    let initial_host_runs = host_observer["runs"].as_u64().unwrap_or(0);

    if initial["scopeA"]["metBg"] != "#ffffff"
        || initial["scopeB"]["metBg"] != "#0a0a0a"
        || initial["host"]["metBg"] != "#0a0a0a"
    {
        return Err("mounted-theme.scoped-variables-leaked".to_string());
    }
    validate_variants(&initial)?;

    if initial["standardStyles"] != 2
        || initial["standard"]["metBg"] != "#0a0a0a"
        || initial["standard"]["colorScheme"] != "dark"
        || initial["standardButtonBox"] != "border-box"
    {
        return Err("mounted-theme.standard-provider-mismatch".to_string());
    }
    if initial["externalStyles"] != 1
        || initial["externalStylesheet"] != "true"
        || initial["externalButtonBox"] != "border-box"
    {
        return Err("mounted-theme.external-stylesheet-policy-mismatch".to_string());
    }
    let external_observer = observer(&initial, "external")?;
    if external_observer["theme"] != "mounted-external-dark" {
        return Err("mounted-theme.external-observer-initial".to_string());
    }
    let initial_external_runs = external_observer["runs"].as_u64().unwrap_or(0);
    if initial["portal"]["metBg"] != "#ffffff" || initial["portalStyles"] != 1 {
        return Err("mounted-theme.portal-scope-mismatch".to_string());
    }
    if initial["host"]["metBg"] == initial["portal"]["metBg"] {
        return Err("mounted-theme.portal-overwrote-host".to_string());
    }

    click_mounted_theme(cdp, "#mounted-theme-update-context")?;
    wait_mounted_theme(
        cdp,
        "document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.contextUpdates === '1'",
    )?;
    let first_update = theme_facts(cdp)?;
    let updated_observer = observer(&first_update, "host")?;
    if updated_observer["theme"] != "mounted-context-light"
        || updated_observer["runs"].as_u64() != Some(initial_host_runs + 1)
        || observers(&first_update)?.len() != 2
        || first_update["totalStyles"] != 6
        || first_update["hostDirectStyles"] != 0
        || first_update["hostStyles"] != 2
    {
        return Err("mounted-theme.context-update-subscription".to_string());
    }

    click_mounted_theme(cdp, "#mounted-theme-update-context")?;
    wait_mounted_theme(
        cdp,
        "document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.contextUpdates === '2'",
    )?;
    let second_update = theme_facts(cdp)?;
    let second_observer = observer(&second_update, "host")?;
    if second_observer["theme"] != "dark"
        || second_observer["runs"].as_u64() != Some(initial_host_runs + 2)
        || second_update["totalStyles"] != 6
        || second_update["hostDirectStyles"] != 0
    {
        return Err("mounted-theme.context-duplicate-subscription".to_string());
    }

    click_mounted_theme(cdp, "#mounted-theme-update-a")?;
    wait_mounted_theme(
        cdp,
        "document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.scopeATheme === 'scope-a-dark'",
    )?;
    let after_a = theme_facts(cdp)?;
    if after_a["scopeA"]["metBg"] != "#101020"
        || after_a["scopeB"]["metBg"] != "#0a0a0a"
        || after_a["host"]["metBg"] != "#0a0a0a"
    {
        return Err("mounted-theme.scope-a-overwrote-other".to_string());
    }
    validate_variants(&after_a)?;

    click_mounted_theme(cdp, "#mounted-theme-update-b")?;
    wait_mounted_theme(
        cdp,
        "document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.scopeBTheme === 'scope-b-light'",
    )?;
    let after_b = theme_facts(cdp)?;
    if after_b["scopeB"]["metBg"] != "#f0f0f0"
        || after_b["scopeA"]["metBg"] != "#101020"
        || after_b["host"]["metBg"] != "#0a0a0a"
    {
        return Err("mounted-theme.scope-b-overwrote-other".to_string());
    }
    validate_variants(&after_b)?;

    click_mounted_theme(cdp, "#mounted-theme-toggle-context")?;
    wait_mounted_theme(
        cdp,
        "document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.contextMounted === 'false' && document.querySelector('[data-theme-observer=\"host\"]') === null",
    )?;
    let unmounted = theme_facts(cdp)?;
    if observers(&unmounted)?.len() != 1
        || unmounted["totalStyles"] != 6
        || unmounted["hostDirectStyles"] != 0
    {
        return Err("mounted-theme.provider-unmount-accumulated".to_string());
    }
    click_mounted_theme(cdp, "#mounted-theme-toggle-context")?;
    wait_mounted_theme(
        cdp,
        "document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.contextMounted === 'true' && document.querySelector('[data-theme-observer=\"host\"]') !== null",
    )?;
    let remounted = theme_facts(cdp)?;
    let remounted_observer = observer(&remounted, "host")?;
    if remounted_observer["theme"] != "dark"
        || remounted_observer["runs"].as_u64().unwrap_or(0) == 0
        || observers(&remounted)?.len() != 2
        || remounted["totalStyles"] != 6
    {
        return Err("mounted-theme.provider-remount-duplicated".to_string());
    }

    click_mounted_theme(cdp, "#mounted-theme-update-external")?;
    wait_mounted_theme(
        cdp,
        "document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.externalTheme === 'mounted-external-light'",
    )?;
    let external_update = theme_facts(cdp)?;
    let external_after = observer(&external_update, "external")?;
    if external_after["theme"] != "mounted-external-light"
        || external_after["runs"].as_u64() != Some(initial_external_runs + 1)
        || external_update["externalStyles"] != 1
        || external_update["totalStyles"] != 6
        || external_update["hostDirectStyles"] != 0
    {
        return Err("mounted-theme.external-dynamic-delivery".to_string());
    }

    click_mounted_theme(cdp, "#mounted-theme-reset")?;
    wait_mounted_theme(
        cdp,
        "document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.contextUpdates === '0' && document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.scopeATheme === 'scope-a-light' && document.querySelector('#mounted-theme-scope-runtime-fixture')?.dataset.scopeBTheme === 'scope-b-dark'",
    )?;
    let reset = theme_facts(cdp)?;
    if reset["host"]["metBg"] != "#0a0a0a"
        || reset["scopeA"]["metBg"] != "#ffffff"
        || reset["scopeB"]["metBg"] != "#0a0a0a"
        || reset["portal"]["metBg"] != "#ffffff"
        || reset["totalStyles"] != 6
        || reset["importantCount"] != 0
    {
        return Err("mounted-theme.reset-mismatch".to_string());
    }

    Ok(json!({
        "schema": "rats.theme-scope.browser.v1",
        "scenario": "theme-scope.context-scope-external-portal.v1",
        "target": "meteorite.chromium-linux",
        "delivery": "browser-automation",
        "context_only_style_nodes": initial["hostDirectStyles"],
        "context_only_layout_wrapper": "absent",
        "host_root_unchanged": "pass",
        "scoped_variables": "pass",
        "two_instance_isolation": "pass",
        "variant_rule_isolation": "pass",
        "standard_provider": "pass",
        "external_stylesheet_policy": "pass",
        "dynamic_theme_delivery": "pass",
        "provider_lifecycle": "pass",
        "duplicate_callbacks": 0,
        "style_node_count": reset["totalStyles"],
        "portal_scope": "pass",
        "important_neutralizer_required": false,
        "context_theme": "dark",
        "scope_a_bg": reset["scopeA"]["metBg"],
        "scope_b_bg": reset["scopeB"]["metBg"],
        "host_bg": reset["host"]["metBg"],
    }))
}

fn validate_variants(facts: &Value) -> Result<(), String> {
    let own_a = facts["variantA"]["color"]
        .as_str()
        .ok_or_else(|| "mounted-theme.variant-a-missing".to_string())?;
    let own_b = facts["variantB"]["color"]
        .as_str()
        .ok_or_else(|| "mounted-theme.variant-b-missing".to_string())?;
    if own_a.is_empty()
        || own_b.is_empty()
        || own_a == own_b
        || !facts["variantACross"]["color"].as_str().is_some_and(str::is_empty)
        || !facts["variantBCross"]["color"].as_str().is_some_and(str::is_empty)
    {
        return Err("mounted-theme.variant-rule-leaked".to_string());
    }
    Ok(())
}

fn rect_equal(left: &Value, right: &Value) -> bool {
    ["width", "height", "top", "left"].into_iter().all(|field| {
        let left = left[field].as_f64().unwrap_or(f64::MIN);
        let right = right[field].as_f64().unwrap_or(f64::MAX);
        (left - right).abs() <= 0.5
    })
}

fn observers(facts: &Value) -> Result<&Vec<Value>, String> {
    facts["observers"]
        .as_array()
        .ok_or_else(|| "mounted-theme.observers-missing".to_string())
}

fn observer<'a>(facts: &'a Value, slot: &str) -> Result<&'a Value, String> {
    observers(facts)?
        .iter()
        .find(|observer| observer["slot"] == slot)
        .ok_or_else(|| format!("mounted-theme.observer-missing:{slot}"))
}

fn theme_facts(cdp: &mut Cdp) -> Result<Value, String> {
    evaluate_mounted_theme(cdp, THEME_FACTS_JS)
}

fn evaluate_mounted_theme(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-theme.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_theme(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_theme(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-theme.marker-timeout:{expression}"))
}

fn click_mounted_theme(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector =
        serde_json::to_string(selector).map_err(|_| "mounted-theme.selector-invalid".to_string())?;
    let point = evaluate_mounted_theme(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-theme.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-theme.pointer-target-missing".to_string())?;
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
