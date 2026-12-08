fn validate_mounted_diff_view(cdp: &mut Cdp) -> Result<Value, String> {
    mdv_wait(
        cdp,
        "document.querySelector('#mounted-diff-view-runtime-fixture')?.dataset.mountedDiffViewReady === 'true'",
    )?;
    let initial = mdv_facts(cdp)?;
    if initial["generation"] != "diff-gen-1"
        || initial["mode"] != "unified"
        || initial["selected"] != "none"
        || initial["select_count"].as_u64() != Some(0)
        || initial["annotation_count"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-diff-view.initial-state-mismatch:{initial}"
        ));
    }

    let document = mdv_document_facts(cdp)?;
    if document["file_count"].as_u64() != Some(6) {
        return Err("mounted-diff-view.file-count-mismatch".to_string());
    }
    if document["added"]["old"].as_str() != Some("")
        || document["added"]["old_disabled"] != Value::Bool(true)
        || document["added"]["new"].as_str() != Some("1")
        || document["added"]["marker"].as_str() != Some("+")
    {
        return Err(format!(
            "mounted-diff-view.added-coordinate-mismatch:{document}"
        ));
    }
    if document["deleted"]["old"].as_str() != Some("1")
        || document["deleted"]["new"].as_str() != Some("")
        || document["deleted"]["new_disabled"] != Value::Bool(true)
        || document["deleted"]["marker"].as_str() != Some("-")
    {
        return Err("mounted-diff-view.deleted-coordinate-mismatch".to_string());
    }
    if document["renamed"]["path"].as_str() != Some("src/new.rs")
        || !document["renamed"]["rename"]
            .as_str()
            .is_some_and(|label| label.contains("src/old.rs") && label.contains("src/new.rs"))
        || document["renamed"]["old_gutter"].as_str() != Some("1")
        || document["renamed"]["new_gutter"].as_str() != Some("1")
    {
        return Err("mounted-diff-view.renamed-identity-mismatch".to_string());
    }
    if !document["renamed"]["unicode"]
        .as_str()
        .is_some_and(|text| text.contains('\u{1f980}') && text.contains("e\u{301}"))
    {
        return Err("mounted-diff-view.unicode-line-mismatch".to_string());
    }
    if document["renamed"]["long_length"]
        .as_u64()
        .is_none_or(|length| length < 180)
    {
        return Err("mounted-diff-view.long-line-mismatch".to_string());
    }
    if document["renamed"]["no_newline_marker"].as_str() != Some("\\") {
        return Err("mounted-diff-view.no-final-newline-mismatch".to_string());
    }
    if document["renamed"]["annotation"].as_str() != Some("note") {
        return Err("mounted-diff-view.annotation-missing".to_string());
    }
    if document["binary_notice"].as_str() != Some("Binary content is not displayed")
        || document["unavailable"].as_str() != Some("provider denied content")
        || document["unavailable_alert"].as_str() != Some("Content unavailable")
    {
        return Err("mounted-diff-view.binary-or-unavailable-mismatch".to_string());
    }
    let incomplete = document["incomplete_notices"]
        .as_array()
        .ok_or_else(|| "mounted-diff-view.incomplete-notices-missing".to_string())?;
    if !incomplete.iter().any(|notice| {
        notice
            .as_str()
            .is_some_and(|text| text.contains("Content is incomplete"))
    }) || !incomplete.iter().any(|notice| {
        notice
            .as_str()
            .is_some_and(|text| text.contains("2 file(s) omitted"))
    }) {
        return Err("mounted-diff-view.truncation-notice-mismatch".to_string());
    }
    if document["empty_notice"].as_str() != Some("No changed files") {
        return Err("mounted-diff-view.empty-comparison-mismatch".to_string());
    }
    if !document["malformed_diagnostic"]
        .as_str()
        .is_some_and(|text| text.contains("expected old line 2"))
    {
        return Err("mounted-diff-view.malformed-diagnostic-missing".to_string());
    }

    mdv_click(
        cdp,
        "#mounted-diff-view-primary article[data-file-id=\"renamed\"] .met-diff-line .met-diff-gutter-number",
    )?;
    mdv_wait(
        cdp,
        "document.querySelector('#mounted-diff-view-runtime-fixture')?.dataset.mountedDiffViewSelected === 'renamed:old:1'",
    )?;
    let unified = mdv_facts(cdp)?;
    if unified["select_count"].as_u64() != Some(1)
        || unified["last_intent"] != "select:renamed:old:1"
    {
        return Err(format!(
            "mounted-diff-view.unified-selection-mismatch:{unified}"
        ));
    }
    if mdv_document_facts(cdp)?["renamed"]["selected_count"].as_u64() != Some(1) {
        return Err("mounted-diff-view.unified-selection-not-rendered".to_string());
    }

    mdv_click(
        cdp,
        "#mounted-diff-view-primary .met-diff-view-header button:nth-of-type(2)",
    )?;
    mdv_wait(
        cdp,
        "document.querySelector('#mounted-diff-view-runtime-fixture')?.dataset.mountedDiffViewMode === 'split'",
    )?;
    let split = mdv_document_facts(cdp)?;
    if split["split_rows"].as_u64() != Some(5) || split["split_selected"].as_u64() != Some(1) {
        return Err(format!(
            "mounted-diff-view.split-continuity-mismatch:{split}"
        ));
    }

    mdv_click(
        cdp,
        "#mounted-diff-view-primary article[data-file-id=\"renamed\"] .met-diff-split-row .met-diff-gutter-number",
    )?;
    mdv_wait(
        cdp,
        "document.querySelector('#mounted-diff-view-runtime-fixture')?.dataset.mountedDiffViewSelectCount === '2'",
    )?;
    let split_selected = mdv_facts(cdp)?;
    if split_selected["selected"] != "renamed:old:1"
        || split_selected["last_intent"] != "select:renamed:old:1"
    {
        return Err(format!(
            "mounted-diff-view.split-selection-mismatch:{split_selected}"
        ));
    }

    mdv_click(
        cdp,
        "#mounted-diff-view-primary .met-diff-view-header button:nth-of-type(1)",
    )?;
    mdv_wait(
        cdp,
        "document.querySelector('#mounted-diff-view-runtime-fixture')?.dataset.mountedDiffViewMode === 'unified'",
    )?;
    mdv_click(
        cdp,
        "#mounted-diff-view-primary article[data-file-id=\"renamed\"] .met-diff-annotation",
    )?;
    mdv_wait(
        cdp,
        "document.querySelector('#mounted-diff-view-runtime-fixture')?.dataset.mountedDiffViewAnnotationCount === '1'",
    )?;
    let annotated = mdv_facts(cdp)?;
    if annotated["last_intent"] != "annotation:renamed:1"
        || annotated["selected"] != "renamed:old:1"
        || annotated["authorized_effects"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-diff-view.annotation-request-mismatch:{annotated}"
        ));
    }

    mdv_click(
        cdp,
        "#mounted-diff-view-primary article[data-file-id=\"renamed\"] header button",
    )?;
    mdv_wait(
        cdp,
        "document.querySelector('#mounted-diff-view-runtime-fixture')?.dataset.mountedDiffViewMarkRequestCount === '1'",
    )?;
    if mdv_document_facts(cdp)?["renamed"]["viewed_label"].as_str() != Some("Mark viewed") {
        return Err("mounted-diff-view.mark-request-mutated-props".to_string());
    }

    mdv_click(
        cdp,
        "#mounted-diff-view-stale article[data-file-id=\"stale\"] .met-diff-line .met-diff-gutter-number",
    )?;
    mdv_wait(
        cdp,
        "document.querySelector('#mounted-diff-view-runtime-fixture')?.dataset.mountedDiffViewRejectedCount === '1'",
    )?;
    let stale = mdv_facts(cdp)?;
    if stale["rejected_generation"] != "diff-gen-0"
        || stale["selected"] != "renamed:old:1"
        || stale["last_intent"] != "rejected:diff-gen-0"
    {
        return Err(format!(
            "mounted-diff-view.stale-generation-accepted:{stale}"
        ));
    }

    let accepted = mdv_facts(cdp)?;
    Ok(json!({
        "schema": "rats.diff-view.browser.v1",
        "scenario": "diff-view.supplied-coordinates-unified-split.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-widgets-diff-view.v1",
        "delivery": "browser-automation",
        "supplied_identity": "pass",
        "added_deleted_renamed": "pass",
        "exact_coordinates": "pass",
        "no_final_newline": "pass",
        "long_line": "pass",
        "unicode": "pass",
        "binary_state": "pass",
        "truncated_state": "pass",
        "unavailable_side": "pass",
        "empty_comparison": "pass",
        "malformed_coordinates": "pass",
        "unified_split_coordinate_equivalence": "pass",
        "selection_continuity": "pass",
        "annotation_request": "pass",
        "mark_request": "pass",
        "stale_generation_rejected": "pass",
        "caller_authority_effects": accepted["authorized_effects"],
        "select_intents": accepted["select_count"],
        "mode_intents": accepted["mode_count"],
        "annotation_requests": accepted["annotation_count"],
        "mark_requests": accepted["mark_request_count"],
        "rejected_intents": accepted["rejected_count"],
    }))
}

fn mdv_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = mdv_evaluate(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-diff-view-runtime-fixture');return {generation:root?.dataset.mountedDiffViewGeneration,mode:root?.dataset.mountedDiffViewMode,selected:root?.dataset.mountedDiffViewSelected,last_intent:root?.dataset.mountedDiffViewLastIntent,select_count:Number(root?.dataset.mountedDiffViewSelectCount),mode_count:Number(root?.dataset.mountedDiffViewModeCount),annotation_count:Number(root?.dataset.mountedDiffViewAnnotationCount),mark_request_count:Number(root?.dataset.mountedDiffViewMarkRequestCount),rejected_count:Number(root?.dataset.mountedDiffViewRejectedCount),rejected_generation:root?.dataset.mountedDiffViewRejectedGeneration,authorized_effects:Number(root?.dataset.mountedDiffViewAuthorizedEffects)}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-diff-view.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-diff-view.facts-invalid".to_string())
}

fn mdv_document_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = mdv_evaluate(
        cdp,
        "JSON.stringify((()=>{const file=(id)=>document.querySelector('#mounted-diff-view-primary article[data-file-id=\"'+id+'\"]');const gutters=(line)=>Array.from(line?.querySelectorAll('.met-diff-gutter-number')??[]).map(button=>({text:button.textContent,disabled:button.disabled}));const lines=(id)=>Array.from(file(id)?.querySelectorAll('.met-diff-line')??[]);const added=lines('added')[0];const deleted=lines('deleted')[0];const renamed=lines('renamed');const added_gutters=gutters(added);const deleted_gutters=gutters(deleted);const renamed_gutters=gutters(renamed[0]);return {file_count:document.querySelectorAll('#mounted-diff-view-primary article.met-diff-file').length,added:{old:added_gutters?.[0]?.text,old_disabled:added_gutters?.[0]?.disabled,new:added_gutters?.[1]?.text,marker:added?.querySelector('.met-diff-marker')?.textContent},deleted:{old:deleted_gutters?.[0]?.text,new:deleted_gutters?.[1]?.text,new_disabled:deleted_gutters?.[1]?.disabled,marker:deleted?.querySelector('.met-diff-marker')?.textContent},renamed:{path:file('renamed')?.querySelector('h3')?.textContent,rename:file('renamed')?.querySelector('.met-diff-rename')?.textContent,old_gutter:renamed_gutters?.[0]?.text,new_gutter:renamed_gutters?.[1]?.text,unicode:renamed[2]?.querySelector('.met-diff-line-text')?.textContent,long_length:renamed[3]?.querySelector('.met-diff-line-text')?.textContent?.length??0,no_newline_marker:renamed[4]?.querySelector('.met-diff-marker')?.textContent,selected_count:file('renamed')?.querySelectorAll('.met-diff-line--selected').length??0,annotation:file('renamed')?.querySelector('.met-diff-annotation')?.textContent,viewed_label:file('renamed')?.querySelector('header button')?.textContent},binary_notice:file('binary')?.querySelector('.met-diff-empty')?.textContent,unavailable:file('unavailable')?.querySelector('.met-diff-unavailable')?.textContent,unavailable_alert:file('unavailable')?.querySelector('.met-diff-diagnostic')?.textContent,incomplete_notices:Array.from(document.querySelectorAll('#mounted-diff-view-primary .met-diff-truncated')).map(node=>node.textContent),empty_notice:document.querySelector('#mounted-diff-view-empty .met-diff-empty')?.textContent,malformed_diagnostic:document.querySelector('#mounted-diff-view-malformed .met-diff-diagnostic')?.textContent,split_rows:file('renamed')?.querySelectorAll('.met-diff-split-row').length??0,split_selected:document.querySelectorAll('#mounted-diff-view-primary .met-diff-split-cell.met-diff-line--selected').length}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-diff-view.document-facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-diff-view.document-facts-invalid".to_string())
}

fn mdv_click(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-diff-view.selector-invalid".to_string())?;
    let point = mdv_evaluate(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center',inline:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-diff-view.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-diff-view.pointer-target-missing".to_string())?;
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

fn mdv_evaluate(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-diff-view.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn mdv_wait(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if mdv_evaluate(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-diff-view.marker-timeout:{expression}"))
}
