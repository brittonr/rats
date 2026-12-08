// Mounted fact, record, activity and peek scenario over the production views.
// Browser-automation delivery only; no screen-reader or live-service claim.

fn validate_mounted_record_views(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_record_views(
        cdp,
        "document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsReady === 'true'",
    )?;
    let facts = mounted_record_views_facts(cdp)?;
    if facts["fact_states"] != "present,present,present,empty,missing,redacted,unavailable,present"
    {
        return Err(format!("mounted-record-views.fact-state-mismatch:{facts}"));
    }
    if facts["fact_values"].as_str()
        != Some(
            "(empty string)|0|false|(empty)|Not supplied|Redacted|Unavailable: access denied|run-1",
        )
    {
        return Err(format!("mounted-record-views.fact-value-mismatch:{facts}"));
    }
    if facts["copy_buttons"].as_u64() != Some(5) {
        return Err(format!(
            "mounted-record-views.copyable-set-mismatch:{facts}"
        ));
    }
    if facts["field_states"]
        != "present,present,present,present,empty,missing,redacted,unavailable,present,group"
    {
        return Err(format!("mounted-record-views.field-state-mismatch:{facts}"));
    }
    if facts["label_value_relationships"] != Value::Bool(true) {
        return Err(format!(
            "mounted-record-views.label-value-relationship-mismatch:{facts}"
        ));
    }
    let truncated = facts["truncated"]
        .as_str()
        .ok_or_else(|| "mounted-record-views.truncation-missing".to_string())?;
    for expected in [
        "Text truncated to 12 characters",
        "1 child field(s) omitted by the item bound",
        "Depth limit reached at Leaf",
    ] {
        if !truncated.contains(expected) {
            return Err(format!(
                "mounted-record-views.truncation-missing:{expected}"
            ));
        }
    }
    let long_value = facts["field_values"]
        .as_str()
        .ok_or_else(|| "mounted-record-views.field-values-missing".to_string())?;
    if !long_value.contains(&format!("{}…", "l".repeat(12))) {
        return Err(format!(
            "mounted-record-views.long-value-not-truncated:{long_value}"
        ));
    }
    if facts["activity_summary"] != "unknown total; partial"
        || facts["activity_headings"] != "Run queued,Run failed"
        || facts["activity_entries"].as_u64() != Some(2)
        || facts["load_more"].as_u64() != Some(1)
        || facts["open_detail"].as_u64() != Some(1)
    {
        return Err(format!(
            "mounted-record-views.activity-unknown-mismatch:{facts}"
        ));
    }
    if facts["light_color"] != "rgb(17, 17, 17)"
        || facts["light_background"] != "rgb(255, 255, 255)"
        || facts["light_scheme"] != "light"
        || facts["dark_color"] != "rgb(238, 238, 238)"
        || facts["dark_background"] != "rgb(17, 17, 17)"
        || facts["dark_scheme"] != "dark"
        || facts["narrow_width"]
            .as_f64()
            .is_none_or(|width| width > 320.0)
        || facts["narrow_controls_fit"] != Value::Bool(true)
    {
        return Err(format!(
            "mounted-record-views.presentation-mismatch:{facts}"
        ));
    }

    click_mounted_record_views(cdp, "#mounted-record-views-facts dd button", 0)?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsCopyCount === '1'"#,
    )?;
    click_mounted_record_views(cdp, "#mounted-record-views-facts a[href=\"#run-1\"]", 0)?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsNavigationCount === '1'"#,
    )?;

    let disclosure = "#mounted-record-views-inspector .met-record-field[data-field-id=\"nested\"] .met-record-field-label button";
    click_mounted_record_views(cdp, disclosure, 0)?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsDisclosureCount === '1'"#,
    )?;
    if mounted_record_views_children_visible(cdp)? {
        return Err("mounted-record-views.disclosure-did-not-collapse".to_string());
    }
    click_mounted_record_views(cdp, disclosure, 0)?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsDisclosureCount === '2'"#,
    )?;
    if !mounted_record_views_children_visible(cdp)? {
        return Err("mounted-record-views.disclosure-did-not-expand".to_string());
    }
    evaluate_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-inspector .met-record-field[data-field-id="nested"] .met-record-field-label button')?.focus()"#,
    )?;
    dispatch_mounted_record_views_activation_key(cdp, "Enter", "Enter", 13, "\r")?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsDisclosureCount === '3'"#,
    )?;
    dispatch_mounted_record_views_activation_key(cdp, " ", "Space", 32, " ")?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsDisclosureCount === '4'"#,
    )?;

    click_mounted_record_views(
        cdp,
        "#mounted-record-views-activity .met-activity-list > button:nth-of-type(1)",
        0,
    )?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsLoadMoreCount === '1'"#,
    )?;
    click_mounted_record_views(
        cdp,
        "#mounted-record-views-activity .met-activity-list > button:nth-of-type(2)",
        0,
    )?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsDetailCount === '1'"#,
    )?;

    click_mounted_record_views(cdp, "[data-record-views-action=\"activity-known\"]", 0)?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-activity .met-activity-summary')?.textContent === '3 total'"#,
    )?;
    let known = mounted_record_views_activity(cdp)?;
    if known["headings"] != "Run queued,Run failed"
        || known["entries"].as_u64() != Some(2)
        || known["load_more"].as_u64() != Some(0)
        || known["open_detail"].as_u64() != Some(1)
    {
        return Err(format!(
            "mounted-record-views.activity-known-mismatch:{known}"
        ));
    }

    click_mounted_record_views(cdp, "[data-record-views-action=\"peek-loading\"]", 0)?;
    wait_mounted_record_views(
        cdp,
        mounted_record_views_peek_ready("true", "loading", "run-a"),
    )?;
    let loading = mounted_record_views_peek(cdp)?;
    if loading["dialog_role"] != "dialog"
        || loading["aria_modal"] != "true"
        || loading["subject_id"] != "run-a"
        || loading["status"] != "Loading record"
    {
        return Err(format!(
            "mounted-record-views.peek-loading-mismatch:{loading}"
        ));
    }
    click_mounted_record_views(cdp, ".met-modal-close", 0)?;
    wait_mounted_record_views(
        cdp,
        mounted_record_views_peek_ready("false", "loading", "run-a"),
    )?;

    click_mounted_record_views(cdp, "[data-record-views-action=\"peek-loaded\"]", 0)?;
    wait_mounted_record_views(
        cdp,
        mounted_record_views_peek_ready("true", "loaded", "run-a"),
    )?;
    let equivalence = mounted_record_views_equivalence(cdp)?;
    if equivalence["facts_equal"] != Value::Bool(true)
        || equivalence["fields_equal"] != Value::Bool(true)
        || equivalence["field_count"].as_u64() != equivalence["peek_field_count"].as_u64()
    {
        return Err(format!(
            "mounted-record-views.list-peek-not-equivalent:{equivalence}"
        ));
    }
    let loaded = mounted_record_views_peek(cdp)?;
    if loaded["title"] != "run-a" || loaded["subject_id"] != "run-a" {
        return Err(format!(
            "mounted-record-views.peek-loaded-subject-mismatch:{loaded}"
        ));
    }
    click_mounted_record_views(cdp, ".met-modal-close", 0)?;
    wait_mounted_record_views(
        cdp,
        mounted_record_views_peek_ready("false", "loaded", "run-a"),
    )?;

    for (action, state, expected) in [
        ("peek-empty", "empty", "No record supplied for this subject"),
        ("peek-error", "error", "Record unavailable: denied"),
        (
            "peek-unavailable",
            "unavailable",
            "Record not available: gone",
        ),
    ] {
        click_mounted_record_views(cdp, &format!("[data-record-views-action=\"{action}\"]"), 0)?;
        wait_mounted_record_views(cdp, mounted_record_views_peek_ready("true", state, "run-a"))?;
        let peek = mounted_record_views_peek(cdp)?;
        if peek["body"]
            .as_str()
            .is_none_or(|body| !body.contains(expected))
        {
            return Err(format!("mounted-record-views.peek-{state}-mismatch:{peek}"));
        }
        click_mounted_record_views(cdp, ".met-modal-close", 0)?;
        wait_mounted_record_views(
            cdp,
            mounted_record_views_peek_ready("false", state, "run-a"),
        )?;
    }

    click_mounted_record_views(cdp, "[data-record-views-action=\"peek-loading\"]", 0)?;
    wait_mounted_record_views(
        cdp,
        mounted_record_views_peek_ready("true", "loading", "run-a"),
    )?;
    click_mounted_record_views(cdp, ".met-modal-close", 0)?;
    wait_mounted_record_views(
        cdp,
        mounted_record_views_peek_ready("false", "loading", "run-a"),
    )?;
    click_mounted_record_views(cdp, "[data-record-views-action=\"peek-select-b\"]", 0)?;
    wait_mounted_record_views(
        cdp,
        r#"document.querySelector('#mounted-record-views-runtime-fixture')?.dataset.mountedRecordViewsPeekSubject === 'run-b'"#,
    )?;
    click_mounted_record_views(cdp, "[data-record-views-action=\"peek-late-a\"]", 0)?;
    let late = mounted_record_views_counters(cdp)?;
    if late["peek_state"] != "loading"
        || late["peek_subject"] != "run-b"
        || late["peek_rejected"].as_u64() != Some(1)
        || late["peek_open"] != "false"
    {
        return Err(format!(
            "mounted-record-views.late-result-not-rejected:{late}"
        ));
    }
    click_mounted_record_views(cdp, "[data-record-views-action=\"peek-current-b\"]", 0)?;
    wait_mounted_record_views(
        cdp,
        mounted_record_views_peek_ready("true", "loaded", "run-b"),
    )?;
    let accepted = mounted_record_views_peek(cdp)?;
    if accepted["subject_id"] != "run-b"
        || accepted["body"]
            .as_str()
            .is_none_or(|body| !body.contains("run-b"))
    {
        return Err(format!(
            "mounted-record-views.current-result-mismatch:{accepted}"
        ));
    }
    click_mounted_record_views(cdp, ".met-modal-close", 0)?;
    wait_mounted_record_views(
        cdp,
        mounted_record_views_peek_ready("false", "loaded", "run-b"),
    )?;

    let final_counters = mounted_record_views_counters(cdp)?;
    if final_counters["copy_count"].as_u64() != Some(1)
        || final_counters["navigation_count"].as_u64() != Some(1)
        || final_counters["disclosure_count"].as_u64() != Some(4)
        || final_counters["load_more_count"].as_u64() != Some(1)
        || final_counters["detail_count"].as_u64() != Some(1)
        || final_counters["last_intent"] != "full-detail"
    {
        return Err(format!(
            "mounted-record-views.final-intent-mismatch:{final_counters}"
        ));
    }

    Ok(json!({
        "schema": "rats.record-views.browser.v1",
        "scenario": "record-views.states-bounds-peek.v1",
        "target": "meteorite.chromium-linux",
        "delivery": "browser-automation",
        "fact_states": "pass",
        "record_states": "pass",
        "label_value_relationships": "pass",
        "disclosure_keyboard": "pass",
        "typed_copy_navigation": "pass",
        "bounds_depth_item_text": "pass",
        "activity_unknown_total": "pass",
        "activity_known_total": "pass",
        "activity_order": "pass",
        "peek_loading_empty_error_unavailable": "pass",
        "peek_loaded_nested_redacted_long": "pass",
        "peek_list_equivalence": "pass",
        "late_prior_subject_rejected": "pass",
        "narrow_light_dark": "pass",
        "copy_count": final_counters["copy_count"],
        "navigation_count": final_counters["navigation_count"],
        "disclosure_count": final_counters["disclosure_count"],
        "load_more_count": final_counters["load_more_count"],
        "detail_count": final_counters["detail_count"],
        "late_rejected": final_counters["peek_rejected"],
        "authorized_effects": 0,
    }))
}

fn mounted_record_views_peek_ready(open: &str, state: &str, subject: &str) -> &'static str {
    match (open, state, subject) {
        ("true", "loading", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='true'&&root?.dataset.mountedRecordViewsPeekState==='loading'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("false", "loading", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='false'&&root?.dataset.mountedRecordViewsPeekState==='loading'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("true", "loaded", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='true'&&root?.dataset.mountedRecordViewsPeekState==='loaded'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("false", "loaded", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='false'&&root?.dataset.mountedRecordViewsPeekState==='loaded'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("true", "empty", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='true'&&root?.dataset.mountedRecordViewsPeekState==='empty'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("false", "empty", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='false'&&root?.dataset.mountedRecordViewsPeekState==='empty'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("true", "error", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='true'&&root?.dataset.mountedRecordViewsPeekState==='error'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("false", "error", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='false'&&root?.dataset.mountedRecordViewsPeekState==='error'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("true", "unavailable", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='true'&&root?.dataset.mountedRecordViewsPeekState==='unavailable'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("false", "unavailable", "run-a") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='false'&&root?.dataset.mountedRecordViewsPeekState==='unavailable'&&root?.dataset.mountedRecordViewsPeekSubject==='run-a'})()"#
        }
        ("true", "loaded", "run-b") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='true'&&root?.dataset.mountedRecordViewsPeekState==='loaded'&&root?.dataset.mountedRecordViewsPeekSubject==='run-b'})()"#
        }
        ("false", "loaded", "run-b") => {
            r#"(()=>{const root=document.querySelector('#mounted-record-views-runtime-fixture');return root?.dataset.mountedRecordViewsPeekOpen==='false'&&root?.dataset.mountedRecordViewsPeekState==='loaded'&&root?.dataset.mountedRecordViewsPeekSubject==='run-b'})()"#
        }
        _ => "false",
    }
}

fn mounted_record_views_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let text = evaluate_mounted_record_views(
        cdp,
        r#"JSON.stringify((()=>{
            const facts=[...document.querySelectorAll('#mounted-record-views-facts .met-fact-grid dd')];
            const fields=[...document.querySelectorAll('#mounted-record-views-inspector > .met-record-inspector > .met-record-field')];
            const values=[...document.querySelectorAll('#mounted-record-views-inspector .met-record-field-value')];
            const light=document.querySelector('#mounted-record-views-light');
            const dark=document.querySelector('#mounted-record-views-dark');
            const narrow=document.querySelector('#mounted-record-views-narrow');
            const narrowRect=narrow?.getBoundingClientRect();
            return {
                fact_states: facts.map((dd)=>dd.dataset.state).join(','),
                fact_values: facts.map((dd)=>dd.firstElementChild?.textContent).join('|'),
                copy_buttons: document.querySelectorAll('#mounted-record-views-facts .met-fact-grid dd button').length,
                field_states: fields.map((field)=>field.dataset.state).join(','),
                field_values: fields.map((field)=>field.querySelector('.met-record-field-value')?.textContent?.trim()??'').join('|'),
                label_value_relationships: values.every((value)=>{
                    const id=value.getAttribute('aria-labelledby');
                    const label=id?document.getElementById(id):null;
                    return label&&label.closest('.met-record-field')===value.closest('.met-record-field');
                }),
                truncated: [...document.querySelectorAll('#mounted-record-views-inspector .met-record-truncated')].map((node)=>node.textContent).join('|'),
                activity_summary: document.querySelector('#mounted-record-views-activity .met-activity-summary')?.textContent,
                activity_headings: [...document.querySelectorAll('#mounted-record-views-activity .met-activity-entry h3')].map((node)=>node.textContent).join(','),
                activity_entries: document.querySelectorAll('#mounted-record-views-activity .met-activity-entry').length,
                load_more: [...document.querySelectorAll('#mounted-record-views-activity .met-activity-list > button')].filter((button)=>button.textContent==='Load more').length,
                open_detail: [...document.querySelectorAll('#mounted-record-views-activity .met-activity-list > button')].filter((button)=>button.textContent==='Open full detail').length,
                light_color: getComputedStyle(light.querySelector('[data-presentation-probe]')).color,
                light_background: getComputedStyle(light).backgroundColor,
                light_scheme: getComputedStyle(light).colorScheme,
                dark_color: getComputedStyle(dark.querySelector('[data-presentation-probe]')).color,
                dark_background: getComputedStyle(dark).backgroundColor,
                dark_scheme: getComputedStyle(dark).colorScheme,
                narrow_width: narrowRect?.width,
                narrow_controls_fit: [...narrow.querySelectorAll('button')].every((control)=>control.getBoundingClientRect().right<=narrowRect.right+1)
            };
        })())"#,
    )?;
    let text = text
        .as_str()
        .ok_or_else(|| "mounted-record-views.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-record-views.facts-invalid".to_string())
}

fn mounted_record_views_activity(cdp: &mut Cdp) -> Result<Value, String> {
    let text = evaluate_mounted_record_views(
        cdp,
        r#"JSON.stringify((()=>{
            const activity=document.querySelector('#mounted-record-views-activity');
            return {
                summary: activity?.querySelector('.met-activity-summary')?.textContent,
                headings: [...activity.querySelectorAll('.met-activity-entry h3')].map((node)=>node.textContent).join(','),
                entries: activity.querySelectorAll('.met-activity-entry').length,
                load_more: [...activity.querySelectorAll('button')].filter((button)=>button.textContent==='Load more').length,
                open_detail: [...activity.querySelectorAll('button')].filter((button)=>button.textContent==='Open full detail').length
            };
        })())"#,
    )?;
    let text = text
        .as_str()
        .ok_or_else(|| "mounted-record-views.activity-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-record-views.activity-invalid".to_string())
}

fn mounted_record_views_peek(cdp: &mut Cdp) -> Result<Value, String> {
    let text = evaluate_mounted_record_views(
        cdp,
        r#"JSON.stringify((()=>{
            const panel=document.querySelector('#mounted-record-views-peek .met-modal-panel');
            const body=panel?.querySelector('.met-record-peek-body');
            return {
                dialog_role: panel?.getAttribute('role'),
                aria_modal: panel?.getAttribute('aria-modal'),
                title: panel?.querySelector('.met-modal-title')?.textContent,
                subject_id: body?.getAttribute('data-subject-id'),
                body: body?.textContent?.replace(/\s+/g,' ').trim(),
                status: panel?.querySelector('[role="status"]')?.textContent,
                alert: panel?.querySelector('[role="alert"]')?.textContent
            };
        })())"#,
    )?;
    let text = text
        .as_str()
        .ok_or_else(|| "mounted-record-views.peek-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-record-views.peek-invalid".to_string())
}

fn mounted_record_views_equivalence(cdp: &mut Cdp) -> Result<Value, String> {
    let text = evaluate_mounted_record_views(
        cdp,
        r#"JSON.stringify((()=>{
            const listFacts=[...document.querySelectorAll('#mounted-record-views-facts .met-fact-grid dd')].map((dd)=>`${dd.dataset.state}:${dd.firstElementChild?.textContent}`).join('|');
            const peekFacts=[...document.querySelectorAll('#mounted-record-views-peek .met-modal-panel .met-fact-grid dd')].map((dd)=>`${dd.dataset.state}:${dd.firstElementChild?.textContent}`).join('|');
            const project=(fields)=>fields.map((field)=>{
                const label=field.querySelector('.met-record-field-label')?.textContent?.trim();
                const value=field.querySelector('.met-record-field-value')?.textContent?.trim()??'';
                return `${field.dataset.fieldId}:${field.dataset.state}:${label}:${value}`;
            }).join('|');
            const listFields=project([...document.querySelectorAll('#mounted-record-views-inspector .met-record-field')]);
            const peekFields=project([...document.querySelectorAll('#mounted-record-views-peek .met-modal-panel .met-record-field')]);
            return {
                facts_equal: listFacts===peekFacts,
                fields_equal: listFields===peekFields,
                field_count: listFields.split('|').length,
                peek_field_count: peekFields.split('|').length
            };
        })())"#,
    )?;
    let text = text
        .as_str()
        .ok_or_else(|| "mounted-record-views.equivalence-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-record-views.equivalence-invalid".to_string())
}

fn mounted_record_views_counters(cdp: &mut Cdp) -> Result<Value, String> {
    let text = evaluate_mounted_record_views(
        cdp,
        r#"JSON.stringify((()=>{
            const root=document.querySelector('#mounted-record-views-runtime-fixture');
            return {
                copy_count: Number(root?.dataset.mountedRecordViewsCopyCount),
                navigation_count: Number(root?.dataset.mountedRecordViewsNavigationCount),
                disclosure_count: Number(root?.dataset.mountedRecordViewsDisclosureCount),
                load_more_count: Number(root?.dataset.mountedRecordViewsLoadMoreCount),
                detail_count: Number(root?.dataset.mountedRecordViewsDetailCount),
                last_intent: root?.dataset.mountedRecordViewsLastIntent,
                peek_open: root?.dataset.mountedRecordViewsPeekOpen,
                peek_state: root?.dataset.mountedRecordViewsPeekState,
                peek_subject: root?.dataset.mountedRecordViewsPeekSubject,
                peek_generation: Number(root?.dataset.mountedRecordViewsPeekGeneration),
                peek_rejected: Number(root?.dataset.mountedRecordViewsPeekRejected)
            };
        })())"#,
    )?;
    let text = text
        .as_str()
        .ok_or_else(|| "mounted-record-views.counters-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-record-views.counters-invalid".to_string())
}

fn mounted_record_views_children_visible(cdp: &mut Cdp) -> Result<bool, String> {
    let value = evaluate_mounted_record_views(
        cdp,
        r#"Boolean(document.querySelector('#mounted-record-views-inspector .met-record-field[data-field-id="nested"] .met-record-field-children'))"#,
    )?;
    Ok(value == Value::Bool(true))
}

fn evaluate_mounted_record_views(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-record-views.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_record_views(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_record_views(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-record-views.marker-timeout:{expression}"))
}

fn click_mounted_record_views(cdp: &mut Cdp, selector: &str, modifiers: u8) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-record-views.selector-invalid".to_string())?;
    let point = evaluate_mounted_record_views(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-record-views.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-record-views.pointer-target-missing".to_string())?;
    for event_type in ["mousePressed", "mouseReleased"] {
        cdp.call(
            "Input.dispatchMouseEvent",
            json!({"type": event_type, "x": x, "y": y, "button": "left", "clickCount": 1, "modifiers": modifiers}),
        )?;
    }
    Ok(())
}

/// Chrome synthesizes a native button activation only for key events that carry
/// text; the shared key dispatcher omits it.
fn dispatch_mounted_record_views_activation_key(
    cdp: &mut Cdp,
    key: &str,
    code: &str,
    virtual_key: u16,
    text: &str,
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
                "text": if event_type == "keyDown" { text } else { "" },
                "unmodifiedText": if event_type == "keyDown" { text } else { "" }
            }),
        )?;
    }
    Ok(())
}
