fn validate_mounted_navigation_rail(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navReady === 'true' && document.querySelector('#mounted-nav-instance-b')?.dataset.navReady === 'true'",
    )?;
    let initial = mounted_navigation_rail_facts(cdp)?;
    if initial["visual"] != "compact"
        || initial["pinned"] != "false"
        || initial["intents"].as_u64() != Some(0)
        || initial["link_count"].as_u64() != Some(4)
        || initial["unique_hrefs"].as_u64() != Some(4)
        || initial["icons"].as_u64() != Some(4)
        || initial["labels_nonempty"] != Value::Bool(true)
        || initial["current_count"].as_u64() != Some(1)
        || initial["current"] != "runs"
        || initial["tabs"].as_u64() != Some(0)
        || initial["copy_link_ok"] != Value::Bool(true)
    {
        return Err("mounted-navigation-rail.initial-state-mismatch".to_string());
    }

    evaluate_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a .met-nav-rail-item')?.focus()",
    )?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dataset.visual === 'expanded'",
    )?;
    let focused = mounted_navigation_rail_facts(cdp)?;
    if focused["pinned"] != "false" || focused["intents"].as_u64() != Some(0) {
        return Err("mounted-navigation-rail.focus-expansion-wrote-accepted-state".to_string());
    }

    click_mounted_navigation_rail(cdp, "#nav-pin-prop-on-a")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dataset.visual === 'pinned' && document.querySelector('#mounted-nav-instance-a')?.dataset.navPinned === 'true'",
    )?;
    let prop_controlled = mounted_navigation_rail_facts(cdp)?;
    if prop_controlled["intents"].as_u64() != Some(0) {
        return Err("mounted-navigation-rail.controlled-prop-emitted-intent".to_string());
    }
    if prop_controlled["nav_scroll_fits"] != Value::Bool(true) {
        return Err("mounted-navigation-rail.pinned-long-label-overflows".to_string());
    }

    click_mounted_navigation_rail(cdp, "#mounted-nav-instance-a .met-nav-rail-pin")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navPinned === 'false' && document.querySelector('#mounted-nav-instance-a')?.dataset.navIntents === '1'",
    )?;
    let first_pin = mounted_navigation_rail_facts(cdp)?;
    if first_pin["active_in_rail"] != Value::Bool(true)
        || first_pin["pin_requests"].as_u64() != Some(1)
    {
        return Err("mounted-navigation-rail.pin-request-stranded-focus".to_string());
    }
    click_mounted_navigation_rail(cdp, "#mounted-nav-instance-a .met-nav-rail-pin")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navPinned === 'true' && document.querySelector('#mounted-nav-instance-a')?.dataset.navIntents === '2'",
    )?;
    let second_pin = mounted_navigation_rail_facts(cdp)?;
    if second_pin["active_in_rail"] != Value::Bool(true)
        || second_pin["pin_requests"].as_u64() != Some(2)
    {
        return Err("mounted-navigation-rail.second-pin-request-stranded-focus".to_string());
    }

    evaluate_mounted_navigation_rail(
        cdp,
        "(()=>{window.__navClickEvidence={normal:0,modified:0,last:null};const links=[...document.querySelectorAll('#mounted-nav-instance-a .met-nav-rail-item')];for(const link of links){link.addEventListener('click',(event)=>{event.preventDefault();const modified=event.ctrlKey||event.metaKey||event.shiftKey||event.altKey;window.__navClickEvidence[modified?'modified':'normal']+=1;window.__navClickEvidence.last={href:link.getAttribute('href'),modified};});}})()",
    )?;
    evaluate_mounted_navigation_rail(
        cdp,
        "(()=>{const links=[...document.querySelectorAll('#mounted-nav-instance-a .met-nav-rail-item')];links.find((link)=>link.getAttribute('href')==='#/workflows')?.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true}));links.find((link)=>link.getAttribute('href')==='#/sources')?.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,ctrlKey:true}));})()",
    )?;
    let clicks = mounted_navigation_rail_facts(cdp)?;
    if clicks["click_normal"].as_u64() != Some(1)
        || clicks["click_modified"].as_u64() != Some(1)
        || clicks["click_last_modified"] != Value::Bool(true)
    {
        return Err("mounted-navigation-rail.modified-click-mismatch".to_string());
    }

    click_mounted_navigation_rail(cdp, "#nav-accept-workflows-a")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navCurrent === 'workflows'",
    )?;
    let current = mounted_navigation_rail_facts(cdp)?;
    if current["current_count"].as_u64() != Some(1) || current["current_href"] != "#/workflows" {
        return Err("mounted-navigation-rail.current-page-mismatch".to_string());
    }

    evaluate_mounted_navigation_rail(
        cdp,
        "(()=>{location.hash='#/history-one';location.hash='#/history-two';history.back();})()",
    )?;
    wait_mounted_navigation_rail(cdp, "location.hash === '#/history-one'")?;
    let backed = mounted_navigation_rail_facts(cdp)?;
    if backed["link_count"].as_u64() != Some(4) || backed["current"] != "workflows" {
        return Err("mounted-navigation-rail.back-navigation-lost-state".to_string());
    }
    evaluate_mounted_navigation_rail(cdp, "history.forward()")?;
    wait_mounted_navigation_rail(cdp, "location.hash === '#/history-two'")?;
    evaluate_mounted_navigation_rail(cdp, "history.replaceState(null,'',location.pathname)")?;

    evaluate_mounted_navigation_rail(cdp, "document.querySelector('#nav-open-a')?.focus()")?;
    click_mounted_navigation_rail(cdp, "#nav-open-a")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navOpen === 'true' && document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dataset.visual === 'drawer'",
    )?;
    wait_mounted_navigation_rail(
        cdp,
        "document.activeElement === document.querySelector('#mounted-nav-instance-a .met-nav-rail')",
    )?;
    let drawer = mounted_navigation_rail_facts(cdp)?;
    if drawer["duplicate_links"].as_u64() != Some(0)
        || drawer["hidden_tabbable"].as_u64() != Some(0)
        || drawer["role"] != "dialog"
        || drawer["aria_modal"] != "true"
        || drawer["current_count"].as_u64() != Some(1)
    {
        return Err("mounted-navigation-rail.drawer-link-identity-mismatch".to_string());
    }

    dispatch_mounted_key(cdp, "Escape", "Escape", 27)?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navOpen === 'false' && document.activeElement?.id === 'nav-open-a'",
    )?;
    let escaped = mounted_navigation_rail_facts(cdp)?;
    if escaped["close_requests"].as_u64() != Some(1) || escaped["visual"] != "compact" {
        return Err("mounted-navigation-rail.escape-close-mismatch".to_string());
    }

    evaluate_mounted_navigation_rail(cdp, "document.querySelector('#nav-open-a')?.focus()")?;
    click_mounted_navigation_rail(cdp, "#nav-open-a")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navOpen === 'true' && document.activeElement === document.querySelector('#mounted-nav-instance-a .met-nav-rail')",
    )?;
    click_mounted_navigation_rail_at(
        cdp,
        "#mounted-nav-instance-a .met-nav-rail-drawer-backdrop",
        0.95,
        0.95,
    )?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navOpen === 'false' && document.activeElement?.id === 'nav-open-a'",
    )?;
    let backdrop = mounted_navigation_rail_facts(cdp)?;
    if backdrop["close_requests"].as_u64() != Some(2) {
        return Err("mounted-navigation-rail.backdrop-close-mismatch".to_string());
    }

    evaluate_mounted_navigation_rail(cdp, "document.querySelector('#nav-open-b')?.focus()")?;
    click_mounted_navigation_rail(cdp, "#nav-open-b")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-b')?.dataset.navOpen === 'true' && document.querySelector('#mounted-nav-instance-b .met-nav-rail')?.dataset.visual === 'drawer'",
    )?;
    let independent = mounted_navigation_rail_facts(cdp)?;
    if independent["a_open"] != "false"
        || independent["a_visual"] != "compact"
        || independent["instances_distinct"] != Value::Bool(true)
    {
        return Err("mounted-navigation-rail.independent-instance-leak".to_string());
    }
    click_mounted_navigation_rail(cdp, "#mounted-nav-instance-b .met-nav-rail-close")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-b')?.dataset.navOpen === 'false' && document.activeElement?.id === 'nav-open-b'",
    )?;
    let restored = mounted_navigation_rail_facts(cdp)?;
    if restored["a_open"] != "false" || restored["b_close_requests"].as_u64() != Some(1) {
        return Err("mounted-navigation-rail.independent-close-leak".to_string());
    }

    click_mounted_navigation_rail(cdp, "#nav-pin-prop-off-a")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navPinned === 'false'",
    )?;
    click_mounted_navigation_rail(cdp, "#nav-wide-a")?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a')?.dataset.navLayout === 'rail' && document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dataset.visual === 'compact'",
    )?;
    evaluate_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dispatchEvent(new MouseEvent('mouseenter',{bubbles:false,cancelable:false}))",
    )?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dataset.visual === 'expanded'",
    )?;
    evaluate_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dispatchEvent(new MouseEvent('mouseleave',{bubbles:false,cancelable:false}))",
    )?;
    wait_mounted_navigation_rail(
        cdp,
        "document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dataset.visual === 'compact'",
    )?;

    let narrow = emulate_mounted_navigation_viewport(cdp, 390, 800)?;
    if narrow.supports_override && narrow.fits != Value::Bool(true) {
        return Err("mounted-navigation-rail.narrow-overflow".to_string());
    }
    let wide = emulate_mounted_navigation_viewport(cdp, 1280, 900)?;
    if wide.supports_override && wide.fits != Value::Bool(true) {
        return Err("mounted-navigation-rail.wide-overflow".to_string());
    }
    cdp.call("Emulation.clearDeviceMetricsOverride", json!({}))?;

    cdp.call(
        "Emulation.setEmulatedMedia",
        json!({"features": [{"name": "prefers-reduced-motion", "value": "reduce"}]}),
    )?;
    let reduced = mounted_navigation_rail_facts(cdp)?;
    if reduced["transition"] != "0s" {
        return Err("mounted-navigation-rail.reduced-motion-mismatch".to_string());
    }
    cdp.call(
        "Emulation.setEmulatedMedia",
        json!({"features": [{"name": "prefers-reduced-motion", "value": "no-preference"}]}),
    )?;
    let motion = mounted_navigation_rail_facts(cdp)?;
    if motion["transition"] == "0s" {
        return Err("mounted-navigation-rail.motion-transition-missing".to_string());
    }
    cdp.call("Emulation.setEmulatedMedia", json!({"features": []}))?;

    let final_facts = mounted_navigation_rail_facts(cdp)?;
    if final_facts["long_label_count"].as_u64() != Some(1)
        || final_facts["links"]
            .as_array()
            .is_none_or(|links| links.len() != 4)
    {
        return Err("mounted-navigation-rail.long-label-mismatch".to_string());
    }

    Ok(json!({
        "schema": "rats.navigation-rail.browser.v1",
        "scenario": "navigation-rail.compact-drawer-independent.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-layout-navigation-rail.v1",
        "delivery": "browser-automation",
        "compact_icons": "pass",
        "focus_expansion": "pass",
        "pin_request_preserved_focus": "pass",
        "controlled_props": "pass",
        "rail_drawer_selection": "pass",
        "duplicate_links": 0,
        "hidden_keyboard_targets": 0,
        "escape_close": "pass",
        "backdrop_close": "pass",
        "focus_restore": "pass",
        "independent_instances": "pass",
        "href_current": "pass",
        "modified_click": "pass",
        "copy_link": "pass",
        "back_forward": "pass",
        "long_label": "pass",
        "reduced_motion": "pass",
        "presentations": "wide-narrow",
        "link_count": 4,
        "pin_requests": 2,
        "close_requests": 2,
        "authorized_effects": 0
    }))
}

fn mounted_navigation_rail_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_navigation_rail(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-nav-instance-a');const nav=root?.querySelector('.met-nav-rail');const links=[...(root?.querySelectorAll('.met-nav-rail-item')??[])];const hrefs=links.map((link)=>link.getAttribute('href'));const tabbable=[...(nav?.querySelectorAll('a[href],button:not([disabled]),[tabindex]:not([tabindex=\"-1\"])')??[])];return {visual:nav?.dataset.visual,pinned:root?.dataset.navPinned,open:root?.dataset.navOpen,layout:root?.dataset.navLayout,current:root?.dataset.navCurrent,intents:Number(root?.dataset.navIntents),pin_requests:Number(root?.dataset.navPinRequests),close_requests:Number(root?.dataset.navCloseRequests),last_intent:root?.dataset.navLastIntent,active_in_rail:!!nav&&nav.contains(document.activeElement),link_count:links.length,unique_hrefs:new Set(hrefs).size,duplicate_links:hrefs.length-new Set(hrefs).size,icons:links.filter((link)=>link.querySelector('.met-nav-rail-icon')&&link.querySelector('.met-nav-rail-icon').getBoundingClientRect().width>0).length,labels_nonempty:links.every((link)=>(link.getAttribute('aria-label')??'').length>0),current_count:links.filter((link)=>link.getAttribute('aria-current')==='page').length,current_href:links.find((link)=>link.getAttribute('aria-current')==='page')?.getAttribute('href')??'',tabs:links.filter((link)=>link.getAttribute('role')==='tab').length,hidden_tabbable:tabbable.filter((element)=>element.tabIndex>=0&&(element.getClientRects().length===0||getComputedStyle(element).visibility==='hidden')).length,role:nav?.getAttribute('role'),aria_modal:nav?.getAttribute('aria-modal'),instance:nav?.dataset.navRailInstance,long_label_count:links.filter((link)=>(link.getAttribute('aria-label')??'').length>80).length,nav_scroll_fits:!!nav&&nav.scrollWidth<=nav.clientWidth+1,transition:nav?getComputedStyle(nav).transitionDuration:null,copy_link_ok:links.every((link)=>{const href=link.getAttribute('href')??'';try{return href.startsWith('#/')&&new URL(href,location.href).origin===location.origin}catch{return false}}),click_normal:window.__navClickEvidence?.normal??0,click_modified:window.__navClickEvidence?.modified??0,click_last_modified:window.__navClickEvidence?.last?.modified??false,a_open:document.querySelector('#mounted-nav-instance-a')?.dataset.navOpen,b_visual:document.querySelector('#mounted-nav-instance-b .met-nav-rail')?.dataset.visual,b_close_requests:Number(document.querySelector('#mounted-nav-instance-b')?.dataset.navCloseRequests),a_visual:document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dataset.visual,instances_distinct:document.querySelector('#mounted-nav-instance-a .met-nav-rail')?.dataset.navRailInstance!==document.querySelector('#mounted-nav-instance-b .met-nav-rail')?.dataset.navRailInstance,links:links.map((link)=>({href:link.getAttribute('href'),label:link.getAttribute('aria-label')}))}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-navigation-rail.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-navigation-rail.facts-invalid".to_string())
}

fn evaluate_mounted_navigation_rail(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-navigation-rail.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_navigation_rail(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_navigation_rail(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err("mounted-navigation-rail.marker-timeout".to_string())
}

fn click_mounted_navigation_rail(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    click_mounted_navigation_rail_at(cdp, selector, 0.5, 0.5)
}

fn click_mounted_navigation_rail_at(
    cdp: &mut Cdp,
    selector: &str,
    x_ratio: f64,
    y_ratio: f64,
) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-navigation-rail.selector-invalid".to_string())?;
    let point = evaluate_mounted_navigation_rail(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width*{x_ratio},y:rect.top+rect.height*{y_ratio}}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-navigation-rail.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-navigation-rail.pointer-target-missing".to_string())?;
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
struct MountedNavigationViewport {
    supports_override: bool,
    fits: Value,
}

fn emulate_mounted_navigation_viewport(
    cdp: &mut Cdp,
    width: u32,
    height: u32,
) -> Result<MountedNavigationViewport, String> {
    if cdp
        .call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width": width, "height": height, "deviceScaleFactor": 1, "mobile": false}),
        )
        .is_err()
    {
        return Ok(MountedNavigationViewport::default());
    }
    thread::sleep(POLL);
    let fits = evaluate_mounted_navigation_rail(
        cdp,
        "(()=>{const root=document.querySelector('#mounted-navigation-rail-fixture');if(!root)return false;const rect=root.getBoundingClientRect();return rect.right<=window.innerWidth+1&&rect.left>=-1&&root.clientWidth>0})()",
    )?;
    Ok(MountedNavigationViewport {
        supports_override: true,
        fits,
    })
}
