fn validate_mounted_tree(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_tree(
        cdp,
        "document.querySelector('#mounted-tree-runtime-fixture')?.dataset.mountedTreeReady === 'true'",
    )?;
    let initial = mounted_tree_facts(cdp)?;
    if initial["lifecycle"] != "mounted"
        || initial["tree_role"] != "tree"
        || initial["row_count"].as_u64() != Some(1)
        || initial["ids"] != json!(["root"])
        || initial["levels"] != json!(["1"])
        || initial["posinsets"] != json!(["1"])
        || initial["setsizes"] != json!(["1"])
        || initial["expanded_attrs"] != json!(["false"])
        || initial["selected_ids"] != json!([])
        || initial["toggles"].as_u64() != Some(0)
        || initial["selections"].as_u64() != Some(0)
    {
        return Err(format!("mounted-tree.initial-state-mismatch:{initial}"));
    }

    click_mounted_tree(cdp, "#mounted-tree-instance li[data-tree-node-id=root] .met-tree-toggle")?;
    wait_mounted_tree(cdp, "mounted_tree_row_count() === 3")?;
    let expanded = mounted_tree_facts(cdp)?;
    if expanded["ids"] != json!(["root", "alpha", "beta"])
        || expanded["levels"] != json!(["1", "2", "2"])
        || expanded["posinsets"] != json!(["1", "1", "2"])
        || expanded["setsizes"] != json!(["1", "2", "2"])
        || expanded["expanded_attrs"] != json!(["true", "false", Value::Null])
        || expanded["toggles"].as_u64() != Some(1)
        || expanded["expanded"] != "root"
        || expanded["active_row"] != "root"
    {
        return Err(format!("mounted-tree.pointer-expand-mismatch:{expanded}"));
    }

    focus_mounted_tree_active(cdp)?;
    dispatch_mounted_tree_key(cdp, "ArrowRight", "ArrowRight", 39, 0)?;
    wait_mounted_tree(cdp, "mounted_tree_active_row() === 'alpha'")?;
    focus_mounted_tree_active(cdp)?;
    let first_child = mounted_tree_facts(cdp)?;
    if first_child["active_id"] != "alpha" || first_child["active_role"] != "treeitem" {
        return Err(format!(
            "mounted-tree.right-arrow-first-child-mismatch:{first_child}"
        ));
    }

    dispatch_mounted_tree_key(cdp, "ArrowDown", "ArrowDown", 40, 0)?;
    wait_mounted_tree(cdp, "mounted_tree_active_row() === 'beta'")?;
    focus_mounted_tree_active(cdp)?;
    if mounted_tree_facts(cdp)?["active_id"] != "beta" {
        return Err("mounted-tree.down-arrow-focus-join-mismatch".to_string());
    }
    dispatch_mounted_tree_key(cdp, "ArrowUp", "ArrowUp", 38, 0)?;
    wait_mounted_tree(cdp, "mounted_tree_active_row() === 'alpha'")?;
    focus_mounted_tree_active(cdp)?;
    if mounted_tree_facts(cdp)?["toggles"].as_u64() != Some(1) {
        return Err("mounted-tree.traversal-emitted-expansion".to_string());
    }

    dispatch_mounted_tree_key(cdp, "ArrowRight", "ArrowRight", 39, 0)?;
    wait_mounted_tree(cdp, "mounted_tree_row_count() === 4")?;
    let child_expanded = mounted_tree_facts(cdp)?;
    if child_expanded["ids"] != json!(["root", "alpha", "leaf", "beta"])
        || child_expanded["levels"] != json!(["1", "2", "3", "2"])
        || child_expanded["expanded"] != "alpha,root"
        || child_expanded["toggles"].as_u64() != Some(2)
        || child_expanded["active_row"] != "alpha"
    {
        return Err(format!(
            "mounted-tree.keyboard-expand-mismatch:{child_expanded}"
        ));
    }

    dispatch_mounted_tree_key(cdp, "Enter", "Enter", 13, 0)?;
    wait_mounted_tree(cdp, "mounted_tree_selected() === 'alpha'")?;
    let selected = mounted_tree_facts(cdp)?;
    if selected["selections"].as_u64() != Some(1)
        || selected["last_selected"] != "alpha"
        || selected["selected_ids"] != json!(["alpha"])
    {
        return Err(format!("mounted-tree.selection-mismatch:{selected}"));
    }

    dispatch_mounted_tree_key(cdp, "ArrowLeft", "ArrowLeft", 37, 0)?;
    wait_mounted_tree(cdp, "mounted_tree_row_count() === 3")?;
    let collapsed = mounted_tree_facts(cdp)?;
    if collapsed["ids"] != json!(["root", "alpha", "beta"])
        || collapsed["expanded"] != "root"
        || collapsed["toggles"].as_u64() != Some(3)
        || collapsed["selections"].as_u64() != Some(1)
    {
        return Err(format!(
            "mounted-tree.keyboard-collapse-mismatch:{collapsed}"
        ));
    }

    dispatch_mounted_tree_key(cdp, "ArrowDown", "ArrowDown", 40, 0)?;
    wait_mounted_tree(cdp, "mounted_tree_active_row() === 'beta'")?;
    focus_mounted_tree_active(cdp)?;
    // A leaf refuses expansion without emitting a toggle or a selection.
    dispatch_mounted_tree_key(cdp, "ArrowRight", "ArrowRight", 39, 0)?;
    thread::sleep(POLL);
    let leaf_refused = mounted_tree_facts(cdp)?;
    if leaf_refused["active_row"] != "beta"
        || leaf_refused["toggles"].as_u64() != Some(3)
        || leaf_refused["selections"].as_u64() != Some(1)
        || leaf_refused["row_count"].as_u64() != Some(3)
    {
        return Err(format!(
            "mounted-tree.leaf-expansion-refused:{leaf_refused}"
        ));
    }

    click_mounted_tree(cdp, "#mounted-tree-cleanup")?;
    wait_mounted_tree(
        cdp,
        "document.querySelector('#mounted-tree-runtime-fixture')?.dataset.mountedTreeLifecycle === 'cleaned'",
    )?;
    let cleaned = mounted_tree_facts(cdp)?;
    if cleaned["cleanup_marker"] != Value::Bool(true)
        || cleaned["row_count"].as_u64() != Some(0)
    {
        return Err(format!("mounted-tree.cleanup-mismatch:{cleaned}"));
    }
    click_mounted_tree(cdp, "#mounted-tree-remount")?;
    wait_mounted_tree(
        cdp,
        "document.querySelector('#mounted-tree-runtime-fixture')?.dataset.mountedTreeLifecycle === 'remounted'",
    )?;
    let remounted = mounted_tree_facts(cdp)?;
    if remounted["row_count"].as_u64() != Some(1)
        || remounted["toggles"].as_u64() != Some(0)
        || remounted["selections"].as_u64() != Some(0)
        || remounted["selected_ids"] != json!([])
        || remounted["expanded"] != ""
    {
        return Err(format!("mounted-tree.remount-mismatch:{remounted}"));
    }

    Ok(json!({
        "schema": "rats.mounted-tree.browser.v1",
        "scenario": "tree.pointer-keyboard-expand-collapse-select.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-tree.v1",
        "delivery": "browser-automation",
        "tree_role": "pass",
        "treeitem_roles": "pass",
        "level_posinset_setsize": "pass",
        "pointer_expand": "pass",
        "keyboard_first_child": "pass",
        "keyboard_sibling_traversal": "pass",
        "keyboard_expand": "pass",
        "keyboard_select": "pass",
        "keyboard_collapse": "pass",
        "leaf_expansion_refused": "pass",
        "controlled_expansion": "pass",
        "cleanup": "pass",
        "remount": "pass",
        "focus_observation": "dom-active-element",
        "row_count": 4,
        "toggle_count": 3,
        "selection_count": 1,
    }))
}

fn install_mounted_tree_helpers(cdp: &mut Cdp) -> Result<(), String> {
    evaluate_mounted_tree(
        cdp,
        "(()=>{\
            window.mounted_tree_row_count=()=>document.querySelectorAll('#mounted-tree-instance li[role=treeitem]').length;\
            window.mounted_tree_active_row=()=>document.querySelector('#mounted-tree-instance li.met-tree-row-active')?.getAttribute('data-tree-node-id')??null;\
            window.mounted_tree_selected=()=>document.querySelector('#mounted-tree-instance')?.dataset.treeSelected??'';\
        })()",
    )?;
    Ok(())
}

fn mounted_tree_facts(cdp: &mut Cdp) -> Result<Value, String> {
    install_mounted_tree_helpers(cdp)?;
    let result = evaluate_mounted_tree(
        cdp,
        "JSON.stringify((()=>{\
            const root=document.querySelector('#mounted-tree-runtime-fixture');\
            const data=document.querySelector('#mounted-tree-instance')?.dataset;\
            const rows=[...document.querySelectorAll('#mounted-tree-instance li[role=treeitem]')];\
            const active=document.activeElement;\
            return {\
                lifecycle:root?.dataset.mountedTreeLifecycle??null,\
                expanded:data?.treeExpanded??null,\
                selected:data?.treeSelected??null,\
                toggles:Number(data?.treeToggles??0),\
                selections:Number(data?.treeSelections??0),\
                last_selected:data?.treeLastSelected??null,\
                cleanup_marker:document.querySelector('#mounted-tree-cleanup-marker')!==null,\
                tree_role:document.querySelector('#mounted-tree-instance ul.met-tree')?.getAttribute('role')??null,\
                row_count:rows.length,\
                ids:rows.map(row=>row.getAttribute('data-tree-node-id')),\
                levels:rows.map(row=>row.getAttribute('aria-level')),\
                posinsets:rows.map(row=>row.getAttribute('aria-posinset')),\
                setsizes:rows.map(row=>row.getAttribute('aria-setsize')),\
                expanded_attrs:rows.map(row=>row.getAttribute('aria-expanded')),\
                selected_ids:rows.filter(row=>row.getAttribute('aria-selected')==='true').map(row=>row.getAttribute('data-tree-node-id')),\
                active_row:document.querySelector('#mounted-tree-instance li.met-tree-row-active')?.getAttribute('data-tree-node-id')??null,\
                active_id:active?.getAttribute('data-tree-node-id')??null,\
                active_role:active?.getAttribute('role')??null,\
            };\
        })())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-tree.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-tree.facts-invalid".to_string())
}

fn evaluate_mounted_tree(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-tree.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_tree(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_tree(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-tree.marker-timeout:{expression}"))
}

fn focus_mounted_tree_active(cdp: &mut Cdp) -> Result<(), String> {
    evaluate_mounted_tree(
        cdp,
        "document.querySelector('#mounted-tree-instance li.met-tree-row-active')?.focus()",
    )?;
    Ok(())
}

fn click_mounted_tree(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector =
        serde_json::to_string(selector).map_err(|_| "mounted-tree.selector-invalid".to_string())?;
    let point = evaluate_mounted_tree(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center',inline:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-tree.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-tree.pointer-target-missing".to_string())?;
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

fn dispatch_mounted_tree_key(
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
