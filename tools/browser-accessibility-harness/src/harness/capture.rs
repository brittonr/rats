// r[verify listbox_model.browser_ordering]
// r[verify listbox_model.browser_ordering.scenario]
struct BrowserRuntimeCapture {
    browser_identity: Value,
    fixtures: Vec<Value>,
    mounted_board: Value,
    mounted_dependency_graph: Value,
    mounted_tabs: Value,
    mounted_knowledge_graph: Value,
    mounted_code_view: Value,
    mounted_diff_view: Value,
    mounted_log_view: Value,
    mounted_listbox: Value,
    mounted_navigation_rail: Value,
    mounted_table_edit: Value,
    mounted_rich_icon: Value,
    mounted_data_table: Value,
    mounted_record_views: Value,
    mounted_render_progress: Value,
    mounted_story_comparison: Value,
    mounted_theme_scope: Value,
    mounted_motion: Value,
    mounted_modal: Value,
    mounted_menu: Value,
    mounted_command_palette: Value,
    mounted_tree: Value,
    rejected_diagnostic: String,
}

fn capture_browser_runtime(
    cdp: &mut Cdp,
    manifest: &Value,
) -> Result<BrowserRuntimeCapture, String> {
    let browser_identity = cdp.call("Browser.getVersion", json!({}))?;
    validate_browser_identity(&browser_identity)?;
    cdp.call("Runtime.enable", json!({}))?;
    cdp.call("DOM.enable", json!({}))?;
    cdp.call("Accessibility.enable", json!({}))?;
    wait_for_readiness(cdp)?;
    validate_portability_interaction(cdp)?;
    let rejected_diagnostic = validate_failure_shell(cdp)?;
    validate_fixture_metadata(cdp, manifest)?;
    let mounted_tabs = validate_mounted_tabs(cdp)?;
    let mounted_knowledge_graph = validate_mounted_knowledge_graph(cdp)?;
    let mounted_code_view = validate_mounted_code_view(cdp)?;
    let mounted_diff_view = validate_mounted_diff_view(cdp)?;
    let mounted_log_view = validate_mounted_log_view(cdp)?;
    let mounted_listbox = validate_mounted_listbox(cdp)?;
    let mounted_table_edit = validate_mounted_table_edit(cdp)?;
    let mounted_motion = validate_mounted_motion(cdp)?;
    let mounted_navigation_rail = validate_mounted_navigation_rail(cdp)?;
    let mounted_dependency_graph = validate_mounted_dependency_graph(cdp)?;
    let mounted_board = validate_mounted_board(cdp)?;
    let mounted_rich_icon = validate_mounted_rich_icon(cdp)?;
    let mounted_data_table = validate_mounted_data_table(cdp)?;
    let mounted_record_views = validate_mounted_record_views(cdp)?;
    let mounted_render_progress = validate_mounted_render_progress(cdp)?;
    let mounted_story_comparison = validate_mounted_story_comparison(cdp, &browser_identity)?;
    let mounted_theme_scope = validate_mounted_theme_scope(cdp)?;
    let focused_key = focus_first_linked_node(cdp, manifest)?;
    let document = cdp.call("DOM.getDocument", json!({"depth": 0}))?;
    let root_node_id = document["root"]["nodeId"]
        .as_u64()
        .ok_or_else(|| "dom.root-missing".to_string())?;
    let allowlist = fixture_text_allowlist(manifest)?;
    let fixtures = capture_fixtures(cdp, root_node_id, manifest, &allowlist, &focused_key)?;
    let mounted_modal = validate_mounted_modal(cdp)?;
    let mounted_menu = validate_mounted_menu(cdp)?;
    let mounted_command_palette = validate_mounted_command_palette(cdp)?;
    let mounted_tree = validate_mounted_tree(cdp)?;
    Ok(BrowserRuntimeCapture {
        browser_identity,
        fixtures,
        mounted_board,
        mounted_dependency_graph,
        mounted_tabs,
        mounted_knowledge_graph,
        mounted_code_view,
        mounted_diff_view,
        mounted_log_view,
        mounted_listbox,
        mounted_navigation_rail,
        mounted_table_edit,
        mounted_rich_icon,
        mounted_data_table,
        mounted_record_views,
        mounted_render_progress,
        mounted_story_comparison,
        mounted_theme_scope,
        mounted_motion,
        mounted_modal,
        mounted_menu,
        mounted_command_palette,
        mounted_tree,
        rejected_diagnostic,
    })
}

fn validate_mounted_listbox(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-listbox-runtime-fixture')?.dataset.listboxReady === 'true'",
    )?;
    let facts = mounted_listbox_facts(cdp)?;
    if facts["value"] != "Alpha" || facts["callback_count"].as_u64() != Some(0) {
        return Err("mounted-listbox.initial-state-mismatch".to_string());
    }
    if facts["control_count"].as_u64() != Some(1) {
        return Err("mounted-listbox.control-missing".to_string());
    }
    evaluate_mounted_table_edit(
        cdp,
        "document.querySelector('.met-searchable-select-input')?.focus()",
    )?;
    thread::sleep(POLL);
    let opened = mounted_listbox_facts(cdp)?;
    if opened["expanded"] != "true"
        || opened["option_count"].as_u64() != Some(3)
        || opened["active"] != "semantic.headless-listbox.option.option-0"
    {
        return Err("mounted-listbox.open-semantics-mismatch".to_string());
    }
    dispatch_listbox_key(cdp, "ArrowDown", "ArrowDown", 40)?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('.met-searchable-select-input')?.getAttribute('aria-activedescendant') === 'semantic.headless-listbox.option.option-1'",
    )?;
    dispatch_listbox_key(cdp, "Enter", "Enter", 13)?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-listbox-runtime-fixture')?.dataset.listboxValue === 'Beta'",
    )?;
    let entered = mounted_listbox_facts(cdp)?;
    if entered["callback_count"].as_u64() != Some(1) || entered["expanded"] != "false" {
        return Err(format!("mounted-listbox.enter-commit-mismatch:{entered}"));
    }

    dispatch_listbox_key(cdp, "ArrowDown", "ArrowDown", 40)?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('.met-searchable-select-dropdown[role=listbox]') !== null",
    )?;
    dispatch_listbox_key(cdp, "Escape", "Escape", 27)?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('.met-searchable-select-input')?.getAttribute('aria-expanded') === 'false'",
    )?;
    if mounted_listbox_facts(cdp)?["callback_count"].as_u64() != Some(1) {
        return Err("mounted-listbox.escape-called-callback".to_string());
    }
    dispatch_listbox_key(cdp, "ArrowDown", "ArrowDown", 40)?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('.met-searchable-select-input')?.getAttribute('aria-expanded') === 'true'",
    )?;
    evaluate_mounted_table_edit(
        cdp,
        "document.querySelector('.met-searchable-select-input')?.blur()",
    )?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('.met-searchable-select-input')?.getAttribute('aria-expanded') === 'false'",
    )?;
    if mounted_listbox_facts(cdp)?["callback_count"].as_u64() != Some(1) {
        return Err("mounted-listbox.blur-called-callback".to_string());
    }

    evaluate_mounted_table_edit(
        cdp,
        "(()=>{const input=document.querySelector('.met-searchable-select-input');input.focus();input.dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true,data:'G'}));input.value='Gamma';input.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertCompositionText',data:'Gamma'}));return true})()",
    )?;
    thread::sleep(POLL);
    if mounted_listbox_facts(cdp)?["option_count"].as_u64() != Some(3) {
        return Err("mounted-listbox.composition-leaked-query".to_string());
    }
    evaluate_mounted_table_edit(
        cdp,
        "(()=>{const input=document.querySelector('.met-searchable-select-input');input.dispatchEvent(new CompositionEvent('compositionend',{bubbles:true,data:'Gamma'}));input.value='Gamma';input.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertText',data:'Gamma'}));return true})()",
    )?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelectorAll('.met-searchable-select-option[role=option]').length === 1",
    )?;
    evaluate_mounted_table_edit(
        cdp,
        "document.querySelector('.met-searchable-select-option[role=option]')?.dispatchEvent(new MouseEvent('mousedown',{bubbles:true,button:0}))",
    )?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-listbox-runtime-fixture')?.dataset.listboxValue === 'Gamma'",
    )?;
    let accepted = mounted_listbox_facts(cdp)?;
    if accepted["callback_count"].as_u64() != Some(2) {
        return Err("mounted-listbox.pointer-commit-mismatch".to_string());
    }

    Ok(json!({
        "schema": "rats.listbox.browser.v1",
        "scenario": "listbox.keyboard-pointer-blur-composition.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-widgets-searchable-select.v1",
        "keyboard": "pass",
        "pointer": "pass",
        "escape": "pass",
        "blur": "pass",
        "composition": "pass",
        "semantic_roles": "pass",
        "final_value": accepted["value"],
        "callback_count": accepted["callback_count"],
    }))
}

fn dispatch_listbox_key(cdp: &mut Cdp, key: &str, code: &str, key_code: u16) -> Result<(), String> {
    let key = serde_json::to_string(key).map_err(|_| "mounted-listbox.key-invalid".to_string())?;
    let code =
        serde_json::to_string(code).map_err(|_| "mounted-listbox.code-invalid".to_string())?;
    evaluate_mounted_table_edit(
        cdp,
        &format!(
            "document.querySelector('.met-searchable-select-input')?.dispatchEvent(new KeyboardEvent('keydown',{{key:{key},code:{code},keyCode:{key_code},which:{key_code},bubbles:true}}))"
        ),
    )?;
    Ok(())
}

fn mounted_listbox_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_table_edit(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-listbox-runtime-fixture');const control=document.querySelector('.met-searchable-select-input');return {value:root?.dataset.listboxValue,callback_count:Number(root?.dataset.listboxCallbackCount),expanded:control?.getAttribute('aria-expanded'),active:control?.getAttribute('aria-activedescendant'),option_count:document.querySelectorAll('.met-searchable-select-option[role=option]').length,control_count:document.querySelectorAll('.met-searchable-select-input').length}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-listbox.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-listbox.facts-invalid".to_string())
}

fn validate_mounted_table_edit(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-table-edit-runtime-fixture')?.dataset.tableReady === 'true'",
    )?;
    let initial = mounted_table_edit_facts(cdp)?;
    if initial["value"] != "old"
        || initial["commit_count"].as_u64() != Some(0)
        || initial["draft_count"].as_u64() != Some(0)
    {
        return Err("mounted-table-edit.initial-state-mismatch".to_string());
    }

    open_table_editor(cdp)?;
    set_table_input(cdp, "cancelled")?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-table-edit-runtime-fixture')?.dataset.tableDraftCount === '1'",
    )?;
    dispatch_table_key(cdp, "Escape", "Escape", 27)?;
    wait_mounted_table_edit(cdp, "!document.querySelector('.met-table-cell-input')")?;
    let cancelled = mounted_table_edit_facts(cdp)?;
    if cancelled["value"] != "old" || cancelled["commit_count"].as_u64() != Some(0) {
        return Err("mounted-table-edit.escape-mutated-caller".to_string());
    }

    open_table_editor(cdp)?;
    set_table_input(cdp, "entered")?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-table-edit-runtime-fixture')?.dataset.tableDraftCount === '2'",
    )?;
    dispatch_table_key(cdp, "Enter", "Enter", 13)?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-table-edit-runtime-fixture')?.dataset.tableValue === 'entered' && document.querySelector('#mounted-table-edit-runtime-fixture')?.dataset.tableCommitCount === '1'",
    )?;
    thread::sleep(POLL);
    let entered = mounted_table_edit_facts(cdp)?;
    if entered["commit_count"].as_u64() != Some(1)
        || entered["events"] != "draft,draft,proposal,callback"
    {
        return Err("mounted-table-edit.enter-order-mismatch".to_string());
    }

    open_table_editor(cdp)?;
    evaluate_mounted_table_edit(
        cdp,
        "(()=>{const input=document.querySelector('.met-table-cell-input');input.dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true,data:'p'}));input.value='partial';input.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertCompositionText',data:'partial'}));return true})()",
    )?;
    thread::sleep(POLL);
    let composing = mounted_table_edit_facts(cdp)?;
    if composing["draft_count"].as_u64() != Some(2) || composing["commit_count"].as_u64() != Some(1)
    {
        return Err("mounted-table-edit.composition-leaked-draft".to_string());
    }
    evaluate_mounted_table_edit(
        cdp,
        "(()=>{const input=document.querySelector('.met-table-cell-input');input.dispatchEvent(new CompositionEvent('compositionend',{bubbles:true,data:'composed'}));input.value='composed';input.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertText',data:'composed'}));return true})()",
    )?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-table-edit-runtime-fixture')?.dataset.tableDraftCount === '3'",
    )?;
    dispatch_table_key(cdp, "Escape", "Escape", 27)?;
    wait_mounted_table_edit(cdp, "!document.querySelector('.met-table-cell-input')")?;

    open_table_editor(cdp)?;
    set_table_input(cdp, "blurred")?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-table-edit-runtime-fixture')?.dataset.tableDraftCount === '4'",
    )?;
    evaluate_mounted_table_edit(
        cdp,
        "document.querySelector('.met-table-cell-input')?.blur()",
    )?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('#mounted-table-edit-runtime-fixture')?.dataset.tableValue === 'blurred' && document.querySelector('#mounted-table-edit-runtime-fixture')?.dataset.tableCommitCount === '2'",
    )?;
    let accepted = mounted_table_edit_facts(cdp)?;
    if accepted["last_proposal"] != "row-a:name:blurred"
        || accepted["events"] != "draft,draft,proposal,callback,draft,draft,proposal,callback"
    {
        return Err("mounted-table-edit.blur-order-mismatch".to_string());
    }

    Ok(json!({
        "schema": "rats.table-edit-session.browser.v1",
        "scenario": "table-edit.enter-escape-blur-composition.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-table-data-table.v1",
        "delivery": "browser-automation",
        "enter_commit": "pass",
        "escape_cancel": "pass",
        "blur_single_commit": "pass",
        "composition_boundary": "pass",
        "proposal_before_callback": "pass",
        "caller_authority_effects": 0,
        "commit_count": accepted["commit_count"],
        "draft_count": accepted["draft_count"],
    }))
}

fn open_table_editor(cdp: &mut Cdp) -> Result<(), String> {
    evaluate_mounted_table_edit(
        cdp,
        "document.querySelector('[data-table-row=\"0\"][data-table-column=\"0\"]')?.dispatchEvent(new MouseEvent('dblclick',{bubbles:true,detail:2}))",
    )?;
    wait_mounted_table_edit(
        cdp,
        "document.querySelector('.met-table-cell-input') !== null",
    )
}

fn set_table_input(cdp: &mut Cdp, value: &str) -> Result<(), String> {
    let value =
        serde_json::to_string(value).map_err(|_| "mounted-table-edit.value-invalid".to_string())?;
    evaluate_mounted_table_edit(
        cdp,
        &format!(
            "(()=>{{const input=document.querySelector('.met-table-cell-input');input.focus();input.value={value};input.dispatchEvent(new InputEvent('input',{{bubbles:true,inputType:'insertText',data:{value}}}));return true}})()"
        ),
    )?;
    Ok(())
}

fn dispatch_table_key(cdp: &mut Cdp, key: &str, code: &str, key_code: u16) -> Result<(), String> {
    let key =
        serde_json::to_string(key).map_err(|_| "mounted-table-edit.key-invalid".to_string())?;
    let code =
        serde_json::to_string(code).map_err(|_| "mounted-table-edit.code-invalid".to_string())?;
    evaluate_mounted_table_edit(
        cdp,
        &format!(
            "document.querySelector('.met-table-cell-input')?.dispatchEvent(new KeyboardEvent('keydown',{{key:{key},code:{code},keyCode:{key_code},which:{key_code},bubbles:true}}))"
        ),
    )?;
    Ok(())
}

fn mounted_table_edit_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_table_edit(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-table-edit-runtime-fixture');return {value:root?.dataset.tableValue,commit_count:Number(root?.dataset.tableCommitCount),draft_count:Number(root?.dataset.tableDraftCount),events:root?.dataset.tableEvents,last_proposal:root?.dataset.tableLastProposal,diagnostic:root?.dataset.tableDiagnostic}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-table-edit.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-table-edit.facts-invalid".to_string())
}

fn evaluate_mounted_table_edit(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-table-edit.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_table_edit(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_table_edit(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-runtime.marker-timeout:{expression}"))
}

fn validate_mounted_tabs(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-runtime-fixture')?.dataset.mountedTabsReady === 'true'",
    )?;
    evaluate_mounted_tabs(
        cdp,
        "document.querySelector('[data-mounted-tab-id=\"tab.overview\"]')?.focus()",
    )?;
    let initial = mounted_tabs_facts(cdp)?;
    if initial["generation"].as_u64() != Some(1)
        || initial["selected"] != "tab.overview"
        || initial["focused"] != "tab.overview"
        || initial["active"] != "tab.overview"
    {
        return Err("mounted-tabs.initial-state-mismatch".to_string());
    }

    dispatch_mounted_key(cdp, "ArrowRight", "ArrowRight", 39)?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsFocused === 'tab.details' && document.activeElement?.dataset.mountedTabId === 'tab.details'",
    )?;
    let manual = mounted_tabs_facts(cdp)?;
    if manual["selected"] != "tab.overview" || manual["focused"] != "tab.details" {
        return Err("mounted-tabs.manual-selection-mutated".to_string());
    }

    dispatch_mounted_key(cdp, "Enter", "Enter", 13)?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsSelected === 'tab.details'",
    )?;
    click_mounted_tabs(cdp, "[data-mounted-tab-id=\"tab.history\"]")?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsSelected === 'tab.history' && document.activeElement?.dataset.mountedTabId === 'tab.history'",
    )?;
    let accepted = mounted_tabs_facts(cdp)?;
    if accepted["focused"] != "tab.history"
        || accepted["transitions"]
            != "focus-changed,selection-proposed,selection-committed,focus-changed,selection-proposed,selection-committed"
        || accepted["semantic_hash"]
            .as_str()
            .is_none_or(|hash| hash.len() != 64)
    {
        return Err("mounted-tabs.production-order-mismatch".to_string());
    }

    let generation = accepted["generation"]
        .as_u64()
        .ok_or_else(|| "mounted-tabs.generation-missing".to_string())?;
    dispatch_mounted_key(cdp, "ArrowUp", "ArrowUp", 38)?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsTransitions?.endsWith('rejected')",
    )?;
    let rejected = mounted_tabs_facts(cdp)?;
    if rejected["generation"].as_u64() != Some(generation)
        || rejected["selected"] != "tab.history"
        || rejected["focused"] != "tab.history"
    {
        return Err("mounted-tabs.rejection-mutated-state".to_string());
    }

    click_mounted_tabs(cdp, "#mounted-tabs-cleanup")?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-cleanup-marker')?.dataset.mountedTabsCleanup === 'pass' && !document.querySelector('[data-mounted-tab-id]')",
    )?;
    click_mounted_tabs(cdp, "#mounted-tabs-remount")?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-production-path')?.dataset.mountedTabsSelected === 'tab.overview' && document.querySelector('#mounted-tabs-runtime-fixture')?.dataset.mountedTabsLifecycle === 'remounted'",
    )?;
    click_mounted_tabs(cdp, "#mounted-tabs-cleanup")?;
    wait_mounted_tabs(
        cdp,
        "document.querySelector('#mounted-tabs-cleanup-marker')?.dataset.mountedTabsCleanup === 'pass'",
    )?;

    Ok(json!({
        "schema": "rats.mounted-tabs.browser.v1",
        "scenario": "tabs.horizontal-manual.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "meteorite-tabs-adapter.v1",
        "delivery": "browser-automation",
        "initial_generation": 1,
        "final_generation": generation,
        "selected": "tab.history",
        "focused": "tab.history",
        "transition_order": "focus-proposal-commit",
        "semantic_hash": accepted["semantic_hash"],
        "focus_observation": "dom-active-element",
        "disabled_hidden_skip": "pass",
        "manual_selection_preserved": "pass",
        "rejected_input_preserved": "pass",
        "remount": "pass",
        "cleanup": "pass"
    }))
}

fn validate_mounted_knowledge_graph(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_knowledge_graph(
        cdp,
        "document.querySelector('#mounted-knowledge-graph-runtime-fixture')?.dataset.mountedKnowledgeGraphReady === 'true'",
    )?;
    evaluate_mounted_knowledge_graph(
        cdp,
        "document.querySelector('[data-document-id=\"doc\"]')?.focus()",
    )?;
    let initial = mounted_knowledge_graph_facts(cdp)?;
    if initial["selected"] != "doc"
        || initial["last_intent"] != "none"
        || initial["selection_count"].as_u64() != Some(0)
        || initial["activation_count"].as_u64() != Some(0)
        || initial["authorized_effects"].as_u64() != Some(0)
        || initial["active"] != "doc"
    {
        return Err("mounted-knowledge-graph.initial-state-mismatch".to_string());
    }

    dispatch_mounted_key(cdp, "ArrowRight", "ArrowRight", 39)?;
    wait_mounted_knowledge_graph(
        cdp,
        "document.querySelector('#mounted-knowledge-graph-runtime-fixture')?.dataset.mountedKnowledgeGraphSelected === 'other'",
    )?;
    let keyboard_selection = mounted_knowledge_graph_facts(cdp)?;
    if keyboard_selection["last_intent"] != "select:other"
        || keyboard_selection["selection_count"].as_u64() != Some(1)
        || keyboard_selection["active"] != "doc"
    {
        return Err("mounted-knowledge-graph.keyboard-selection-mismatch".to_string());
    }

    dispatch_mounted_key(cdp, "Enter", "Enter", 13)?;
    wait_mounted_knowledge_graph(
        cdp,
        "document.querySelector('#mounted-knowledge-graph-runtime-fixture')?.dataset.mountedKnowledgeGraphLastIntent === 'activate:doc'",
    )?;
    let keyboard_activation = mounted_knowledge_graph_facts(cdp)?;
    if keyboard_activation["selected"] != "other"
        || keyboard_activation["activation_count"].as_u64() != Some(1)
        || keyboard_activation["authorized_effects"].as_u64() != Some(0)
    {
        return Err("mounted-knowledge-graph.keyboard-activation-mismatch".to_string());
    }

    click_mounted_knowledge_graph(cdp, "[data-document-id=\"third\"]", false)?;
    wait_mounted_knowledge_graph(
        cdp,
        "document.querySelector('#mounted-knowledge-graph-runtime-fixture')?.dataset.mountedKnowledgeGraphSelected === 'third' && document.activeElement?.dataset.documentId === 'third'",
    )?;
    let pointer_selection = mounted_knowledge_graph_facts(cdp)?;
    if pointer_selection["last_intent"] != "select:third"
        || pointer_selection["selection_count"].as_u64() != Some(2)
    {
        return Err("mounted-knowledge-graph.pointer-selection-mismatch".to_string());
    }

    click_mounted_knowledge_graph(cdp, "[data-document-id=\"third\"]", true)?;
    wait_mounted_knowledge_graph(
        cdp,
        "document.querySelector('#mounted-knowledge-graph-runtime-fixture')?.dataset.mountedKnowledgeGraphLastIntent === 'activate:third'",
    )?;
    let accepted = mounted_knowledge_graph_facts(cdp)?;
    if accepted["selected"] != "third"
        || accepted["activation_count"].as_u64() != Some(2)
        || accepted["authorized_effects"].as_u64() != Some(0)
    {
        return Err("mounted-knowledge-graph.pointer-activation-mismatch".to_string());
    }

    dispatch_mounted_key(cdp, "Escape", "Escape", 27)?;
    let rejected = mounted_knowledge_graph_facts(cdp)?;
    if rejected != accepted {
        return Err("mounted-knowledge-graph.rejection-mutated-state".to_string());
    }

    Ok(json!({
        "schema": "rats.mounted-knowledge-graph.browser.v1",
        "scenario": "knowledge-graph.keyboard-pointer.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-widgets-knowledge-graph.v1",
        "delivery": "browser-automation",
        "initial_selected": "doc",
        "final_selected": "third",
        "keyboard_selection": "pass",
        "keyboard_activation": "pass",
        "pointer_selection": "pass",
        "pointer_activation": "pass",
        "rejected_input_preserved": "pass",
        "focus_observation": "dom-active-element",
        "node_count": 3,
        "edge_count": 2,
        "selection_intents": accepted["selection_count"],
        "activation_intents": accepted["activation_count"],
        "authorized_effects": accepted["authorized_effects"],
    }))
}

fn mounted_knowledge_graph_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_knowledge_graph(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-knowledge-graph-runtime-fixture');return {selected:root?.dataset.mountedKnowledgeGraphSelected,last_intent:root?.dataset.mountedKnowledgeGraphLastIntent,selection_count:Number(root?.dataset.mountedKnowledgeGraphSelectionCount),activation_count:Number(root?.dataset.mountedKnowledgeGraphActivationCount),authorized_effects:Number(root?.dataset.mountedKnowledgeGraphAuthorizedEffects),active:document.activeElement?.dataset.documentId??'none'}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-knowledge-graph.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-knowledge-graph.facts-invalid".to_string())
}

fn evaluate_mounted_knowledge_graph(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-knowledge-graph.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_knowledge_graph(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_knowledge_graph(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err("mounted-knowledge-graph.marker-timeout".to_string())
}

fn click_mounted_knowledge_graph(
    cdp: &mut Cdp,
    selector: &str,
    double_click: bool,
) -> Result<(), String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-knowledge-graph.selector-invalid".to_string())?;
    let point = evaluate_mounted_knowledge_graph(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-knowledge-graph.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-knowledge-graph.pointer-target-missing".to_string())?;
    let click_counts: &[u8] = if double_click { &[1, 2] } else { &[1] };
    for click_count in click_counts {
        cdp.call(
            "Input.dispatchMouseEvent",
            json!({"type":"mousePressed","x":x,"y":y,"button":"left","clickCount":click_count}),
        )?;
        cdp.call(
            "Input.dispatchMouseEvent",
            json!({"type":"mouseReleased","x":x,"y":y,"button":"left","clickCount":click_count}),
        )?;
    }
    Ok(())
}

fn mounted_tabs_facts(cdp: &mut Cdp) -> Result<Value, String> {
    let result = evaluate_mounted_tabs(
        cdp,
        "JSON.stringify((()=>{const root=document.querySelector('#mounted-tabs-production-path');return {generation:Number(root?.dataset.mountedTabsGeneration),selected:root?.dataset.mountedTabsSelected,focused:root?.dataset.mountedTabsFocused,semantic_hash:root?.dataset.mountedTabsSemanticHash,transitions:root?.dataset.mountedTabsTransitions,active:document.activeElement?.dataset.mountedTabId??'none'}})())",
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-tabs.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-tabs.facts-invalid".to_string())
}

fn evaluate_mounted_tabs(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-tabs.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_tabs(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_tabs(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err("mounted-tabs.marker-timeout".to_string())
}

fn dispatch_mounted_key(
    cdp: &mut Cdp,
    key: &str,
    code: &str,
    virtual_key: u16,
) -> Result<(), String> {
    for event_type in ["keyDown", "keyUp"] {
        cdp.call(
            "Input.dispatchKeyEvent",
            json!({
                "type": event_type,
                "key": key,
                "code": code,
                "windowsVirtualKeyCode": virtual_key,
                "nativeVirtualKeyCode": virtual_key
            }),
        )?;
    }
    Ok(())
}

fn click_mounted_tabs(cdp: &mut Cdp, selector: &str) -> Result<(), String> {
    let selector =
        serde_json::to_string(selector).map_err(|_| "mounted-tabs.selector-invalid".to_string())?;
    let point = evaluate_mounted_tabs(
        cdp,
        &format!(
            "(()=>{{const element=document.querySelector({selector});if(!element)return null;const rect=element.getBoundingClientRect();return {{x:rect.left+rect.width/2,y:rect.top+rect.height/2}}}})()"
        ),
    )?;
    let x = point["x"]
        .as_f64()
        .ok_or_else(|| "mounted-tabs.pointer-target-missing".to_string())?;
    let y = point["y"]
        .as_f64()
        .ok_or_else(|| "mounted-tabs.pointer-target-missing".to_string())?;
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

fn validate_portability_interaction(cdp: &mut Cdp) -> Result<(), String> {
    cdp.call(
        "Runtime.evaluate",
        json!({
            "expression": "document.querySelector('[data-portability-interaction=activate]')?.click()",
            "returnByValue": true
        }),
    )?;
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let result = cdp.call(
            "Runtime.evaluate",
            json!({
                "expression": "document.querySelector('[data-portability-status=true]')?.textContent",
                "returnByValue": true
            }),
        )?;
        if result["result"]["value"].as_str() == Some("activated") {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("fixture.interaction-timeout".to_string());
        }
        thread::sleep(POLL);
    }
}

fn capture_fixtures(
    cdp: &mut Cdp,
    root_node_id: u64,
    manifest: &Value,
    allowlist: &BTreeSet<String>,
    focused_key: &str,
) -> Result<Vec<Value>, String> {
    let mut total_text = 0_usize;
    manifest["fixtures"]
        .as_array()
        .ok_or_else(|| "manifest.fixtures-missing".to_string())?
        .iter()
        .map(|fixture| {
            let fixture_id = fixture["fixture_id"]
                .as_str()
                .ok_or_else(|| "manifest.fixture-id".to_string())?;
            let expected_nodes = fixture["nodes"]
                .as_array()
                .ok_or_else(|| "manifest.nodes-missing".to_string())?;
            let nodes = expected_nodes
                .iter()
                .map(|expected| {
                    let id = expected["id"]
                        .as_str()
                        .ok_or_else(|| "manifest.node-id".to_string())?;
                    let key = format!("{fixture_id}:{id}");
                    let selector = format!(
                        "[data-semantic-key={}]",
                        serde_json::to_string(&key).unwrap_or_default()
                    );
                    let query = cdp.call(
                        "DOM.querySelectorAll",
                        json!({"nodeId": root_node_id, "selector": selector}),
                    )?;
                    let node_ids = query["nodeIds"]
                        .as_array()
                        .ok_or_else(|| format!("correlation.invalid:{key}"))?;
                    if node_ids.len() != 1 {
                        return Err(format!("correlation.non-unique:{key}"));
                    }
                    let node_id = node_ids[0]
                        .as_u64()
                        .filter(|id| *id != 0)
                        .ok_or_else(|| format!("correlation.missing:{key}"))?;
                    let result = cdp.call(
                        "Accessibility.getPartialAXTree",
                        json!({"nodeId": node_id, "fetchRelatives": false}),
                    )?;
                    let observed = normalize_ax_node(
                        &key,
                        expected,
                        expected_nodes,
                        &result,
                        allowlist,
                        &mut total_text,
                    )?;
                    if key == focused_key && observed["properties"]["focused"] != Value::Bool(true)
                    {
                        return Err(format!("accessibility.focus-missing:{key}"));
                    }
                    Ok(observed)
                })
                .collect::<Result<Vec<_>, String>>()?;
            Ok(json!({
                "fixture_id": fixture_id,
                "generation": fixture["generation"],
                "semantic_hash": fixture["semantic_hash"],
                "nodes": nodes,
            }))
        })
        .collect()
}
