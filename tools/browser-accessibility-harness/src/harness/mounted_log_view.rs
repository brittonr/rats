fn validate_mounted_log_view(cdp: &mut Cdp) -> Result<Value, String> {
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewReady === 'true'",
    )?;
    let initial = mlv_facts(cdp)?;
    if initial["generation"] != "log-gen-1"
        || initial["state"] != "empty"
        || initial["follow"] != "true"
        || initial["line_count"].as_u64() != Some(0)
        || initial["dropped_chars"].as_u64() != Some(0)
        || initial["gap_count"].as_u64() != Some(0)
        || initial["follow_intents"].as_u64() != Some(0)
    {
        return Err(format!("mounted-log-view.initial-state-mismatch:{initial}"));
    }
    if mlv_evaluate(
        cdp,
        "document.querySelector('#mounted-log-view-mount .met-log-empty')?.textContent",
    )? != "No log text"
    {
        return Err("mounted-log-view.empty-notice-missing".to_string());
    }

    mlv_click(cdp, "#log-append-chunks")?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewLineCount === '3'",
    )?;
    let chunks = mlv_facts(cdp)?;
    if chunks["state"] != "connected" {
        return Err("mounted-log-view.chunk-append-state-mismatch".to_string());
    }
    let lines = mlv_lines(cdp)?;
    let expected = ["boot ok", "alpha \u{03b1}", "\u{1f980}e\u{0301} tail"];
    if lines.len() != expected.len()
        || lines
            .iter()
            .zip(expected.iter())
            .any(|(line, expected)| line["text"].as_str() != Some(expected))
    {
        return Err(format!(
            "mounted-log-view.chunk-boundary-mismatch:{lines:?}"
        ));
    }
    if !lines[0]["class"]
        .as_str()
        .is_some_and(|class| class.contains("met-log-line--error"))
        || mlv_evaluate(
            cdp,
            "document.querySelector('#mounted-log-view-mount .met-log-line[data-line=\"0\"] .met-log-line-mark-label')?.textContent",
        )? != "error"
    {
        return Err("mounted-log-view.error-mark-missing".to_string());
    }

    mlv_click(cdp, "#log-append-long")?;
    thread::sleep(POLL);
    if mlv_evaluate(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewLineCount === '4'",
    )? != Value::Bool(true)
    {
        return Err(format!(
            "mounted-log-view.long-append-failed:{}:{:?}",
            mlv_facts(cdp)?,
            mlv_lines(cdp)?
        ));
    }
    let long = mlv_lines(cdp)?;
    if !long[3]["text"]
        .as_str()
        .is_some_and(|text| text.starts_with("long ") && text.len() > 160)
    {
        return Err("mounted-log-view.long-line-mismatch".to_string());
    }

    mlv_click(cdp, "#log-append-markup")?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewLineCount === '5'",
    )?;
    let markup = mlv_lines(cdp)?;
    if markup[4]["text"].as_str() != Some("<b>bold</b>\u{1b}[31mred\u{1b}[0m") {
        return Err("mounted-log-view.markup-text-mismatch".to_string());
    }
    if mlv_evaluate(
        cdp,
        "document.querySelectorAll('#mounted-log-view-mount .met-log-lines b').length",
    )? != 0
    {
        return Err("mounted-log-view.markup-was-interpreted".to_string());
    }

    mlv_click(
        cdp,
        "#mounted-log-view-mount .met-log-line[data-line=\"0\"] .met-log-line-text",
    )?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewSelectIntentCount === '1'",
    )?;
    let selected = mlv_facts(cdp)?;
    if selected["last_intent"] != "select:0" {
        return Err(format!(
            "mounted-log-view.selection-intent-mismatch:{selected}"
        ));
    }
    let copied = mlv_evaluate(
        cdp,
        "(()=>{const element=document.querySelector('#mounted-log-view-mount .met-log-line[data-line=\"0\"] .met-log-line-text');const selection=window.getSelection();selection.removeAllRanges();selection.selectAllChildren(element);return selection.toString()})()",
    )?;
    if copied.as_str() != Some("boot ok") {
        return Err("mounted-log-view.copyable-text-mismatch".to_string());
    }

    mlv_click(cdp, "#log-fill")?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewLineCount === '35'",
    )?;
    thread::sleep(POLL * 5);
    if mlv_evaluate(
        cdp,
        "(()=>{const el=document.querySelector('#mounted-log-view-mount .met-log-lines');return !!el && el.scrollTop + el.clientHeight >= el.scrollHeight - 2})()",
    )? != Value::Bool(true)
    {
        return Err(format!(
            "mounted-log-view.follow-at-tail-failed:{}:{}",
            mlv_facts(cdp)?,
            mlv_scroll(cdp)?
        ));
    }
    let tail = mlv_scroll(cdp)?;
    if tail["at_tail"] != Value::Bool(true) {
        return Err(format!("mounted-log-view.follow-at-tail-mismatch:{tail}"));
    }

    mlv_wheel(cdp, -240.0)?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewFollow === 'false'",
    )?;
    mlv_wait(
        cdp,
        "(()=>{const el=document.querySelector('#mounted-log-view-mount .met-log-lines');return !!el && el.scrollTop + el.clientHeight < el.scrollHeight - 2})()",
    )?;
    thread::sleep(POLL);
    let away_before = mlv_scroll(cdp)?;
    mlv_click(cdp, "#log-append-follow")?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewLineCount === '36'",
    )?;
    let away_after = mlv_scroll(cdp)?;
    if (away_after["scroll_top"].as_f64().unwrap_or_default()
        - away_before["scroll_top"].as_f64().unwrap_or_default())
    .abs()
        > 1.0
        || away_after["at_tail"] == Value::Bool(true)
    {
        return Err(format!(
            "mounted-log-view.scroll-away-was-pulled:{away_before}:{away_after}"
        ));
    }

    mlv_evaluate(
        cdp,
        "document.querySelector('#mounted-log-view-mount .met-log-lines')?.focus()",
    )?;
    dispatch_mounted_key(cdp, "End", "End", 35)?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewFollow === 'true'",
    )?;
    mlv_click(cdp, "#log-append-follow")?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewLineCount === '37'",
    )?;
    thread::sleep(POLL * 5);
    if mlv_evaluate(
        cdp,
        "(()=>{const el=document.querySelector('#mounted-log-view-mount .met-log-lines');return !!el && el.scrollTop + el.clientHeight >= el.scrollHeight - 2})()",
    )? != Value::Bool(true)
    {
        return Err(format!(
            "mounted-log-view.resume-follow-failed:{}:{}",
            mlv_facts(cdp)?,
            mlv_scroll(cdp)?
        ));
    }
    let resumed = mlv_facts(cdp)?;
    if resumed["follow_intents"].as_u64() != Some(2) {
        return Err(format!(
            "mounted-log-view.follow-resume-count-mismatch:{resumed}"
        ));
    }

    mlv_evaluate(
        cdp,
        "(()=>{const input=document.querySelector('#mounted-log-view-mount input[type=search]');input.focus();input.value='line';input.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertText',data:'line'}));return true})()",
    )?;
    mlv_wait(
        cdp,
        "Number(document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewSearchMatchCount) > 0",
    )?;
    let searched = mlv_facts(cdp)?;
    if searched["search_query"] != "line"
        || searched["search_active"] != "0"
        || mlv_evaluate(
            cdp,
            "document.querySelectorAll('#mounted-log-view-mount .met-log-line--active').length",
        )? != 1
    {
        return Err(format!("mounted-log-view.search-marks-mismatch:{searched}"));
    }
    mlv_click(
        cdp,
        "#mounted-log-view-mount .met-log-view-header button:nth-of-type(3)",
    )?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewSearchActive === '1'",
    )?;
    if mlv_evaluate(
        cdp,
        "document.querySelectorAll('#mounted-log-view-mount .met-log-line--active').length",
    )? != 1
    {
        return Err("mounted-log-view.search-navigation-mismatch".to_string());
    }

    mlv_click(cdp, "#log-source-gap")?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewGapCount === '1'",
    )?;
    if !mlv_evaluate(
        cdp,
        "Array.from(document.querySelectorAll('#mounted-log-view-mount .met-log-notice')).some(node=>node.textContent.includes('Source gap after visible line 0'))",
    )?
    .as_bool()
    .unwrap_or(false)
    {
        return Err("mounted-log-view.source-gap-notice-missing".to_string());
    }

    mlv_click(cdp, "#log-complete")?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewState === 'complete'",
    )?;

    mlv_click(cdp, "#log-overflow")?;
    mlv_wait(
        cdp,
        "Number(document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewDroppedChars) > 0",
    )?;
    if !mlv_evaluate(
        cdp,
        "Array.from(document.querySelectorAll('#mounted-log-view-mount .met-log-notice')).some(node=>node.textContent.includes('Retention dropped'))",
    )?
    .as_bool()
    .unwrap_or(false)
    {
        return Err("mounted-log-view.retention-notice-missing".to_string());
    }

    mlv_click(cdp, "#log-replace-stream")?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewGeneration === 'log-gen-2'",
    )?;
    let replacement = mlv_facts(cdp)?;
    if replacement["line_count"].as_u64() != Some(1)
        || replacement["state"] != "connected"
        || replacement["gap_count"].as_u64() != Some(0)
        || replacement["dropped_chars"].as_u64() != Some(0)
        || replacement["search_match_count"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-log-view.replacement-state-mismatch:{replacement}"
        ));
    }
    if mlv_lines(cdp)?[0]["text"].as_str() != Some("replacement generation") {
        return Err("mounted-log-view.replacement-text-mismatch".to_string());
    }

    mlv_click(cdp, "#log-deliver-late")?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewRejectedLateCount === '1'",
    )?;
    let late = mlv_facts(cdp)?;
    if late["generation"] != "log-gen-2"
        || late["last_intent"] != "late-rejected:log-gen-1"
        || mlv_lines(cdp)?[0]["text"].as_str() != Some("replacement generation")
    {
        return Err(format!("mounted-log-view.late-update-accepted:{late}"));
    }

    mlv_click(
        cdp,
        "#mounted-log-view-mount .met-log-view-header button:nth-of-type(4)",
    )?;
    mlv_wait(
        cdp,
        "document.querySelector('#mounted-log-view-runtime-fixture')?.dataset.mountedLogViewReadMoreIntentCount === '1'",
    )?;

    let accepted = mlv_facts(cdp)?;
    Ok(json!({
        "schema": "rats.log-view.browser.v1",
        "scenario": "log-view.chunks-follow-search-retention-lifecycle.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-widgets-log-view.v1",
        "delivery": "browser-automation",
        "empty_state": "pass",
        "complete_state": "pass",
        "chunk_boundaries": "pass",
        "unicode_boundary": "pass",
        "no_final_newline": "pass",
        "long_line": "pass",
        "inert_markup": "pass",
        "line_marks": "pass",
        "search_marks": "pass",
        "search_navigation": "pass",
        "follow_at_tail": "pass",
        "scroll_away": "pass",
        "resume_follow": "pass",
        "source_gap": "pass",
        "retention_gap": "pass",
        "selection_intent": "pass",
        "copyable_text": "pass",
        "read_more_intent": "pass",
        "lifecycle_replacement": "pass",
        "late_update_rejected": "pass",
        "authorized_effects": accepted["authorized_effects"],
        "follow_intents": accepted["follow_intents"],
        "search_intents": accepted["search_intents"],
        "selection_intents": accepted["select_intents"],
        "read_more_intents": accepted["read_more_intents"],
        "rejected_late_updates": accepted["rejected_late"],
    }))
}

fn mlv_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = mlv_evaluate(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-log-view-runtime-fixture');return {generation:root?.dataset.mountedLogViewGeneration,state:root?.dataset.mountedLogViewState,follow:root?.dataset.mountedLogViewFollow,line_count:Number(root?.dataset.mountedLogViewLineCount),dropped_chars:Number(root?.dataset.mountedLogViewDroppedChars),gap_count:Number(root?.dataset.mountedLogViewGapCount),search_query:root?.dataset.mountedLogViewSearchQuery,search_match_count:Number(root?.dataset.mountedLogViewSearchMatchCount),search_active:root?.dataset.mountedLogViewSearchActive,follow_intents:Number(root?.dataset.mountedLogViewFollowIntentCount),search_intents:Number(root?.dataset.mountedLogViewSearchIntentCount),select_intents:Number(root?.dataset.mountedLogViewSelectIntentCount),read_more_intents:Number(root?.dataset.mountedLogViewReadMoreIntentCount),rejected_late:Number(root?.dataset.mountedLogViewRejectedLateCount),last_intent:root?.dataset.mountedLogViewLastIntent,authorized_effects:Number(root?.dataset.mountedLogViewAuthorizedEffects)}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-log-view.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-log-view.facts-invalid".to_string())
}

fn mlv_lines(cdp: &mut Cdp) -> Result<Vec<Value>, String> {
    let result = mlv_evaluate(
        cdp,
        "JSON.stringify(Array.from(document.querySelectorAll('#mounted-log-view-mount .met-log-line')).map(line=>({text:line.querySelector('.met-log-line-text')?.textContent,class:line.className})))",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-log-view.lines-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-log-view.lines-invalid".to_string())
}

fn mlv_scroll(cdp: &mut Cdp) -> Result<Value, String> {
    let result = mlv_evaluate(
        cdp,
        "JSON.stringify((()=>{const el=document.querySelector('#mounted-log-view-mount .met-log-lines');return {scroll_top:el?.scrollTop??0,client_height:el?.clientHeight??0,scroll_height:el?.scrollHeight??0,at_tail:!!el && el.scrollTop+el.clientHeight>=el.scrollHeight-2}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-log-view.scroll-facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-log-view.scroll-facts-invalid".to_string())
}

fn mlv_wheel(cdp: &mut Cdp, delta_y: f64) -> Result<(), String> {
    let point = mlv_evaluate(
        cdp,
        "(()=>{const element=document.querySelector('#mounted-log-view-mount .met-log-lines');if(!element)return null;const rect=element.getBoundingClientRect();return {x:rect.left+rect.width/2,y:rect.top+rect.height/2}})()",
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-log-view.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-log-view.pointer-target-missing".to_string())?;
    cdp.call(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseWheel","x":x,"y":y,"deltaX":0.0,"deltaY":delta_y,"button":"none"}),
    )?;
    Ok(())
}

fn mlv_click(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-log-view.selector-invalid".to_string())?;
    let point = mlv_evaluate(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center',inline:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-log-view.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-log-view.pointer-target-missing".to_string())?;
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

fn mlv_evaluate(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-log-view.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn mlv_wait(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if mlv_evaluate(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-log-view.marker-timeout:{expression}"))
}
