fn validate_mounted_command_palette(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_command_palette(
        cdp,
        "document.querySelector('#mounted-command-palette-runtime-fixture')?.dataset.mountedCommandPaletteReady === 'true'",
    )?;
    let initial = mounted_command_palette_facts(cdp)?;
    if initial["lifecycle"] != "mounted"
        || initial["open"] != "false"
        || initial["opens"].as_u64() != Some(0)
        || initial["selections"].as_u64() != Some(0)
        || initial["closes"].as_u64() != Some(0)
        || initial["input_present"] != Value::Bool(false)
        || initial["row_count"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-command-palette.initial-state-mismatch:{initial}"
        ));
    }

    click_mounted_command_palette(cdp, "#mounted-command-palette-open")?;
    wait_mounted_command_palette(cdp, "mounted_command_palette_open() && mounted_command_palette_focused()")?;
    let opened = mounted_command_palette_facts(cdp)?;
    if opened["row_count"].as_u64() != Some(3)
        || opened["listbox"] != Value::Bool(true)
        || opened["selected_ids"] != json!(["action.save"])
        || opened["disabled_ids"] != json!(["action.build"])
        || opened["focused"] != Value::Bool(true)
        || opened["opens"].as_u64() != Some(1)
    {
        return Err(format!(
            "mounted-command-palette.open-state-mismatch:{opened}"
        ));
    }

    cdp.call("Input.insertText", json!({"text": "open"}))?;
    wait_mounted_command_palette(
        cdp,
        "document.querySelectorAll('#mounted-command-palette-instance [role=option]').length === 1",
    )?;
    let filtered = mounted_command_palette_facts(cdp)?;
    if filtered["row_count"].as_u64() != Some(1)
        || filtered["selected_ids"] != json!(["action.open"])
        || filtered["marked_chars"].as_u64().unwrap_or(0) < 4
        || filtered["selections"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-command-palette.filter-mismatch:{filtered}"
        ));
    }

    dispatch_mounted_command_palette_key(cdp, "Enter", "Enter", 13, 0)?;
    wait_mounted_command_palette(cdp, "mounted_command_palette_closed()")?;
    let selected = mounted_command_palette_facts(cdp)?;
    if selected["open"] != "false"
        || selected["input_present"] != Value::Bool(false)
        || selected["selections"].as_u64() != Some(1)
        || selected["last_selection"] != "action.open"
        || selected["closes"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-command-palette.activation-mismatch:{selected}"
        ));
    }

    click_mounted_command_palette(cdp, "#mounted-command-palette-open")?;
    wait_mounted_command_palette(cdp, "mounted_command_palette_open() && mounted_command_palette_focused()")?;
    cdp.call("Input.insertText", json!({"text": "bui"}))?;
    wait_mounted_command_palette(
        cdp,
        "document.querySelectorAll('#mounted-command-palette-instance [role=option]').length === 1",
    )?;
    let disabled = mounted_command_palette_facts(cdp)?;
    if disabled["disabled_ids"] != json!(["action.build"])
        // The shared model focuses the only match even when it is disabled;
        // aria-disabled and the refused activation are the authority facts.
        || disabled["selected_ids"] != json!(["action.build"])
        || disabled["selections"].as_u64() != Some(1)
    {
        return Err(format!(
            "mounted-command-palette.disabled-target-mismatch:{disabled}"
        ));
    }
    // A disabled row cannot be activated by keyboard or pointer.
    dispatch_mounted_command_palette_key(cdp, "Enter", "Enter", 13, 0)?;
    click_mounted_command_palette(cdp, "[data-command-id=\"action.build\"]")?;
    thread::sleep(POLL);
    let refused = mounted_command_palette_facts(cdp)?;
    if refused["open"] != "true"
        || refused["selections"].as_u64() != Some(1)
        || refused["closes"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-command-palette.disabled-activation-refused:{refused}"
        ));
    }

    // The pointer click on the disabled row moved browser focus to the body;
    // join the input again before delivering the dismissal key.
    evaluate_mounted_command_palette(
        cdp,
        "document.querySelector('#mounted-command-palette-instance .met-command-palette-input')?.focus()",
    )?;
    wait_mounted_command_palette(cdp, "mounted_command_palette_focused()")?;
    dispatch_mounted_command_palette_key(cdp, "Escape", "Escape", 27, 0)?;
    wait_mounted_command_palette(cdp, "mounted_command_palette_closed()")?;
    let escaped = mounted_command_palette_facts(cdp)?;
    if escaped["selections"].as_u64() != Some(1)
        || escaped["closes"].as_u64() != Some(1)
    {
        return Err(format!(
            "mounted-command-palette.escape-mismatch:{escaped}"
        ));
    }

    click_mounted_command_palette(cdp, "#mounted-command-palette-cleanup")?;
    wait_mounted_command_palette(
        cdp,
        "document.querySelector('#mounted-command-palette-runtime-fixture')?.dataset.mountedCommandPaletteLifecycle === 'cleaned'",
    )?;
    let cleaned = mounted_command_palette_facts(cdp)?;
    if cleaned["cleanup_marker"] != Value::Bool(true)
        || cleaned["input_present"] != Value::Bool(false)
    {
        return Err(format!(
            "mounted-command-palette.cleanup-mismatch:{cleaned}"
        ));
    }
    click_mounted_command_palette(cdp, "#mounted-command-palette-remount")?;
    wait_mounted_command_palette(
        cdp,
        "document.querySelector('#mounted-command-palette-runtime-fixture')?.dataset.mountedCommandPaletteLifecycle === 'remounted'",
    )?;
    let remounted = mounted_command_palette_facts(cdp)?;
    if remounted["open"] != "false"
        || remounted["opens"].as_u64() != Some(0)
        || remounted["selections"].as_u64() != Some(0)
        || remounted["closes"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-command-palette.remount-mismatch:{remounted}"
        ));
    }

    Ok(json!({
        "schema": "rats.mounted-command-palette.browser.v1",
        "scenario": "command-palette.filter-keyboard-pointer-disabled.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-command-palette.v1",
        "delivery": "browser-automation",
        "listbox_role": "pass",
        "option_role": "pass",
        "initial_selection": "pass",
        "query_filter": "pass",
        "match_highlight": "pass",
        "keyboard_activation": "pass",
        "disabled_row_state": "pass",
        "disabled_activation_refused": "pass",
        "escape_dismiss": "pass",
        "cleanup": "pass",
        "remount": "pass",
        "focus_observation": "dom-active-element",
        "option_count": 3,
        "filtered_count": 1,
        "selection_count": 1,
        "close_count": 1,
    }))
}

fn install_mounted_command_palette_helpers(cdp: &mut Cdp) -> Result<(), String> {
    evaluate_mounted_command_palette(
        cdp,
        "(()=>{\
            window.mounted_command_palette_open=()=>document.querySelector('#mounted-command-palette-instance')?.dataset.paletteOpen==='true';\
            window.mounted_command_palette_closed=()=>document.querySelector('#mounted-command-palette-instance')?.dataset.paletteOpen==='false'&&document.querySelector('#mounted-command-palette-instance .met-command-palette-input')===null;\
            window.mounted_command_palette_focused=()=>document.activeElement===document.querySelector('#mounted-command-palette-instance .met-command-palette-input');\
        })()",
    )?;
    Ok(())
}

fn mounted_command_palette_facts(cdp: &mut Cdp) -> Result<Value, String> {
    install_mounted_command_palette_helpers(cdp)?;
    let result = evaluate_mounted_command_palette(
        cdp,
        "JSON.stringify((()=>{\
            const root=document.querySelector('#mounted-command-palette-runtime-fixture');\
            const data=document.querySelector('#mounted-command-palette-instance')?.dataset;\
            const rows=[...document.querySelectorAll('#mounted-command-palette-instance [role=option]')];\
            const input=document.querySelector('#mounted-command-palette-instance .met-command-palette-input');\
            return {\
                lifecycle:root?.dataset.mountedCommandPaletteLifecycle??null,\
                open:data?.paletteOpen??null,\
                opens:Number(data?.paletteOpens??0),\
                selections:Number(data?.paletteSelections??0),\
                closes:Number(data?.paletteCloses??0),\
                last_selection:data?.paletteLastSelection??null,\
                cleanup_marker:document.querySelector('#mounted-command-palette-cleanup-marker')!==null,\
                input_present:input!==null,\
                focused:document.activeElement===input,\
                listbox:document.querySelector('#mounted-command-palette-instance ul[role=listbox]')!==null,\
                row_count:rows.length,\
                selected_ids:rows.filter(row=>row.getAttribute('aria-selected')==='true').map(row=>row.getAttribute('data-command-id')),\
                disabled_ids:rows.filter(row=>row.getAttribute('aria-disabled')==='true').map(row=>row.getAttribute('data-command-id')),\
                marked_chars:document.querySelectorAll('#mounted-command-palette-instance .met-command-palette-label mark').length,\
                empty_row:document.querySelector('#mounted-command-palette-instance .met-command-palette-empty')!==null,\
            };\
        })())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-command-palette.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-command-palette.facts-invalid".to_string())
}

fn evaluate_mounted_command_palette(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-command-palette.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_command_palette(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_command_palette(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!(
        "mounted-command-palette.marker-timeout:{expression}"
    ))
}

fn click_mounted_command_palette(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-command-palette.selector-invalid".to_string())?;
    let point = evaluate_mounted_command_palette(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center',inline:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-command-palette.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-command-palette.pointer-target-missing".to_string())?;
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

fn dispatch_mounted_command_palette_key(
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
