// Mounted rich icon and caller-status scenario over the production components.
// Browser-automation delivery only; no screen-reader or hardware-input claim.

fn validate_mounted_rich_icon(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_rich_icon(
        cdp,
        "document.querySelector('#mounted-rich-icon-runtime-fixture')?.dataset.mountedRichIconReady === 'true'",
    )?;
    let facts = evaluate_mounted_rich_icon(
        cdp,
        r#"JSON.stringify((()=>{
            const root=document.querySelector('#mounted-rich-icon-runtime-fixture');
            const labelled=document.querySelector('[data-testid="rich-icon-labelled"]');
            const decorative=document.querySelector('[data-testid="rich-icon-decorative"]');
            const control=document.querySelector('#rich-icon-control');
            const status=document.querySelector('[data-testid="rich-icon-status"]');
            const emoji=document.querySelector('[data-testid="rich-icon-incomplete-emoji"]');
            const incomplete=document.querySelector('[data-testid="rich-icon-incomplete-svg"]');
            const absent=document.querySelector('[data-testid="rich-icon-absent"]');
            const absentLabelled=document.querySelector('[data-testid="rich-icon-absent-labelled"]');
            const shapes=[...labelled.querySelectorAll('path,circle,line')];
            const circle=shapes.find((shape)=>shape.tagName.toLowerCase()==='circle');
            const line=shapes.find((shape)=>shape.tagName.toLowerCase()==='line');
            const path=shapes.find((shape)=>shape.tagName.toLowerCase()==='path');
            const style=getComputedStyle(labelled);
            return {
                shape_tags: shapes.map((shape)=>shape.tagName.toLowerCase()).join(','),
                path_d: path?.getAttribute('d'),
                circle_geometry: [circle?.getAttribute('cx'),circle?.getAttribute('cy'),circle?.getAttribute('r')].join(','),
                line_geometry: [line?.getAttribute('x1'),line?.getAttribute('y1'),line?.getAttribute('x2'),line?.getAttribute('y2')].join(','),
                view_box: labelled?.getAttribute('viewBox')||labelled?.getAttribute('viewbox'),
                width: labelled?.getAttribute('width'),
                height: labelled?.getAttribute('height'),
                fill: labelled?.getAttribute('fill'),
                stroke_attribute: labelled?.getAttribute('stroke'),
                computed_stroke: style.stroke,
                shape_stroke: circle?getComputedStyle(circle).stroke:null,
                labelled_role: labelled?.getAttribute('role'),
                labelled_label: labelled?.getAttribute('aria-label'),
                labelled_hidden: labelled?.getAttribute('aria-hidden'),
                decorative_hidden: decorative?.getAttribute('aria-hidden'),
                decorative_role: decorative?.getAttribute('role'),
                decorative_label: decorative?.getAttribute('aria-label'),
                control_label: control?.getAttribute('aria-label'),
                control_icon_hidden: control?.querySelector('svg')?.getAttribute('aria-hidden'),
                status_text: status?.querySelector('.met-status-text')?.textContent,
                status_classes: status?.getAttribute('class'),
                status_role: status?.getAttribute('role'),
                status_live: status?.getAttribute('aria-live'),
                status_description: status?.getAttribute('aria-description'),
                supplied_icon: Boolean(status?.querySelector('[data-supplied-status-icon]')),
                status_icon_text: status?.querySelector('.met-status-icon')?.textContent?.trim(),
                tone: root?.dataset.mountedRichIconTone,
                emoji_source: emoji?.getAttribute('data-icon-source'),
                emoji_diagnostic: emoji?.getAttribute('data-icon-diagnostic'),
                emoji_hidden: emoji?.getAttribute('aria-hidden'),
                incomplete_source: incomplete?.getAttribute('data-icon-source'),
                incomplete_diagnostic: incomplete?.getAttribute('data-icon-diagnostic'),
                absent_source: absent?.getAttribute('data-icon-source'),
                absent_diagnostic: absent?.getAttribute('data-icon-diagnostic'),
                absent_hidden: absent?.getAttribute('aria-hidden'),
                absent_role: absent?.getAttribute('role'),
                absent_labelled_role: absentLabelled?.getAttribute('role'),
                absent_labelled_label: absentLabelled?.getAttribute('aria-label'),
                diagnostics: [...root.querySelectorAll('[data-icon-diagnostic]')].filter((node)=>node.getAttribute('data-icon-diagnostic')).length
            };
        })())"#,
    )?;
    if facts["shape_tags"] != "path,circle,line"
        || facts["path_d"] != "M4 4h16v16H4z"
        || facts["circle_geometry"] != "12,12,3"
        || facts["line_geometry"] != "12,2,12,6"
    {
        return Err(format!("mounted-rich-icon.shape-mismatch:{facts}"));
    }
    if facts["view_box"] != "0 0 24 24"
        || facts["width"] != "24"
        || facts["height"] != "24"
        || facts["fill"] != "none"
        || facts["stroke_attribute"] != "currentColor"
        || facts["computed_stroke"] != "rgb(12, 34, 56)"
        || facts["shape_stroke"] != "rgb(12, 34, 56)"
    {
        return Err(format!(
            "mounted-rich-icon.geometry-colour-mismatch:{facts}"
        ));
    }
    if facts["labelled_role"] != "img"
        || facts["labelled_label"] != "Reviewed multi-shape mark"
        || facts["labelled_hidden"].is_string()
    {
        return Err("mounted-rich-icon.labelled-name-mismatch".to_string());
    }
    if facts["decorative_hidden"] != "true"
        || facts["decorative_role"].is_string()
        || facts["decorative_label"].is_string()
    {
        return Err("mounted-rich-icon.decorative-not-excluded".to_string());
    }
    if facts["control_label"] != "Run status" || facts["control_icon_hidden"] != "true" {
        return Err("mounted-rich-icon.control-name-duplicate".to_string());
    }
    let control_ax = mounted_rich_icon_ax(cdp, "#rich-icon-control")?;
    if control_ax["name"] != "Run status" || control_ax["role"] != "button" {
        return Err(format!(
            "mounted-rich-icon.control-ax-name-mismatch:{control_ax}"
        ));
    }
    let decorative_ax = mounted_rich_icon_ax(cdp, "[data-testid=\"rich-icon-decorative\"]")?;
    if decorative_ax["ignored"] != Value::Bool(true) {
        return Err(format!(
            "mounted-rich-icon.decorative-ax-not-ignored:{decorative_ax}"
        ));
    }
    if facts["status_text"] != "Quarantined"
        || !facts["status_classes"].as_str().is_some_and(|classes| {
            classes.contains("met-status--idle")
                && classes.contains("kiln-outcome--quarantined")
                && !classes.contains("met-status--success")
                && !classes.contains("met-status--quarantined")
        })
    {
        return Err(format!(
            "mounted-rich-icon.status-classification-mismatch:{facts}"
        ));
    }
    if facts["status_role"] != "status"
        || facts["status_live"] != "polite"
        || facts["status_description"] != "Caller-classified application outcome"
        || facts["supplied_icon"] != Value::Bool(true)
        || facts["status_icon_text"] != "◆"
    {
        return Err(format!("mounted-rich-icon.status-content-mismatch:{facts}"));
    }
    if facts["emoji_source"] != "emoji"
        || facts["emoji_diagnostic"] != "incomplete-svg-content"
        || facts["emoji_hidden"] != "true"
        || facts["incomplete_source"] != "named"
        || facts["incomplete_diagnostic"] != "incomplete-svg-content"
        || facts["absent_source"] != "named"
        || facts["absent_diagnostic"] != ""
        || facts["absent_hidden"] != "true"
        || facts["absent_role"].is_string()
        || facts["absent_labelled_role"] != "img"
        || facts["absent_labelled_label"] != "Absent content labelled icon"
        || facts["diagnostics"].as_u64() != Some(2)
    {
        return Err(format!("mounted-rich-icon.fallback-mismatch:{facts}"));
    }

    click_mounted_rich_icon(cdp, "#rich-icon-tone-toggle", 0)?;
    wait_mounted_rich_icon(
        cdp,
        r#"document.querySelector('#mounted-rich-icon-runtime-fixture')?.dataset.mountedRichIconTone === 'kiln-outcome--success'"#,
    )?;
    let toggled = evaluate_mounted_rich_icon(
        cdp,
        r#"JSON.stringify((()=>{
            const status=document.querySelector('[data-testid="rich-icon-status"]');
            return {
                classes: status?.getAttribute('class'),
                text: status?.querySelector('.met-status-text')?.textContent,
                icon: status?.querySelector('.met-status-icon')?.textContent?.trim()
            };
        })())"#,
    )?;
    if toggled["text"] != "Quarantined"
        || toggled["icon"] != "◆"
        || !toggled["classes"].as_str().is_some_and(|classes| {
            classes.contains("kiln-outcome--success")
                && !classes.contains("kiln-outcome--quarantined")
        })
    {
        return Err(format!("mounted-rich-icon.tone-not-independent:{toggled}"));
    }
    if status_label_duplicated(cdp)? {
        return Err("mounted-rich-icon.control-name-duplicated".to_string());
    }

    Ok(json!({
        "schema": "rats.rich-icon.browser.v1",
        "scenario": "rich-icon.multi-shape-status.v1",
        "target": "meteorite.chromium-linux",
        "delivery": "browser-automation",
        "shape_count": 3,
        "shape_sequence": facts["shape_tags"],
        "geometry": "pass",
        "inherited_colour": "pass",
        "accessible_label": "pass",
        "decorative_naming_excluded": "pass",
        "control_name_unique": "pass",
        "status_text_icon_tone_independent": "pass",
        "unsupported_status_unclassified": "pass",
        "incomplete_fallback_diagnosed": "pass",
        "absent_fallback_deterministic": "pass",
        "diagnostic_count": facts["diagnostics"],
        "authorized_effects": 0,
    }))
}

/// The visible label inside the control must not supply a second accessible
/// name next to the caller's `aria-label`.
fn status_label_duplicated(cdp: &mut Cdp) -> Result<bool, String> {
    let duplicates = evaluate_mounted_rich_icon(
        cdp,
        r#"(()=>{
            const control=document.querySelector('#rich-icon-control');
            if(!control)return true;
            return control.getAttribute('aria-label')==='Run status'
                && control.textContent.trim()==='Run status'
                && control.querySelectorAll('[aria-label]').length===0;
        })()"#,
    )?;
    Ok(duplicates != Value::Bool(true))
}

fn mounted_rich_icon_ax(cdp: &mut Cdp, selector: &str) -> Result<Value, String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-rich-icon.selector-invalid".to_string())?;
    let object = cdp.call(
        "Runtime.evaluate",
        json!({
            "expression": format!("document.querySelector({selector})"),
            "returnByValue": false
        }),
    )?;
    let object_id = object["result"]["objectId"]
        .as_str()
        .ok_or_else(|| "mounted-rich-icon.ax-target-missing".to_string())?
        .to_string();
    let tree = cdp.call(
        "Accessibility.getPartialAXTree",
        json!({"objectId": object_id, "fetchRelatives": false}),
    )?;
    let node = tree["nodes"]
        .as_array()
        .and_then(|nodes| nodes.first())
        .cloned()
        .ok_or_else(|| "mounted-rich-icon.ax-node-missing".to_string())?;
    Ok(json!({
        "ignored": node["ignored"],
        "role": node["role"]["value"],
        "name": node["name"]["value"],
    }))
}

fn evaluate_mounted_rich_icon(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-rich-icon.evaluation-failed".to_string());
    }
    let value = result["result"]["value"].clone();
    if let Some(text) = value.as_str()
        && text.starts_with('{')
    {
        return serde_json::from_str(text)
            .map_err(|_| "mounted-rich-icon.facts-invalid".to_string());
    }
    Ok(value)
}

fn wait_mounted_rich_icon(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_rich_icon(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err("mounted-rich-icon.marker-timeout".to_string())
}

fn click_mounted_rich_icon(cdp: &mut Cdp, selector: &str, modifiers: u8) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-rich-icon.selector-invalid".to_string())?;
    let point = evaluate_mounted_rich_icon(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-rich-icon.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-rich-icon.pointer-target-missing".to_string())?;
    for event_type in ["mousePressed", "mouseReleased"] {
        cdp.call(
            "Input.dispatchMouseEvent",
            json!({"type": event_type, "x": x, "y": y, "button": "left", "clickCount": 1, "modifiers": modifiers}),
        )?;
    }
    Ok(())
}
