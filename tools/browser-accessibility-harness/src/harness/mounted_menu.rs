fn validate_mounted_menu(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_menu(
        cdp,
        "document.querySelector('#mounted-menu-runtime-fixture')?.dataset.mountedMenuReady === 'true'",
    )?;
    let initial = mounted_menu_facts(cdp)?;
    if initial["lifecycle"] != "mounted"
        || initial["open"] != "false"
        || initial["open_changes"].as_u64() != Some(0)
        || initial["selections"].as_u64() != Some(0)
        || initial["actions"].as_u64() != Some(0)
        || initial["disabled_callbacks"].as_u64() != Some(0)
        || initial["menu_present"] != Value::Bool(false)
        || initial["item_count"].as_u64() != Some(0)
        || initial["trigger_haspopup"] != "menu"
    {
        return Err(format!("mounted-menu.initial-state-mismatch:{initial}"));
    }

    right_click_mounted_menu(cdp, "#mounted-menu-trigger")?;
    wait_mounted_menu(cdp, "mounted_menu_context_events() >= 1")?;
    if !mounted_menu_open_marker(cdp)? {
        let delivered = mounted_menu_facts(cdp)?;
        return Err(format!(
            "mounted-menu.context-event-did-not-open:{delivered}"
        ));
    }
    let opened = mounted_menu_facts(cdp)?;
    if opened["menu_state"] != "open"
        || opened["menu_orientation"] != "vertical"
        || opened["item_count"].as_u64() != Some(3)
        || opened["disabled_count"].as_u64() != Some(1)
        || opened["trigger_expanded"] != "true"
    {
        return Err(format!("mounted-menu.open-state-mismatch:{opened}"));
    }
    if opened["item_labels"] != json!(["Copy", "Paste (disabled)", "Delete"]) {
        return Err(format!("mounted-menu.item-labels-mismatch:{opened}"));
    }

    dispatch_mounted_menu_key(cdp, "ArrowDown", "ArrowDown", 40, 0)?;
    wait_mounted_menu(
        cdp,
        "mounted_menu_active_role() === 'menuitem' && mounted_menu_active_text() === 'Copy'",
    )?;
    dispatch_mounted_menu_key(cdp, "ArrowDown", "ArrowDown", 40, 0)?;
    wait_mounted_menu(cdp, "mounted_menu_active_text() === 'Paste (disabled)'")?;
    // The primitive keeps disabled items in the roving order but refuses
    // activation. Enter must not select, close, or run the disabled callback.
    dispatch_mounted_menu_key(cdp, "Enter", "Enter", 13, 0)?;
    thread::sleep(POLL);
    let refused = mounted_menu_facts(cdp)?;
    if refused["open"] != "true"
        || refused["selections"].as_u64() != Some(0)
        || refused["disabled_callbacks"].as_u64() != Some(0)
        || refused["active_text"] != "Paste (disabled)"
    {
        return Err(format!("mounted-menu.disabled-activation-refused:{refused}"));
    }

    dispatch_mounted_menu_key(cdp, "ArrowDown", "ArrowDown", 40, 0)?;
    wait_mounted_menu(cdp, "mounted_menu_active_text() === 'Delete'")?;
    dispatch_mounted_menu_key(cdp, "Enter", "Enter", 13, 0)?;
    wait_mounted_menu(cdp, "mounted_menu_closed()")?;
    let selected = mounted_menu_facts(cdp)?;
    if selected["open"] != "false"
        || selected["selections"].as_u64() != Some(1)
        || selected["last_selection"] != "delete"
        || selected["actions"].as_u64() != Some(1)
        || selected["menu_present"] != Value::Bool(false)
        || selected["body_pointer_events"] != "auto"
    {
        return Err(format!("mounted-menu.activation-mismatch:{selected}"));
    }

    right_click_mounted_menu(cdp, "#mounted-menu-trigger")?;
    wait_mounted_menu(cdp, "mounted_menu_open()")?;
    dispatch_mounted_menu_key(cdp, "Escape", "Escape", 27, 0)?;
    wait_mounted_menu(cdp, "mounted_menu_closed()")?;
    let escaped = mounted_menu_facts(cdp)?;
    if escaped["selections"].as_u64() != Some(1)
        || escaped["disabled_callbacks"].as_u64() != Some(0)
        || escaped["body_pointer_events"] != "auto"
    {
        return Err(format!("mounted-menu.escape-mismatch:{escaped}"));
    }

    click_mounted_menu(cdp, "#mounted-menu-cleanup")?;
    wait_mounted_menu(
        cdp,
        "document.querySelector('#mounted-menu-runtime-fixture')?.dataset.mountedMenuLifecycle === 'cleaned'",
    )?;
    let cleaned = mounted_menu_facts(cdp)?;
    if cleaned["cleanup_marker"] != Value::Bool(true) || cleaned["menu_present"] != Value::Bool(false) {
        return Err(format!("mounted-menu.cleanup-mismatch:{cleaned}"));
    }
    click_mounted_menu(cdp, "#mounted-menu-remount")?;
    wait_mounted_menu(
        cdp,
        "document.querySelector('#mounted-menu-runtime-fixture')?.dataset.mountedMenuLifecycle === 'remounted'",
    )?;
    let remounted = mounted_menu_facts(cdp)?;
    if remounted["open"] != "false"
        || remounted["open_changes"].as_u64() != Some(0)
        || remounted["selections"].as_u64() != Some(0)
        || remounted["actions"].as_u64() != Some(0)
    {
        return Err(format!("mounted-menu.remount-mismatch:{remounted}"));
    }

    Ok(json!({
        "schema": "rats.mounted-menu.browser.v1",
        "scenario": "menu.context-keyboard-disabled-dismiss.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "dioxus-primitives-context-menu.v1",
        "delivery": "browser-automation",
        "context_open": "pass",
        "trigger_haspopup": "pass",
        "menu_role": "pass",
        "menu_orientation": "pass",
        "item_roles": "pass",
        "disabled_item_state": "pass",
        "roving_focus": "pass",
        "disabled_activation_refused": "pass",
        "activation_selects": "pass",
        "escape_dismiss": "pass",
        "pointer_event_cleanup": "pass",
        "cleanup": "pass",
        "remount": "pass",
        "focus_observation": "dom-active-element",
        "item_count": 3,
        "disabled_count": 1,
        "selection_count": 1,
        "disabled_callbacks": 0,
    }))
}

fn install_mounted_menu_helpers(cdp: &mut Cdp) -> Result<(), String> {
    evaluate_mounted_menu(
        cdp,
        "(()=>{\
            window.mounted_menu_open=()=>document.querySelector('#mounted-menu-instance')?.dataset.menuOpen==='true'&&document.querySelector('#mounted-menu-instance [role=menu]')!==null;\
            window.mounted_menu_closed=()=>document.querySelector('#mounted-menu-instance')?.dataset.menuOpen==='false'&&document.querySelector('#mounted-menu-instance [role=menu]')===null;\
            window.mounted_menu_active_role=()=>document.activeElement?.getAttribute('role')??null;\
            window.mounted_menu_active_text=()=>document.activeElement?.textContent?.trim()??null;\
            window.mounted_menu_context_events=()=>Number(document.querySelector('#mounted-menu-instance')?.dataset.menuContextEvents??0);\
        })()",
    )?;
    Ok(())
}

fn mounted_menu_facts(cdp: &mut Cdp) -> Result<Value, String> {
    install_mounted_menu_helpers(cdp)?;
    let result = evaluate_mounted_menu(
        cdp,
        "JSON.stringify((()=>{\
            const root=document.querySelector('#mounted-menu-runtime-fixture');\
            const data=document.querySelector('#mounted-menu-instance')?.dataset;\
            const menu=document.querySelector('#mounted-menu-instance [role=menu]');\
            const items=[...document.querySelectorAll('#mounted-menu-instance [role=menuitem]')];\
            const active=document.activeElement;\
            const trigger=document.querySelector('#mounted-menu-instance [role=button][aria-haspopup=menu]');\
            return {\
                lifecycle:root?.dataset.mountedMenuLifecycle??null,\
                open:data?.menuOpen??null,\
                open_changes:Number(data?.menuOpenChanges??0),\
                selections:Number(data?.menuSelections??0),\
                last_selection:data?.menuLastSelection??null,\
                actions:Number(data?.menuActions??0),\
                disabled_callbacks:Number(data?.menuDisabledCallbacks??0),\
                context_events:Number(data?.menuContextEvents??0),\
                cleanup_marker:document.querySelector('#mounted-menu-cleanup-marker')!==null,\
                menu_present:menu!==null,\
                menu_state:menu?.getAttribute('data-state')??null,\
                menu_orientation:menu?.getAttribute('aria-orientation')??null,\
                item_count:items.length,\
                item_labels:items.map(item=>item.textContent?.trim()??''),\
                disabled_count:items.filter(item=>item.getAttribute('aria-disabled')==='true').length,\
                focusable_count:items.filter(item=>item.getAttribute('tabindex')==='0').length,\
                active_role:active?.getAttribute('role')??null,\
                active_text:active?.textContent?.trim()??null,\
                trigger_haspopup:trigger?.getAttribute('aria-haspopup')??null,\
                trigger_expanded:trigger?.getAttribute('aria-expanded')??null,\
                body_pointer_events:document.body.style.pointerEvents||'auto',\
            };\
        })())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-menu.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-menu.facts-invalid".to_string())
}

fn evaluate_mounted_menu(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-menu.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn mounted_menu_open_marker(cdp: &mut Cdp) -> Result<bool, String> {
    Ok(evaluate_mounted_menu(cdp, "mounted_menu_open()")? == Value::Bool(true))
}

fn wait_mounted_menu(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_menu(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-menu.marker-timeout:{expression}"))
}

fn click_mounted_menu(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    click_mounted_menu_button(cdp, selector, "left", 1)
}

fn right_click_mounted_menu(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    click_mounted_menu_button(cdp, selector, "right", 2)
}

fn click_mounted_menu_button(
    cdp: &mut Cdp,
    selector: &str,
    button: &str,
    buttons: u8,
) -> Result<(), String> {
    let selector =
        serde_json::to_string(selector).map_err(|_| "mounted-menu.selector-invalid".to_string())?;
    let point = evaluate_mounted_menu(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center',inline:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-menu.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-menu.pointer-target-missing".to_string())?;
    cdp.call(
        "Input.dispatchMouseEvent",
        json!({"type":"mousePressed","x":x,"y":y,"button":button,"buttons":buttons,"clickCount":1}),
    )?;
    cdp.call(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseReleased","x":x,"y":y,"button":button,"buttons":0,"clickCount":1}),
    )?;
    Ok(())
}

fn dispatch_mounted_menu_key(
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
