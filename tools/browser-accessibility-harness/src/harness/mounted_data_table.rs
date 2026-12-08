// Mounted rich data-table scenario over the production met_widgets::DataTable.
// Browser-automation delivery only; no screen-reader or cross-browser claim.

fn validate_mounted_data_table(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_data_table(
        cdp,
        "document.querySelector('#mounted-data-table-runtime-fixture')?.dataset.mountedDataTableReady === 'true'",
    )?;
    let facts = mounted_data_table_facts(cdp)?;
    if facts["header_scopes"] != "col,col,col" {
        return Err(format!("mounted-data-table.header-scope-mismatch:{facts}"));
    }
    if facts["header_rich"].as_u64() != Some(2)
        || facts["header_label"].as_str() != Some("Run;Status")
        || facts["header_link"] != "/columns/run"
    {
        return Err(format!("mounted-data-table.rich-header-mismatch:{facts}"));
    }
    if facts["group_count"].as_u64() != Some(2)
        || facts["group_spans"] != "3,3"
        || facts["group_scopes"] != "colgroup,colgroup"
        || facts["group_order"] != "day-1:run-1,day-2:run-2"
    {
        return Err(format!("mounted-data-table.group-span-mismatch:{facts}"));
    }
    if facts["row_numbers"] != "1,2"
        || facts["row_count"].as_u64() != Some(2)
        || facts["row_link_hrefs"] != "/runs/run-1?copy=exact,/runs/run-2?copy=exact"
        || facts["row_button_count"].as_u64() != Some(2)
        || facts["row_svg_count"].as_u64() != Some(2)
        || facts["selected"].as_str() != Some("true,false")
        || facts["tabindex"] != "0,0"
    {
        return Err(format!("mounted-data-table.rich-row-mismatch:{facts}"));
    }
    if facts["empty_message"] != "No data available"
        || facts["long_text_chars"]
            .as_u64()
            .is_none_or(|chars| chars <= 200)
        || facts["diagnostic_count"].as_u64() != Some(5)
    {
        return Err(format!("mounted-data-table.content-state-mismatch:{facts}"));
    }
    let messages = facts["diagnostics"]
        .as_str()
        .ok_or_else(|| "mounted-data-table.diagnostics-missing".to_string())?;
    for expected in [
        "Duplicate row id: dup",
        "Row at index 2 has no id",
        "Group bad-out-of-bounds starts outside the supplied rows: 9",
        "Group bad-start-two shares a start row with another group",
        "Row  has 1 cells; the table declares 2 columns",
    ] {
        if !messages.contains(expected) {
            return Err(format!("mounted-data-table.diagnostic-missing:{expected}"));
        }
    }
    if facts["row_clicks"].as_u64() != Some(0)
        || facts["row_activations"].as_u64() != Some(0)
        || facts["link_clicks"].as_u64() != Some(0)
        || facts["modified_clicks"].as_u64() != Some(0)
        || facts["button_clicks"].as_u64() != Some(0)
        || facts["sort_calls"].as_u64() != Some(0)
    {
        return Err("mounted-data-table.initial-counters-mismatch".to_string());
    }

    click_mounted_data_table(cdp, "[data-run-link=\"run-1\"]", 0, false)?;
    thread::sleep(POLL);
    let linked = mounted_data_table_counters(cdp)?;
    if linked["link_clicks"].as_u64() != Some(1)
        || linked["row_clicks"].as_u64() != Some(0)
        || linked["row_activations"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-data-table.nested-link-activated-row:{linked}"
        ));
    }

    click_mounted_data_table(cdp, "[data-run-link=\"run-1\"]", 2, false)?;
    thread::sleep(POLL);
    let modified = mounted_data_table_counters(cdp)?;
    if modified["modified_clicks"].as_u64() != Some(1)
        || modified["link_clicks"].as_u64() != Some(1)
        || modified["row_clicks"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-data-table.modified-click-mismatch:{modified}"
        ));
    }
    let href = evaluate_mounted_data_table(
        cdp,
        r#"document.querySelector('[data-run-link="run-1"]')?.getAttribute('href')"#,
    )?;
    if href != "/runs/run-1?copy=exact" {
        return Err("mounted-data-table.copy-link-href-lost".to_string());
    }

    click_mounted_data_table(cdp, "[data-run-button=\"run-1\"]", 0, false)?;
    thread::sleep(POLL);
    let button = mounted_data_table_counters(cdp)?;
    if button["button_clicks"].as_u64() != Some(1)
        || button["row_clicks"].as_u64() != Some(0)
        || button["row_activations"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-data-table.nested-button-activated-row:{button}"
        ));
    }

    let run_two_status =
        "#mounted-data-table-primary tbody tr:has([data-run-link=\"run-2\"]) [data-status-version]";
    click_mounted_data_table(cdp, run_two_status, 0, false)?;
    wait_mounted_data_table(
        cdp,
        r#"document.querySelector('#mounted-data-table-runtime-fixture')?.dataset.mountedDataTableSelected === 'run-2'"#,
    )?;
    thread::sleep(POLL);
    let clicked = mounted_data_table_counters(cdp)?;
    if clicked["row_clicks"].as_u64() != Some(1)
        || clicked["row_activations"].as_u64() != Some(0)
        || clicked["selected"] != "run-2"
    {
        return Err(format!("mounted-data-table.row-click-mismatch:{clicked}"));
    }

    click_mounted_data_table(cdp, run_two_status, 0, true)?;
    wait_mounted_data_table(
        cdp,
        r#"document.querySelector('#mounted-data-table-runtime-fixture')?.dataset.mountedDataTableRowActivations === '1'"#,
    )?;
    let activated = mounted_data_table_counters(cdp)?;
    if activated["row_clicks"].as_u64() != Some(3)
        || activated["row_activations"].as_u64() != Some(1)
    {
        return Err(format!(
            "mounted-data-table.pointer-activation-mismatch:{activated}"
        ));
    }

    evaluate_mounted_data_table(
        cdp,
        r#"document.querySelector('[data-run-link="run-1"]')?.closest('tr')?.focus()"#,
    )?;
    dispatch_mounted_key(cdp, "Enter", "Enter", 13)?;
    wait_mounted_data_table(
        cdp,
        r#"document.querySelector('#mounted-data-table-runtime-fixture')?.dataset.mountedDataTableRowActivations === '2'"#,
    )?;
    dispatch_mounted_key(cdp, "x", "KeyX", 88)?;
    thread::sleep(POLL);
    if mounted_data_table_counters(cdp)?["row_activations"].as_u64() != Some(2) {
        return Err("mounted-data-table.unrelated-key-activated".to_string());
    }
    dispatch_mounted_key(cdp, " ", "Space", 32)?;
    wait_mounted_data_table(
        cdp,
        r#"document.querySelector('#mounted-data-table-runtime-fixture')?.dataset.mountedDataTableRowActivations === '3'"#,
    )?;
    let keyboard = mounted_data_table_counters(cdp)?;
    if keyboard["selected"] != "run-1" {
        return Err(format!(
            "mounted-data-table.keyboard-selection-mismatch:{keyboard}"
        ));
    }

    click_mounted_data_table(cdp, "[data-header-rich=\"run\"]", 0, false)?;
    wait_mounted_data_table(
        cdp,
        r#"document.querySelector('#mounted-data-table-runtime-fixture')?.dataset.mountedDataTableSortCalls === '1'"#,
    )?;
    click_mounted_data_table(cdp, "[data-header-link=\"run\"]", 0, false)?;
    thread::sleep(POLL);
    let sorted = mounted_data_table_counters(cdp)?;
    if sorted["sort_calls"].as_u64() != Some(1) {
        return Err(format!("mounted-data-table.header-link-sorted:{sorted}"));
    }

    evaluate_mounted_data_table(
        cdp,
        r#"window.__w13DataRow=document.querySelector('[data-run-link="run-1"]')?.closest('tr');Boolean(window.__w13DataRow)"#,
    )?;
    click_mounted_data_table(cdp, "#mounted-data-table-replace-cell", 0, false)?;
    wait_mounted_data_table(
        cdp,
        r#"document.querySelector('#mounted-data-table-runtime-fixture')?.dataset.mountedDataTableVersion === '2'"#,
    )?;
    let replaced = evaluate_mounted_data_table(
        cdp,
        r#"(()=>{
            const root=document.querySelector('#mounted-data-table-runtime-fixture');
            const row=document.querySelector('[data-run-link="run-1"]')?.closest('tr');
            return {
                same_row: row===window.__w13DataRow,
                selected: root?.dataset.mountedDataTableSelected,
                aria_selected: row?.getAttribute('aria-selected'),
                status_text: row?.querySelector('[data-status-version="2"]')?.textContent?.replace(/\s+/g,' ').trim()
            };
        })()"#,
    )?;
    if replaced["same_row"] != Value::Bool(true)
        || replaced["selected"] != "run-1"
        || replaced["aria_selected"] != "true"
        || !replaced["status_text"]
            .as_str()
            .is_some_and(|text| text.contains("synced v2"))
    {
        return Err(format!(
            "mounted-data-table.replacement-lost-identity:{replaced}"
        ));
    }

    click_mounted_data_table(cdp, "#mounted-data-table-reorder", 0, false)?;
    wait_mounted_data_table(
        cdp,
        r#"document.querySelector('#mounted-data-table-runtime-fixture')?.dataset.mountedDataTableOrder === 'run-2,run-1'"#,
    )?;
    let identity = evaluate_mounted_data_table(
        cdp,
        r#"(()=>{
            const root=document.querySelector('#mounted-data-table-runtime-fixture');
            const row=document.querySelector('[data-run-link="run-1"]')?.closest('tr');
            const groups=[...document.querySelectorAll('#mounted-data-table-primary tbody tr.met-table-group')];
            return {
                selected: root?.dataset.mountedDataTableSelected,
                aria_selected: row?.getAttribute('aria-selected'),
                status_text: row?.querySelector('[data-status-version="2"]')?.textContent?.replace(/\s+/g,' ').trim(),
                link_href: row?.querySelector('[data-run-link]')?.getAttribute('href'),
                button: Boolean(row?.querySelector('[data-run-button]')),
                group_order: groups.map((group)=>`${group.querySelector('[data-group-label]')?.getAttribute('data-group-label')}:${group.nextElementSibling?.querySelector('[data-run-link]')?.getAttribute('data-run-link')}`).join(',')
            };
        })()"#,
    )?;
    if identity["selected"] != "run-1"
        || identity["aria_selected"] != "true"
        || !identity["status_text"]
            .as_str()
            .is_some_and(|text| text.contains("synced v2"))
        || identity["link_href"] != "/runs/run-1?copy=exact"
        || identity["button"] != Value::Bool(true)
        || identity["group_order"] != "day-1:run-2,day-2:run-1"
    {
        return Err(format!(
            "mounted-data-table.reorder-lost-identity:{identity}"
        ));
    }

    let wide = mounted_data_table_geometry(cdp, 1024)?;
    if wide["container_width"]
        .as_f64()
        .is_none_or(|width| width > 1024.0)
        || wide["link_count"].as_u64() != Some(2)
        || wide["button_count"].as_u64() != Some(2)
    {
        return Err(format!("mounted-data-table.wide-layout-mismatch:{wide}"));
    }
    let narrow = mounted_data_table_geometry(cdp, 360)?;
    if narrow["container_width"]
        .as_f64()
        .is_none_or(|width| width > 360.0)
        || narrow["link_count"].as_u64() != Some(2)
        || narrow["button_count"].as_u64() != Some(2)
        || narrow["controls_fit"] != Value::Bool(true)
    {
        return Err(format!(
            "mounted-data-table.narrow-layout-mismatch:{narrow}"
        ));
    }
    click_mounted_data_table(
        cdp,
        "#mounted-data-table-primary tbody tr:has([data-run-link=\"run-2\"]) [data-status-version]",
        0,
        false,
    )?;
    thread::sleep(POLL);
    if mounted_data_table_counters(cdp)?["selected"] != "run-2" {
        return Err("mounted-data-table.narrow-selection-mismatch".to_string());
    }
    cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": 1024, "height": 900, "deviceScaleFactor": 1, "mobile": false}),
    )?;
    cdp.call("Emulation.clearDeviceMetricsOverride", json!({}))?;

    let final_facts = mounted_data_table_counters(cdp)?;
    Ok(json!({
        "schema": "rats.data-table.browser.v1",
        "scenario": "data-table.rich-groups-activation.v1",
        "target": "meteorite.chromium-linux",
        "delivery": "browser-automation",
        "rich_headers": "pass",
        "rich_cells": "pass",
        "group_spans": "pass",
        "row_number_association": "pass",
        "diagnostics": "pass",
        "empty_state": "pass",
        "long_content": "pass",
        "row_identity_reorder": "pass",
        "row_identity_replacement": "pass",
        "nested_link_distinct": "pass",
        "nested_button_distinct": "pass",
        "row_click_distinct": "pass",
        "keyboard_activation_distinct": "pass",
        "modified_click": "pass",
        "copy_link_href_preserved": "pass",
        "wide_narrow_layout": "pass",
        "selection_accepted": "pass",
        "diagnostic_count": facts["diagnostic_count"],
        "row_clicks": final_facts["row_clicks"],
        "row_activations": final_facts["row_activations"],
        "link_clicks": final_facts["link_clicks"],
        "modified_clicks": final_facts["modified_clicks"],
        "button_clicks": final_facts["button_clicks"],
        "sort_calls": final_facts["sort_calls"],
        "authorized_effects": 0,
    }))
}

fn mounted_data_table_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let text = evaluate_mounted_data_table(
        cdp,
        r#"JSON.stringify((()=>{
            const root=document.querySelector('#mounted-data-table-runtime-fixture');
            const primary=document.querySelector('#mounted-data-table-primary table');
            const headers=[...primary.querySelectorAll('thead th')];
            const groups=[...primary.querySelectorAll('tbody tr.met-table-group')];
            const rows=[...primary.querySelectorAll('tbody tr:not(.met-table-group)')];
            const diagnostics=[...document.querySelectorAll('#mounted-data-table-diagnostics [role="alert"] p')].map((node)=>node.textContent);
            const longCell=document.querySelector('#mounted-data-table-long .met-cell-long-detail');
            return {
                header_scopes: headers.map((header)=>header.getAttribute('scope')??'').join(','),
                header_rich: headers.filter((header)=>header.querySelector('[data-header-rich]')).length,
                header_label: headers.slice(1).map((header)=>header.getAttribute('aria-label')).join(';'),
                header_link: headers[1]?.querySelector('a[href]')?.getAttribute('href'),
                group_count: groups.length,
                group_spans: groups.map((group)=>group.querySelector('th')?.getAttribute('colspan')).join(','),
                group_scopes: groups.map((group)=>group.querySelector('th')?.getAttribute('scope')).join(','),
                group_order: groups.map((group)=>`${group.querySelector('[data-group-label]')?.getAttribute('data-group-label')}:${group.nextElementSibling?.querySelector('[data-run-link]')?.getAttribute('data-run-link')}`).join(','),
                row_numbers: [...primary.querySelectorAll('td.met-row-number')].map((cell)=>cell.textContent).join(','),
                row_count: rows.length,
                row_link_hrefs: rows.map((row)=>row.querySelector('[data-run-link]')?.getAttribute('href')).join(','),
                row_button_count: primary.querySelectorAll('[data-run-button]').length,
                row_svg_count: primary.querySelectorAll('tbody svg').length,
                selected: rows.map((row)=>row.getAttribute('aria-selected')).join(','),
                tabindex: rows.map((row)=>row.getAttribute('tabindex')).join(','),
                empty_message: document.querySelector('#mounted-data-table-empty .met-table-empty')?.textContent,
                long_text_chars: longCell?.textContent?.length,
                diagnostic_count: diagnostics.length,
                diagnostics: diagnostics.join(' | '),
                row_clicks: Number(root?.dataset.mountedDataTableRowClicks),
                row_activations: Number(root?.dataset.mountedDataTableRowActivations),
                link_clicks: Number(root?.dataset.mountedDataTableLinkClicks),
                modified_clicks: Number(root?.dataset.mountedDataTableModifiedClicks),
                button_clicks: Number(root?.dataset.mountedDataTableButtonClicks),
                sort_calls: Number(root?.dataset.mountedDataTableSortCalls)
            };
        })())"#,
    )?;
    let text = text
        .as_str()
        .ok_or_else(|| "mounted-data-table.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-data-table.facts-invalid".to_string())
}

fn mounted_data_table_counters(cdp: &mut Cdp) -> Result<Value, String> {
    let text = evaluate_mounted_data_table(
        cdp,
        r#"JSON.stringify((()=>{
            const root=document.querySelector('#mounted-data-table-runtime-fixture');
            return {
                selected: root?.dataset.mountedDataTableSelected,
                row_clicks: Number(root?.dataset.mountedDataTableRowClicks),
                row_activations: Number(root?.dataset.mountedDataTableRowActivations),
                link_clicks: Number(root?.dataset.mountedDataTableLinkClicks),
                modified_clicks: Number(root?.dataset.mountedDataTableModifiedClicks),
                button_clicks: Number(root?.dataset.mountedDataTableButtonClicks),
                sort_calls: Number(root?.dataset.mountedDataTableSortCalls)
            };
        })())"#,
    )?;
    let text = text
        .as_str()
        .ok_or_else(|| "mounted-data-table.counters-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-data-table.counters-invalid".to_string())
}

fn mounted_data_table_geometry(cdp: &mut Cdp, width: u32) -> Result<Value, String> {
    cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": width, "height": 900, "deviceScaleFactor": 1, "mobile": false}),
    )?;
    thread::sleep(POLL);
    let text = evaluate_mounted_data_table(
        cdp,
        r#"JSON.stringify((()=>{
            const container=document.querySelector('#mounted-data-table-primary');
            const rect=container?.getBoundingClientRect();
            const controls=[...container.querySelectorAll('a[href],button')];
            return {
                container_width: rect?.width,
                link_count: container.querySelectorAll('[data-run-link]').length,
                button_count: container.querySelectorAll('[data-run-button]').length,
                controls_fit: controls.every((control)=>{
                    const bounds=control.getBoundingClientRect();
                    return bounds.left>=rect.left-1 && bounds.right<=rect.right+1;
                })
            };
        })())"#,
    )?;
    let text = text
        .as_str()
        .ok_or_else(|| "mounted-data-table.geometry-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-data-table.geometry-invalid".to_string())
}

fn evaluate_mounted_data_table(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-data-table.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_data_table(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_data_table(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err("mounted-data-table.marker-timeout".to_string())
}

fn click_mounted_data_table(
    cdp: &mut Cdp,
    selector: &str,
    modifiers: u8,
    double_click: bool,
) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-data-table.selector-invalid".to_string())?;
    let point = evaluate_mounted_data_table(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-data-table.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-data-table.pointer-target-missing".to_string())?;
    let click_counts: &[u8] = if double_click { &[1, 2] } else { &[1] };
    for click_count in click_counts {
        for event_type in ["mousePressed", "mouseReleased"] {
            cdp.call(
                "Input.dispatchMouseEvent",
                json!({"type": event_type, "x": x, "y": y, "button": "left", "clickCount": click_count, "modifiers": modifiers}),
            )?;
        }
    }
    Ok(())
}
