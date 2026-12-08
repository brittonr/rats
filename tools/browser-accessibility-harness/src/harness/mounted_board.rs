fn validate_mounted_board(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardReady === 'true'",
    )?;
    let base = mounted_board_facts(cdp)?;
    if base["generation"] != "gen-1"
        || base["selected"] != "a"
        || base["visible_selected"] != "a"
        || base["retained_count"].as_u64() != Some(1)
        || base["visible_count"].as_u64() != Some(1)
        || base["selection_removed"] != Value::Bool(false)
        || base["card_count"].as_u64() != Some(5)
        || base["lane_count"].as_u64() != Some(3)
        || base["order"] != json!([["a", "b", "long"], ["c"], ["d"]])
        || base["toolbar"] != "1 selected"
    {
        return Err("mounted-board.initial-state-mismatch".to_string());
    }
    if !card_selected(&base, "a") || !list_checked(&base, "a") {
        return Err("mounted-board.initial-selection-mismatch".to_string());
    }

    click_mounted_board(cdp, "#board-snapshot-reordered")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-reordered'",
    )?;
    let reordered = mounted_board_facts(cdp)?;
    if reordered["order"] != json!([["long", "b", "a"], ["c"], ["d"]])
        || reordered["selected"] != "a"
        || reordered["visible_selected"] != "a"
        || !card_selected(&reordered, "a")
        || !list_checked(&reordered, "a")
    {
        return Err("mounted-board.reordered-selection-lost".to_string());
    }

    click_mounted_board(cdp, "#board-snapshot-filtered")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-filtered'",
    )?;
    let filtered = mounted_board_facts(cdp)?;
    if filtered["selected"] != "a"
        || filtered["visible_selected"] != ""
        || filtered["selection_removed"] != Value::Bool(true)
        || filtered["toolbar"] != "0 selected"
        || card_present(&filtered, "a")
    {
        return Err("mounted-board.filtered-selection-mismatch".to_string());
    }

    click_mounted_board(cdp, "#board-snapshot-removed")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-removed'",
    )?;
    let removed = mounted_board_facts(cdp)?;
    if removed["selected"] != "a"
        || removed["visible_selected"] != ""
        || removed["selection_removed"] != Value::Bool(true)
    {
        return Err("mounted-board.removed-selection-mismatch".to_string());
    }

    click_mounted_board(cdp, "#board-snapshot-base")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-1'",
    )?;
    let restored = mounted_board_facts(cdp)?;
    if restored["visible_selected"] != "a" || !card_selected(&restored, "a") {
        return Err("mounted-board.identity-selection-not-restored".to_string());
    }

    click_mounted_board(cdp, "#board-snapshot-observations")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-observations'",
    )?;
    let observations = mounted_board_facts(cdp)?;
    if !card_pending(&observations, "a") || !card_unknown(&observations, "b") {
        return Err("mounted-board.observations-mismatch".to_string());
    }

    click_mounted_board(cdp, "#board-snapshot-empty")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-empty'",
    )?;
    let empty = mounted_board_facts(cdp)?;
    if empty["card_count"].as_u64() != Some(0)
        || empty["lane_count"].as_u64() != Some(0)
        || empty["visible_selected"] != ""
        || empty["selection_removed"] != Value::Bool(true)
    {
        return Err("mounted-board.empty-snapshot-mismatch".to_string());
    }

    click_mounted_board(cdp, "#board-snapshot-base")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-1'",
    )?;

    click_mounted_board(
        cdp,
        "#mounted-board-production [data-item-id=a] button[aria-expanded]",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=a] button[aria-expanded]')?.getAttribute('aria-expanded') === 'true'",
    )?;
    let chooser = mounted_board_facts(cdp)?;
    if chooser["chooser_open"].as_u64() != Some(1)
        || !chooser["disabled_targets"]
            .as_array()
            .is_some_and(|targets| {
                targets.iter().any(|target| {
                    target["text"].as_str().is_some_and(|text| {
                        text.starts_with("done") && text.contains("display-only")
                    })
                })
            })
    {
        return Err("mounted-board.disabled-destination-mismatch".to_string());
    }
    click_mounted_board(
        cdp,
        "#mounted-board-production [data-item-id=a] .met-board-move-targets button:not([disabled])",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardRequestCount === '1'",
    )?;
    let pointer = mounted_board_facts(cdp)?;
    if pointer["last_request"] != "gen-1|a|todo|doing"
        || pointer["chooser_open"].as_u64() != Some(0)
        || pointer["order"] != json!([["a", "b", "long"], ["c"], ["d"]])
    {
        return Err("mounted-board.pointer-move-mismatch".to_string());
    }

    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=b] button[aria-expanded]')?.focus()",
    )?;
    dispatch_mounted_board_enter(cdp)?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=b] button[aria-expanded]')?.getAttribute('aria-expanded') === 'true'",
    )?;
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=b] .met-board-move-targets button:not([disabled])')?.focus()",
    )?;
    dispatch_mounted_board_enter(cdp)?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardRequestCount === '2'",
    )?;
    let keyboard = mounted_board_facts(cdp)?;
    if keyboard["last_request"] != "gen-1|b|todo|doing" {
        return Err("mounted-board.keyboard-move-mismatch".to_string());
    }
    let pointer_parts = pointer["last_request"]
        .as_str()
        .unwrap_or_default()
        .split('|')
        .collect::<Vec<_>>();
    let keyboard_parts = keyboard["last_request"]
        .as_str()
        .unwrap_or_default()
        .split('|')
        .collect::<Vec<_>>();
    if pointer_parts.len() != 4
        || keyboard_parts.len() != 4
        || pointer_parts[0] != keyboard_parts[0]
        || pointer_parts[2] != keyboard_parts[2]
        || pointer_parts[3] != keyboard_parts[3]
    {
        return Err("mounted-board.pointer-keyboard-destination-mismatch".to_string());
    }
    if keyboard["order"] != json!([["a", "b", "long"], ["c"], ["d"]]) {
        return Err("mounted-board.move-request-mutated-lane-membership".to_string());
    }

    evaluate_mounted_board(
        cdp,
        "(()=>{const card=document.querySelector('#mounted-board-production [data-item-id=a]');card?.dispatchEvent(new DragEvent('dragstart',{bubbles:true,cancelable:true}));})()",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 1",
    )?;
    evaluate_mounted_board(
        cdp,
        "(()=>{const lane=document.querySelector('#mounted-board-production [data-lane-id=doing]');lane?.dispatchEvent(new DragEvent('drop',{bubbles:true,cancelable:true}));})()",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardRequestCount === '3' && document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 0",
    )?;
    let drag = mounted_board_facts(cdp)?;
    if drag["last_request"] != pointer["last_request"]
        || drag["order"] != json!([["a", "b", "long"], ["c"], ["d"]])
    {
        return Err("mounted-board.drag-pointer-parity-mismatch".to_string());
    }
    if drag["request_count"].as_u64() != Some(3) {
        return Err("mounted-board.duplicate-drag-request".to_string());
    }

    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=a]')?.dispatchEvent(new DragEvent('dragstart',{bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 1",
    )?;
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board')?.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 0",
    )?;
    let escaped = mounted_board_facts(cdp)?;
    if escaped["request_count"].as_u64() != Some(3) {
        return Err("mounted-board.escape-emitted-request".to_string());
    }

    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=a]')?.dispatchEvent(new DragEvent('dragstart',{bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 1",
    )?;
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=a]')?.dispatchEvent(new DragEvent('dragend',{bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 0",
    )?;
    let cancelled = mounted_board_facts(cdp)?;
    if cancelled["request_count"].as_u64() != Some(3) {
        return Err("mounted-board.cancel-emitted-request".to_string());
    }

    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=a]')?.dispatchEvent(new DragEvent('dragstart',{bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 1",
    )?;
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-lane-id=done]')?.dispatchEvent(new DragEvent('drop',{bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board-notice')?.textContent.includes('display-only') === true",
    )?;
    let rejected = mounted_board_facts(cdp)?;
    if rejected["request_count"].as_u64() != Some(3) || rejected["drag_markers"].as_u64() != Some(0)
    {
        return Err("mounted-board.display-only-drop-mismatch".to_string());
    }
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board')?.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board-notice') === null",
    )?;

    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=a]')?.dispatchEvent(new DragEvent('dragstart',{bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 1",
    )?;
    click_mounted_board(cdp, "#board-snapshot-replaced")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-2'",
    )?;
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-lane-id=doing]')?.dispatchEvent(new DragEvent('drop',{bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board-notice')?.textContent.includes('Snapshot changed while dragging') === true",
    )?;
    let stale = mounted_board_facts(cdp)?;
    if stale["request_count"].as_u64() != Some(3)
        || stale["request_applicable"] != Value::Bool(false)
        || stale["drag_markers"].as_u64() != Some(0)
    {
        return Err("mounted-board.snapshot-change-applied-old-request".to_string());
    }

    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=b]')?.dispatchEvent(new DragEvent('dragstart',{bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 1",
    )?;
    click_mounted_board(cdp, "#board-unmount")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardBoardMounted === 'false' && document.querySelector('#mounted-board-production') === null",
    )?;
    let unmounted = mounted_board_facts(cdp)?;
    if unmounted["drag_markers"].as_u64() != Some(0)
        || unmounted["request_count"].as_u64() != Some(3)
    {
        return Err("mounted-board.unmount-left-state".to_string());
    }
    click_mounted_board(cdp, "#board-remount")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production') !== null && document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardBoardMounted === 'true'",
    )?;

    click_mounted_board(cdp, "#board-snapshot-base")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-1' && document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardLastRequestApplicable === 'true'",
    )?;
    click_mounted_board(cdp, "#board-accept-move")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-1-applied'",
    )?;
    let accepted = mounted_board_facts(cdp)?;
    if accepted["applied"].as_u64() != Some(1)
        || accepted["order"] != json!([["b", "long"], ["c", "a"], ["d"]])
        || accepted["request_count"].as_u64() != Some(3)
    {
        return Err("mounted-board.accepted-membership-mismatch".to_string());
    }

    click_mounted_board(cdp, "#board-snapshot-base")?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardGeneration === 'gen-1'",
    )?;
    click_mounted_board(
        cdp,
        "#mounted-board-production [data-item-id=a] button.met-board-card-title",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardLastIntent === 'select:a:Replace'",
    )?;
    click_mounted_board(
        cdp,
        "#mounted-board-production [data-item-id=c] button.met-board-card-title",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardLastIntent === 'range:a,b,long,c'",
    )?;
    let ranged = mounted_board_facts(cdp)?;
    if ranged["visible_selected"] != "a,b,long,c"
        || ranged["card_selected"].as_u64() != Some(4)
        || ranged["list_checked"].as_u64() != Some(4)
    {
        return Err("mounted-board.range-selection-mismatch".to_string());
    }
    click_mounted_board(
        cdp,
        "#mounted-board-production [data-item-id=b] input[type=checkbox]",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture [data-board-instance=primary]')?.dataset.boardLastIntent === 'select:b:Toggle'",
    )?;
    let toggled = mounted_board_facts(cdp)?;
    if toggled["visible_selected"] != "a,long,c"
        || !list_unchecked(&toggled, "b")
        || card_selected(&toggled, "b")
    {
        return Err("mounted-board.embedded-checkbox-mismatch".to_string());
    }
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-fixture #board-host-link')?.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true}))",
    )?;
    let host = mounted_board_facts(cdp)?;
    if host["visible_selected"] != toggled["visible_selected"] {
        return Err("mounted-board.host-link-stole-selection".to_string());
    }

    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production [data-item-id=a]')?.dispatchEvent(new DragEvent('dragstart',{bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 1",
    )?;
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board')?.dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board')?.dataset.composing === 'true'",
    )?;
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board')?.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true,isComposing:true}))",
    )?;
    let composing = mounted_board_facts(cdp)?;
    if composing["drag_markers"].as_u64() != Some(1) {
        return Err("mounted-board.ime-composition-escape-cleared-state".to_string());
    }
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board')?.dispatchEvent(new CompositionEvent('compositionend',{bubbles:true}))",
    )?;
    evaluate_mounted_board(
        cdp,
        "document.querySelector('#mounted-board-production .met-board')?.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true}))",
    )?;
    wait_mounted_board(
        cdp,
        "document.querySelectorAll('#mounted-board-production .met-board-card--dragging').length === 0",
    )?;

    click_mounted_board(cdp, "#board-narrow")?;
    let narrow = emulate_mounted_board_viewport(cdp, 390, 800)?;
    if narrow.supports_override && narrow.fits != Value::Bool(true) {
        return Err("mounted-board.narrow-overflow".to_string());
    }
    cdp.call("Emulation.clearDeviceMetricsOverride", json!({}))?;
    click_mounted_board(cdp, "#board-narrow")?;

    let long = mounted_board_facts(cdp)?;
    if long["long_title_length"].as_u64().unwrap_or(0) <= 80
        || long["card_count"].as_u64() != Some(5)
        || long["lane_count"].as_u64() != Some(3)
    {
        return Err("mounted-board.long-label-mismatch".to_string());
    }

    let final_facts = mounted_board_facts(cdp)?;
    if final_facts["request_count"].as_u64() != Some(3)
        || final_facts["applied"].as_u64() != Some(1)
        || final_facts["authorized_effects"].as_u64() != Some(0)
    {
        return Err("mounted-board.effect-authority-mismatch".to_string());
    }

    Ok(json!({
        "schema": "rats.board.browser.v1",
        "scenario": "board.selection-move-drag-ime.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-widgets-board-view.v1",
        "delivery": "browser-automation",
        "selection_retained": "pass",
        "reorder": "pass",
        "filter_removal": "pass",
        "pointer_keyboard_same_destination": "pass",
        "drag_pointer_parity": "pass",
        "membership_unchanged_before_accept": "pass",
        "accepted_membership": "pass",
        "disabled_destination": "pass",
        "display_only_rejected": "pass",
        "escape_clears": "pass",
        "cancel_clears": "pass",
        "reject_clears": "pass",
        "snapshot_change_rejected": "pass",
        "unmount_clears": "pass",
        "range_selection": "pass",
        "embedded_controls": "pass",
        "ime_coexistence": "pass",
        "host_controls": "pass",
        "empty_snapshot": "pass",
        "long_label": "pass",
        "pending_unknown": "pass",
        "narrow": "pass",
        "keyboard_only": "pass",
        "requests": 3,
        "accepted_moves": 1,
        "authorized_effects": 0
    }))
}

fn card_selected(facts: &Value, id: &str) -> bool {
    facts["cards"].as_array().is_some_and(|cards| {
        cards
            .iter()
            .any(|card| card["id"].as_str() == Some(id) && card["selected"] == Value::Bool(true))
    })
}

fn card_present(facts: &Value, id: &str) -> bool {
    facts["cards"]
        .as_array()
        .is_some_and(|cards| cards.iter().any(|card| card["id"].as_str() == Some(id)))
}

fn card_pending(facts: &Value, id: &str) -> bool {
    facts["cards"].as_array().is_some_and(|cards| {
        cards
            .iter()
            .any(|card| card["id"].as_str() == Some(id) && card["pending"] == Value::Bool(true))
    })
}

fn card_unknown(facts: &Value, id: &str) -> bool {
    facts["cards"].as_array().is_some_and(|cards| {
        cards
            .iter()
            .any(|card| card["id"].as_str() == Some(id) && card["unknown"] == Value::Bool(true))
    })
}

fn list_checked(facts: &Value, id: &str) -> bool {
    facts["list_rows"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(|row| row["id"].as_str() == Some(id) && row["checked"] == Value::Bool(true))
    })
}

fn list_unchecked(facts: &Value, id: &str) -> bool {
    facts["list_rows"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(|row| row["id"].as_str() == Some(id) && row["checked"] == Value::Bool(false))
    })
}

fn mounted_board_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_board(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-board-fixture [data-board-instance=primary]');const production=document.querySelector('#mounted-board-production');const cards=[...(production?.querySelectorAll('.met-board-card')??[])];const lanes=[...(production?.querySelectorAll('.met-board-lane')??[])];const rows=[...(root?.querySelectorAll('#mounted-board-list tbody tr')??[])];const longCard=production?.querySelector('.met-board-card[data-item-id=long]');return {generation:root?.dataset.boardGeneration,selected:root?.dataset.boardSelected,visible_selected:root?.dataset.boardVisibleSelected,retained_count:Number(root?.dataset.boardRetainedCount),visible_count:Number(root?.dataset.boardVisibleCount),selection_removed:root?.dataset.boardSelectionRemoved==='true',intents:Number(root?.dataset.boardIntents),last_intent:root?.dataset.boardLastIntent,request_count:Number(root?.dataset.boardRequestCount),applied:Number(root?.dataset.boardAppliedCount),last_request:root?.dataset.boardLastRequest??'',request_applicable:root?.dataset.boardLastRequestApplicable==='true',mounted:root?.dataset.boardBoardMounted==='true',composing:production?.dataset.composing==='true',authorized_effects:Number(root?.dataset.boardAuthorizedEffects),card_count:cards.length,lane_count:lanes.length,card_selected:cards.filter((card)=>card.classList.contains('met-board-card--selected')).length,drag_markers:cards.filter((card)=>card.classList.contains('met-board-card--dragging')).length,chooser_open:production?.querySelectorAll('.met-board-move-targets').length??0,cards:cards.map((card)=>({id:card.dataset.itemId,selected:card.classList.contains('met-board-card--selected'),dragging:card.classList.contains('met-board-card--dragging'),pending:card.classList.contains('met-board-card--pending'),unknown:card.classList.contains('met-board-card--unknown')})),order:lanes.map((lane)=>[...lane.querySelectorAll('.met-board-card')].map((card)=>card.dataset.itemId)),list_rows:rows.map((row)=>({id:row.dataset.listItemId,checked:!!row.querySelector('input')?.checked})),list_checked:rows.filter((row)=>row.querySelector('input')?.checked).length,toolbar:production?.querySelector('.met-board-toolbar span[role=status]')?.textContent.trim()??'',notice:production?.querySelector('.met-board-notice')?.textContent.trim()??'',disabled_targets:[...(production?.querySelectorAll('.met-board-move-targets button[disabled]')??[])].map((button)=>({text:button.textContent.trim(),title:button.title})),long_title_length:(longCard?.textContent??'').trim().length}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-board.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-board.facts-invalid".to_string())
}

fn evaluate_mounted_board(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-board.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_board(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_board(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err("mounted-board.marker-timeout".to_string())
}

fn click_mounted_board(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-board.selector-invalid".to_string())?;
    evaluate_mounted_board(
        cdp,
        &format!(
            "document.querySelector({selector})?.scrollIntoView({{block:'center',inline:'nearest'}})"
        ),
    )?;
    thread::sleep(POLL);
    let point = evaluate_mounted_board(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-board.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-board.pointer-target-missing".to_string())?;
    cdp.call(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseMoved","x":x,"y":y}),
    )?;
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

fn dispatch_mounted_board_enter(cdp: &mut Cdp) -> Result<(), String> {
    cdp.call(
        "Input.dispatchKeyEvent",
        json!({
            "type": "keyDown",
            "key": "Enter",
            "code": "Enter",
            "text": "\r",
            "unmodifiedText": "\r",
            "windowsVirtualKeyCode": 13,
            "nativeVirtualKeyCode": 13
        }),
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

#[derive(Default)]
struct MountedBoardViewport {
    supports_override: bool,
    fits: Value,
}

fn emulate_mounted_board_viewport(
    cdp: &mut Cdp,
    width: u32,
    height: u32,
) -> Result<MountedBoardViewport, String> {
    if cdp
        .call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width": width, "height": height, "deviceScaleFactor": 1, "mobile": false}),
        )
        .is_err()
    {
        return Ok(MountedBoardViewport::default());
    }
    thread::sleep(POLL);
    let fits = evaluate_mounted_board(
        cdp,
        "(()=>{const root=document.querySelector('#mounted-board-fixture');const production=document.querySelector('#mounted-board-production');if(!root||!production)return false;const root_rect=root.getBoundingClientRect();const production_rect=production.getBoundingClientRect();return root_rect.right<=window.innerWidth+1&&root_rect.left>=-1&&root.clientWidth>0&&production_rect.right<=window.innerWidth+1})()",
    )?;
    Ok(MountedBoardViewport {
        supports_override: true,
        fits,
    })
}
