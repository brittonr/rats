fn validate_mounted_modal(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_modal(
        cdp,
        "document.querySelector('#mounted-modal-runtime-fixture')?.dataset.mountedModalReady === 'true'",
    )?;
    install_mounted_modal_helpers(cdp)?;
    let initial = mounted_modal_facts(cdp)?;
    if initial["primary_open"] != "false"
        || initial["secondary_open"] != "false"
        || initial["primary_content"] != false
        || initial["secondary_content"] != false
        || initial["background_keys"].as_u64() != Some(0)
        || initial["background_clicks"].as_u64() != Some(0)
    {
        return Err("mounted-modal.initial-state-mismatch".to_string());
    }

    click_mounted_modal(cdp, "#mounted-modal-primary-invoker")?;
    wait_mounted_modal(cdp, "mounted_modal_open('primary')")?;
    wait_mounted_modal(cdp, "mounted_modal_inside('primary')")?;
    let opened = mounted_modal_facts(cdp)?;
    if opened["active_control"] != "primary-field" {
        return Err(format!(
            "mounted-modal.initial-focus-mismatch:{}",
            opened["active_control"]
        ));
    }
    let aria = mounted_modal_aria(cdp)?;
    if aria["primary"]["role"] != "dialog"
        || aria["primary"]["modal"] != "true"
        || aria["primary"]["name"] != "Primary dialog"
        || aria["primary"]["description"] != "Primary dialog description."
        || aria["primary"]["named"] != true
        || aria["primary"]["described"] != true
    {
        return Err(format!("mounted-modal.aria-mismatch:{aria}"));
    }
    let dismiss = mounted_modal_dismiss(cdp)?;
    if dismiss["present"] != true
        || dismiss["disabled"] != false
        || dismiss["aria_disabled"] != Value::Null
        || dismiss["type"] != "button"
    {
        return Err(format!("mounted-modal.dismiss-mismatch:{dismiss}"));
    }

    cdp.call("Input.insertText", json!({"text": "m"}))?;
    wait_mounted_modal(
        cdp,
        "document.querySelector('#mounted-modal-runtime-fixture')?.dataset.modalFieldValue === 'm'",
    )?;

    for (expected_control, expected_testid) in [
        (Value::from("primary-confirm"), Value::Null),
        (Value::from("primary-cancel"), Value::Null),
        (Value::Null, Value::from("mounted-modal-primary-dismiss")),
        (Value::from("primary-field"), Value::Null),
    ] {
        dispatch_modal_key(cdp, "Tab", "Tab", 9, 0)?;
        wait_mounted_modal(
            cdp,
            &format!(
                "mounted_modal_active({}, {})",
                js_value(&expected_control),
                js_value(&expected_testid)
            ),
        )?;
    }
    if mounted_modal_facts(cdp)?["background_keys"].as_u64() != Some(0) {
        return Err("mounted-modal.tab-reached-background".to_string());
    }

    dispatch_modal_key(cdp, "Tab", "Tab", 9, 8)?;
    wait_mounted_modal(
        cdp,
        "mounted_modal_active(null, 'mounted-modal-primary-dismiss')",
    )?;
    dispatch_modal_key(cdp, "Tab", "Tab", 9, 8)?;
    wait_mounted_modal(cdp, "mounted_modal_active('primary-cancel', null)")?;

    evaluate_mounted_modal(
        cdp,
        "document.querySelector('#mounted-modal-primary-field').focus()",
    )?;
    evaluate_mounted_modal(
        cdp,
        "document.querySelector('#mounted-modal-background').focus()",
    )?;
    dispatch_modal_key(cdp, "Tab", "Tab", 9, 0)?;
    wait_mounted_modal(cdp, "mounted_modal_inside('primary')")?;
    if mounted_modal_facts(cdp)?["background_keys"].as_u64() != Some(0) {
        return Err("mounted-modal.background-received-tab".to_string());
    }

    evaluate_mounted_modal(
        cdp,
        "document.querySelector('#mounted-modal-primary-invoker').focus()",
    )?;
    dispatch_modal_key(cdp, "Escape", "Escape", 27, 0)?;
    wait_mounted_modal(cdp, "!mounted_modal_open('primary')")?;
    let escaped = mounted_modal_facts(cdp)?;
    if escaped["active_id"] != "mounted-modal-primary-invoker"
        || escaped["primary_closes"].as_u64() != Some(1)
        || escaped["background_keys"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-modal.escape-focus-return-mismatch:{escaped}"
        ));
    }

    click_mounted_modal(cdp, "#mounted-modal-primary-invoker")?;
    wait_mounted_modal(cdp, "mounted_modal_open('primary')")?;
    wait_mounted_modal(cdp, "mounted_modal_inside('primary')")?;
    evaluate_mounted_modal(
        cdp,
        "document.querySelector('#mounted-modal-primary').click()",
    )?;
    wait_mounted_modal(cdp, "!mounted_modal_open('primary')")?;
    let backdrop = mounted_modal_facts(cdp)?;
    if backdrop["active_id"] != "mounted-modal-primary-invoker"
        || backdrop["primary_closes"].as_u64() != Some(2)
        || backdrop["background_clicks"].as_u64() != Some(0)
    {
        return Err(format!("mounted-modal.backdrop-mismatch:{backdrop}"));
    }

    click_mounted_modal(cdp, "#mounted-modal-primary-invoker")?;
    wait_mounted_modal(cdp, "mounted_modal_open('primary')")?;
    // The primary modal backdrop intentionally intercepts pointer input. Open
    // the sibling through the application-owned DOM handler so the scenario
    // exercises sibling isolation without pretending the backdrop is passable.
    evaluate_mounted_modal(
        cdp,
        "document.querySelector('#mounted-modal-secondary-invoker').click()",
    )?;
    wait_mounted_modal(cdp, "mounted_modal_open('secondary')")?;
    wait_mounted_modal(cdp, "mounted_modal_inside('secondary')")?;
    wait_mounted_modal(
        cdp,
        "window.__metDialogRuntime?.top()?.id === 'mounted-modal-secondary'",
    )?;
    let both = mounted_modal_facts(cdp)?;
    if both["primary_open"] != "true" {
        return Err("mounted-modal.second-open-closed-first".to_string());
    }
    let sibling_aria = mounted_modal_aria(cdp)?;
    if sibling_aria["distinct"] != true
        || sibling_aria["secondary"]["role"] != "dialog"
        || sibling_aria["secondary"]["modal"] != "true"
        || sibling_aria["secondary"]["name"] != "Secondary dialog"
        || sibling_aria["secondary"]["described"] != true
    {
        return Err(format!("mounted-modal.sibling-aria-mismatch:{sibling_aria}"));
    }

    dispatch_modal_key(cdp, "Escape", "Escape", 27, 0)?;
    wait_mounted_modal(cdp, "!mounted_modal_open('secondary')")?;
    let scoped = mounted_modal_facts(cdp)?;
    if scoped["primary_open"] != "true"
        || scoped["secondary_closes"].as_u64() != Some(1)
        // The secondary invoker is outside the still-open primary modal, so
        // the primary's trap must recapture focus rather than restore it to an
        // unreachable background control.
        || scoped["active_inside_primary"] != true
        || scoped["active_inside_secondary"] != false
    {
        return Err(format!("mounted-modal.sibling-escape-leaked:{scoped}"));
    }

    click_mounted_modal(cdp, "[data-testid=mounted-modal-primary-dismiss]")?;
    wait_mounted_modal(cdp, "!mounted_modal_open('primary')")?;
    let dismissed = mounted_modal_facts(cdp)?;
    if dismissed["primary_open"] != "false"
        || dismissed["primary_closes"].as_u64() != Some(3)
        || dismissed["dismiss_count"].as_u64() != Some(1)
        || dismissed["primary_actions"].as_u64() != Some(0)
        || dismissed["secondary_actions"].as_u64() != Some(0)
        || dismissed["active_id"] != "mounted-modal-primary-invoker"
        || dismissed["field_value"] != "m"
    {
        return Err(format!("mounted-modal.dismiss-close-mismatch:{dismissed}"));
    }

    Ok(json!({
        "schema": "rats.modal-focus.browser.v1",
        "scenario": "dialog.modal-focus-isolation.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-overlay-dialog.v1",
        "delivery": "browser-automation",
        "aria_role": "pass",
        "aria_modal": "pass",
        "accessible_name": "pass",
        "accessible_description": "pass",
        "initial_focus": "pass",
        "tab_cycle": "pass",
        "shift_tab_cycle": "pass",
        "escape_close": "pass",
        "focus_return": "pass",
        "background_key_isolation": "pass",
        "backdrop_close": "pass",
        "sibling_isolation": "pass",
        "remount": "pass",
        "dismiss_enabled": "pass",
        "dismiss_close": "pass",
        "focus_observation": "dom-active-element",
        "primary_closes": dismissed["primary_closes"],
        "secondary_closes": dismissed["secondary_closes"],
        "dismiss_count": dismissed["dismiss_count"],
        "action_count": dismissed["primary_actions"],
        "background_keys": dismissed["background_keys"],
        "background_clicks": dismissed["background_clicks"],
        "field_value": dismissed["field_value"],
    }))
}

fn js_value(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_string())
}

fn install_mounted_modal_helpers(cdp: &mut Cdp) -> Result<(), String> {
    evaluate_mounted_modal(
        cdp,
        "(()=>{window.mounted_modal_open=(side)=>{const selector=side==='primary'?'#mounted-modal-primary':'#mounted-modal-secondary';const root=document.querySelector('#mounted-modal-runtime-fixture');const open=side==='primary'?root?.dataset.modalPrimaryOpen:root?.dataset.modalSecondaryOpen;return open==='true'&&document.querySelector(selector+' [role=dialog]')!==null};window.mounted_modal_inside=(side)=>{const selector=side==='primary'?'#mounted-modal-primary':'#mounted-modal-secondary';const content=document.querySelector(selector+' [role=dialog]');return !!content&&content.contains(document.activeElement)};window.mounted_modal_active=(control,testid)=>{const active=document.activeElement;if(!active)return false;if(control!==null&&active.getAttribute('data-modal-control')!==control)return false;if(testid!==null&&active.getAttribute('data-testid')!==testid)return false;return true};return true})()",
    )?;
    Ok(())
}

fn dispatch_modal_key(
    cdp: &mut Cdp,
    key: &str,
    code: &str,
    virtual_key: u16,
    modifiers: u8,
) -> Result<(), String> {
    for event_type in ["keyDown", "keyUp"] {
        cdp.call(
            "Input.dispatchKeyEvent",
            json!({
                "type": event_type,
                "key": key,
                "code": code,
                "windowsVirtualKeyCode": virtual_key,
                "nativeVirtualKeyCode": virtual_key,
                "modifiers": modifiers,
            }),
        )?;
    }
    Ok(())
}

fn click_mounted_modal(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector =
        serde_json::to_string(selector).map_err(|_| "mounted-modal.selector-invalid".to_string())?;
    let point = evaluate_mounted_modal(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center',inline:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-modal.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-modal.pointer-target-missing".to_string())?;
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

fn mounted_modal_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_modal(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-modal-runtime-fixture');const data=root?.dataset;const primary=document.querySelector('#mounted-modal-primary [role=dialog]');const secondary=document.querySelector('#mounted-modal-secondary [role=dialog]');const active=document.activeElement;return {primary_open:data?.modalPrimaryOpen,secondary_open:data?.modalSecondaryOpen,primary_closes:Number(data?.modalPrimaryCloses),secondary_closes:Number(data?.modalSecondaryCloses),primary_actions:Number(data?.modalPrimaryActions),secondary_actions:Number(data?.modalSecondaryActions),dismiss_count:Number(data?.modalDismissCount),background_keys:Number(data?.modalBackgroundKeys),background_clicks:Number(data?.modalBackgroundClicks),field_value:data?.modalFieldValue,primary_content:primary!==null&&primary!==undefined,secondary_content:secondary!==null&&secondary!==undefined,active_control:active?.getAttribute('data-modal-control')??null,active_testid:active?.getAttribute('data-testid')??null,active_id:active?.id??null,active_inside_primary:primary?primary.contains(active):false,active_inside_secondary:secondary?secondary.contains(active):false}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-modal.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-modal.facts-invalid".to_string())
}

fn mounted_modal_aria(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_modal(
        cdp,
        "JSON.stringify((()=>{const read=(selector)=>{const content=document.querySelector(selector);if(!content)return null;const labelledby=content.getAttribute('aria-labelledby');const describedby=content.getAttribute('aria-describedby');const label=labelledby?document.getElementById(labelledby):null;const description=describedby?document.getElementById(describedby):null;return {role:content.getAttribute('role'),modal:content.getAttribute('aria-modal'),name:label?.textContent?.trim()??null,description:description?.textContent?.trim()??null,named:!!label?.textContent?.trim(),described:!!description?.textContent?.trim(),label_id:labelledby}};const first=read('#mounted-modal-primary [role=dialog]');const second=read('#mounted-modal-secondary [role=dialog]');return {primary:first,secondary:second,distinct:!!first&&!!second&&first.label_id!==second.label_id}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-modal.aria-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-modal.aria-invalid".to_string())
}

fn mounted_modal_dismiss(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_modal(
        cdp,
        "JSON.stringify((()=>{const dismiss=document.querySelector('[data-testid=mounted-modal-primary-dismiss]');return {present:dismiss!==null,disabled:dismiss?.disabled??null,aria_disabled:dismiss?.getAttribute('aria-disabled')??null,type:dismiss?.getAttribute('type')??null}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-modal.dismiss-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-modal.dismiss-invalid".to_string())
}

fn evaluate_mounted_modal(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-modal.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_modal(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_modal(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-modal.marker-timeout:{expression}"))
}
