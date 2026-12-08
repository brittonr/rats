fn validate_mounted_code_view(cdp: &mut Cdp) -> Result<Value, String> {
    mcv_wait(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewReady === 'true'",
    )?;
    let initial = mcv_facts(cdp)?;
    if initial["generation"] != "code-doc-1"
        || initial["selected"] != "lines:2-3"
        || initial["primary_wrap"] != "false"
        || initial["secondary_wrap"] != "false"
        || initial["intent_count"].as_u64() != Some(0)
        || initial["accepted_count"].as_u64() != Some(0)
    {
        return Err(format!(
            "mounted-code-view.initial-state-mismatch:{initial}"
        ));
    }

    let document = mcv_document_facts(cdp)?;
    let primary = document["primary_lines"]
        .as_array()
        .ok_or_else(|| "mounted-code-view.primary-lines-missing".to_string())?;
    if primary.len() != 7 {
        return Err("mounted-code-view.primary-line-count-mismatch".to_string());
    }
    let expected = [
        (1_u64, "\tlet alpha = 1;", false),
        (2, "", false),
        (3, "combining e\u{301} and astral \u{1f980}", false),
        (4, "fn main() {", false),
        (5, "    return 0;", false),
        (6, "overlap", true),
        (7, "tail revision 1", false),
    ];
    for (index, (number, text, diagnostic)) in expected.iter().enumerate() {
        let line = &primary[index];
        let number_matches = line["number"]
            .as_str()
            .and_then(|value| value.parse::<u64>().ok())
            == Some(*number);
        let text_matches = if index == 5 {
            line["text"]
                .as_str()
                .is_some_and(|value| value.starts_with(*text))
        } else {
            line["text"].as_str() == Some(*text)
        };
        let diagnostic_matches = line["diagnostic"].as_bool() == Some(*diagnostic);
        if !number_matches || !text_matches || !diagnostic_matches {
            return Err(format!(
                "mounted-code-view.primary-line-mismatch:{index}:{line}:number={number_matches}:text={text_matches}:diagnostic={diagnostic_matches}"
            ));
        }
    }
    if primary[0]["spans"].as_u64() != Some(2)
        || primary[5]["spans"].as_u64() != Some(0)
        || !primary[5]["text"]
            .as_str()
            .is_some_and(|text| text.starts_with("overlap"))
        || !document["fallback_diagnostic"]
            .as_str()
            .is_some_and(|text| text.contains("exceeds the line") && text.contains("is reversed"))
    {
        return Err("mounted-code-view.span-fallback-mismatch".to_string());
    }
    let selected_lines = primary
        .iter()
        .enumerate()
        .filter(|(_, line)| line["selected"] == Value::Bool(true))
        .map(|(index, _)| index + 1)
        .collect::<Vec<_>>();
    if selected_lines != vec![2, 3] {
        return Err("mounted-code-view.initial-selection-mismatch".to_string());
    }
    if document["primary_final_newline"] != Value::Bool(true)
        || document["secondary_final_newline"] != Value::Bool(false)
    {
        return Err("mounted-code-view.final-newline-mismatch".to_string());
    }
    let secondary = document["secondary_lines"]
        .as_array()
        .ok_or_else(|| "mounted-code-view.secondary-lines-missing".to_string())?;
    let long_line = secondary
        .get(7)
        .and_then(|line| line["text"].as_str())
        .ok_or_else(|| "mounted-code-view.long-line-missing".to_string())?;
    if secondary.len() != 8 || !long_line.starts_with("long ") || long_line.len() < 180 {
        return Err("mounted-code-view.long-line-mismatch".to_string());
    }
    if document["empty_notice"].as_str() != Some("Empty document")
        || document["binary_notice"].as_str() != Some("Binary content is not displayed")
        || !document["truncated_notice"]
            .as_str()
            .is_some_and(|text| text.contains("2 more line(s) omitted"))
    {
        return Err("mounted-code-view.content-state-mismatch".to_string());
    }

    mcv_click(
        cdp,
        "#mounted-code-view-primary .met-code-viewer-header button:nth-of-type(3)",
    )?;
    mcv_wait(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewPrimaryWrap === 'true'",
    )?;
    let wrapped = mcv_document_facts(cdp)?;
    if wrapped["primary_wrap"] != Value::Bool(true)
        || wrapped["secondary_wrap"] != Value::Bool(false)
    {
        return Err("mounted-code-view.wrap-leaked-to-secondary".to_string());
    }
    mcv_click(
        cdp,
        "#mounted-code-view-secondary .met-code-viewer-header button:nth-of-type(3)",
    )?;
    mcv_wait(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewSecondaryWrap === 'true'",
    )?;
    if mcv_document_facts(cdp)?["primary_wrap"] != Value::Bool(true) {
        return Err("mounted-code-view.wrap-isolation-mismatch".to_string());
    }

    mcv_click(
        cdp,
        "#mounted-code-view-primary .met-code-line:nth-child(5) .met-code-line-number",
    )?;
    mcv_wait(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewSelected === 'lines:3-5'",
    )?;
    let pointer = mcv_facts(cdp)?;
    if pointer["select_count"].as_u64() != Some(1)
        || pointer["accepted_count"].as_u64() != Some(1)
        || pointer["last_intent"] != "select:lines:3-5"
    {
        return Err(format!(
            "mounted-code-view.pointer-selection-mismatch:{pointer}"
        ));
    }
    let pointer_document = mcv_document_facts(cdp)?;
    let pointer_lines = pointer_document["primary_lines"]
        .as_array()
        .ok_or_else(|| "mounted-code-view.pointer-lines-missing".to_string())?
        .iter()
        .filter(|line| line["selected"] == Value::Bool(true))
        .count();
    if pointer_lines != 3 {
        return Err("mounted-code-view.pointer-selection-not-bounded".to_string());
    }

    mcv_evaluate(
        cdp,
        "document.querySelector('#mounted-code-view-primary .met-code-line:nth-child(7) .met-code-line-number')?.focus()",
    )?;
    if mcv_evaluate(
        cdp,
        "document.activeElement?.textContent === '7' && document.activeElement?.classList.contains('met-code-line-number')",
    )? != Value::Bool(true)
    {
        return Err("mounted-code-view.keyboard-focus-not-established".to_string());
    }
    mcv_enter(cdp)?;
    thread::sleep(POLL);
    if mcv_evaluate(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewSelected === 'lines:3-7'",
    )? != Value::Bool(true)
    {
        let facts = mcv_facts(cdp)?;
        return Err(format!(
            "mounted-code-view.keyboard-activation-failed:{facts}:active={}",
            mcv_evaluate(cdp, "document.activeElement?.textContent")?
        ));
    }
    let keyboard = mcv_facts(cdp)?;
    if keyboard["select_count"].as_u64() != Some(2)
        || keyboard["accepted_count"].as_u64() != Some(2)
        || keyboard["last_intent"] != "select:lines:3-7"
    {
        return Err(format!(
            "mounted-code-view.keyboard-selection-mismatch:{keyboard}"
        ));
    }
    if mcv_evaluate(
        cdp,
        "document.activeElement?.textContent === '7' && document.activeElement?.classList.contains('met-code-line-number')",
    )? != Value::Bool(true)
    {
        return Err("mounted-code-view.keyboard-focus-missing".to_string());
    }

    mcv_click(
        cdp,
        "#mounted-code-view-primary .met-code-viewer-header button:nth-of-type(1)",
    )?;
    mcv_wait(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewCopyCount === '1'",
    )?;
    mcv_click(
        cdp,
        "#mounted-code-view-primary .met-code-viewer-header button:nth-of-type(2)",
    )?;
    mcv_wait(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewDownloadCount === '1'",
    )?;

    mcv_evaluate(
        cdp,
        "(()=>{const scroll=document.querySelector('#code-view-scroll');if(scroll)scroll.scrollTop=40;document.querySelector('#mounted-code-view-primary .met-code-line:nth-child(5) .met-code-line-number')?.focus();if(scroll)scroll.scrollTop=40;return true})()",
    )?;
    let before_replace = mcv_scroll_and_focus(cdp)?;
    if before_replace["focused_line"] != "5" {
        return Err(format!(
            "mounted-code-view.replacement-focus-not-prepared:{before_replace}"
        ));
    }
    mcv_evaluate(
        cdp,
        "document.querySelector('#code-view-replace-generation')?.click()",
    )?;
    mcv_wait(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewGeneration === 'code-doc-2'",
    )?;
    let replacement = mcv_facts(cdp)?;
    if replacement["selected"] != "lines:3-7" {
        return Err("mounted-code-view.replacement-mutated-selection".to_string());
    }
    let after_replace = mcv_scroll_and_focus(cdp)?;
    if after_replace["focused_line"] != before_replace["focused_line"]
        || (after_replace["scroll_top"].as_f64().unwrap_or_default()
            - before_replace["scroll_top"].as_f64().unwrap_or_default())
        .abs()
            > 1.0
    {
        return Err(format!(
            "mounted-code-view.generation-focus-scroll-mismatch:{before_replace}:{after_replace}"
        ));
    }
    let replacement_document = mcv_document_facts(cdp)?;
    let replacement_lines = replacement_document["primary_lines"]
        .as_array()
        .ok_or_else(|| "mounted-code-view.replacement-lines-missing".to_string())?;
    if replacement_lines[6]["text"].as_str() != Some("tail revision 2") {
        return Err("mounted-code-view.generation-content-stale".to_string());
    }
    let replacement_selected = replacement_lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line["selected"] == Value::Bool(true))
        .map(|(index, _)| index + 1)
        .collect::<Vec<_>>();
    if replacement_selected != vec![3, 4, 5, 6, 7] {
        return Err("mounted-code-view.replacement-selected-another-line".to_string());
    }

    mcv_click(cdp, "#code-view-apply-retired")?;
    mcv_wait(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewRejectedCount === '1'",
    )?;
    let stale = mcv_facts(cdp)?;
    if stale["selected"] != "lines:3-7"
        || stale["last_intent_generation"] != "code-doc-1"
        || !stale["last_intent"]
            .as_str()
            .is_some_and(|intent| intent.starts_with("rejected:"))
    {
        return Err(format!(
            "mounted-code-view.stale-generation-accepted:{stale}"
        ));
    }

    mcv_click(cdp, "#code-view-clear-selection")?;
    mcv_wait(
        cdp,
        "document.querySelector('#mounted-code-view-runtime-fixture')?.dataset.mountedCodeViewSelected === 'none'",
    )?;
    let cleared = mcv_document_facts(cdp)?;
    let cleared_selected = cleared["primary_lines"]
        .as_array()
        .ok_or_else(|| "mounted-code-view.cleared-lines-missing".to_string())?
        .iter()
        .filter(|line| line["selected"] == Value::Bool(true))
        .count();
    if cleared_selected != 0 {
        return Err("mounted-code-view.caller-clear-did-not-render".to_string());
    }

    let accepted = mcv_facts(cdp)?;
    Ok(json!({
        "schema": "rats.code-view.browser.v1",
        "scenario": "code-view.supplied-spans-selection-generation.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-widgets-code-viewer.v1",
        "delivery": "browser-automation",
        "text_rejoin": "pass",
        "tab_combining_astral": "pass",
        "final_newline": "pass",
        "malformed_fallback": "pass",
        "empty_state": "pass",
        "binary_state": "pass",
        "truncated_state": "pass",
        "long_line": "pass",
        "wrap_isolation": "pass",
        "pointer_range_selection": "pass",
        "keyboard_range_selection": "pass",
        "generation_focus_scroll": "pass",
        "stale_generation_rejected": "pass",
        "accepted_selection_caller_owned": "pass",
        "copy_intent": "pass",
        "download_intent": "pass",
        "select_intents": accepted["select_count"],
        "accepted_selections": accepted["accepted_count"],
        "rejected_intents": accepted["rejected_count"],
        "authorized_effects": 0
    }))
}

fn mcv_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = mcv_evaluate(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-code-view-runtime-fixture');return {generation:root?.dataset.mountedCodeViewGeneration,selected:root?.dataset.mountedCodeViewSelected,primary_wrap:root?.dataset.mountedCodeViewPrimaryWrap,secondary_wrap:root?.dataset.mountedCodeViewSecondaryWrap,intent_count:Number(root?.dataset.mountedCodeViewIntentCount),select_count:Number(root?.dataset.mountedCodeViewSelectCount),copy_count:Number(root?.dataset.mountedCodeViewCopyCount),download_count:Number(root?.dataset.mountedCodeViewDownloadCount),wrap_count:Number(root?.dataset.mountedCodeViewWrapCount),accepted_count:Number(root?.dataset.mountedCodeViewAcceptedCount),rejected_count:Number(root?.dataset.mountedCodeViewRejectedCount),last_intent:root?.dataset.mountedCodeViewLastIntent,last_intent_generation:root?.dataset.mountedCodeViewLastIntentGeneration,retired_generation:root?.dataset.mountedCodeViewRetiredIntentGeneration}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-code-view.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-code-view.facts-invalid".to_string())
}

fn mcv_document_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = mcv_evaluate(
        cdp,
        "JSON.stringify((()=>{const lines=(root)=>Array.from(document.querySelectorAll(root+' .met-code-line')).map(line=>({number:line.querySelector('.met-code-line-number')?.textContent,text:line.querySelector('.met-code-line-text')?.textContent,spans:line.querySelectorAll('.met-code-span').length,selected:line.classList.contains('met-code-line--selected'),diagnostic:!!line.querySelector('.met-code-diagnostic')}));return {primary_lines:lines('#mounted-code-view-primary'),secondary_lines:lines('#mounted-code-view-secondary'),primary_final_newline:!!document.querySelector('#mounted-code-view-primary .met-code-final-newline'),secondary_final_newline:!!document.querySelector('#mounted-code-view-secondary .met-code-final-newline'),primary_wrap:!!document.querySelector('#mounted-code-view-primary .met-code-viewer--wrap'),secondary_wrap:!!document.querySelector('#mounted-code-view-secondary .met-code-viewer--wrap'),empty_notice:document.querySelector('#mounted-code-view-empty .met-code-notice')?.textContent,binary_notice:document.querySelector('#mounted-code-view-binary .met-code-notice')?.textContent,truncated_notice:document.querySelector('#mounted-code-view-truncated .met-code-notice')?.textContent,fallback_diagnostic:document.querySelector('#mounted-code-view-primary .met-code-line:nth-child(6) .met-code-diagnostic')?.textContent}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-code-view.document-facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-code-view.document-facts-invalid".to_string())
}

fn mcv_scroll_and_focus(cdp: &mut Cdp) -> Result<Value, String> {
    let result = mcv_evaluate(
        cdp,
        "JSON.stringify((()=>{const scroll=document.querySelector('#code-view-scroll');return {scroll_top:scroll?.scrollTop??0,focused_line:document.activeElement?.textContent??''}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-code-view.scroll-facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-code-view.scroll-facts-invalid".to_string())
}

fn mcv_click(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-code-view.selector-invalid".to_string())?;
    let point = mcv_evaluate(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;element.scrollIntoView({{block:'center',inline:'center'}});const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-code-view.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-code-view.pointer-target-missing".to_string())?;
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

fn mcv_enter(cdp: &mut Cdp) -> Result<(), String> {
    cdp.call(
        "Input.dispatchKeyEvent",
        json!({
            "type": "rawKeyDown",
            "key": "Enter",
            "code": "Enter",
            "windowsVirtualKeyCode": 13,
            "nativeVirtualKeyCode": 13,
            "text": "\r",
            "unmodifiedText": "\r"
        }),
    )?;
    cdp.call(
        "Input.dispatchKeyEvent",
        json!({"type": "char", "text": "\r", "unmodifiedText": "\r", "key": "Enter"}),
    )?;
    cdp.call(
        "Input.dispatchKeyEvent",
        json!({
            "type": "keyUp",
            "key": "Enter",
            "code": "Enter",
            "windowsVirtualKeyCode": 13,
            "nativeVirtualKeyCode": 13
        }),
    )?;
    Ok(())
}

fn mcv_evaluate(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-code-view.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn mcv_wait(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if mcv_evaluate(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-code-view.marker-timeout:{expression}"))
}
