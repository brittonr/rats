fn wait_for_readiness(cdp: &mut Cdp) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        let result = cdp.call(
            "Runtime.evaluate",
            json!({
                "expression": "document.getElementById('browser-accessibility-runtime-fixture')?.dataset.accessibilityReady === 'true'",
                "returnByValue": true
            }),
        )?;
        if result["result"]["value"].as_bool() == Some(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err("fixture.readiness-timeout".to_string())
}

fn validate_failure_shell(cdp: &mut Cdp) -> Result<String, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({
            "expression": "JSON.stringify({rejected:document.getElementById('browser-accessibility-runtime-fixture').dataset.rejectedNodeCount,rejected_issues:document.getElementById('browser-accessibility-runtime-fixture').dataset.rejectedIssueCount,rejected_codes:document.getElementById('browser-accessibility-runtime-fixture').dataset.rejectedIssueCodes,effects:document.getElementById('browser-accessibility-runtime-fixture').dataset.authorizedEffects})",
            "returnByValue": true
        }),
    )?;
    let text = result["result"]["value"]
        .as_str()
        .ok_or_else(|| "fixture.failure-shell-missing".to_string())?;
    let facts: Value =
        serde_json::from_str(text).map_err(|_| "fixture.failure-shell-invalid".to_string())?;
    let issue_count = facts["rejected_issues"]
        .as_str()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or_default();
    let issue_codes = facts["rejected_codes"]
        .as_str()
        .filter(|codes| !codes.is_empty())
        .ok_or_else(|| "fixture.rejection-diagnostic-missing".to_string())?;
    if facts["rejected"] != "0" || issue_count == 0 || facts["effects"] != "0" {
        return Err("fixture.rejected-snapshot-or-action-leak".to_string());
    }
    Ok(issue_codes.to_string())
}

fn validate_fixture_metadata(cdp: &mut Cdp, manifest: &Value) -> Result<(), String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({
            "expression": "JSON.stringify(Array.from(document.querySelectorAll('section[data-fixture-id]')).map(section=>({fixture_id:section.dataset.fixtureId,generation:Number(section.dataset.semanticGeneration),semantic_hash:section.dataset.semanticHash})))",
            "returnByValue": true
        }),
    )?;
    let text = result["result"]["value"]
        .as_str()
        .ok_or_else(|| "fixture.metadata-missing".to_string())?;
    let actual: Value =
        serde_json::from_str(text).map_err(|_| "fixture.metadata-invalid".to_string())?;
    let expected = manifest["fixtures"]
        .as_array()
        .ok_or_else(|| "manifest.fixtures-missing".to_string())?
        .iter()
        .map(|fixture| {
            json!({
                "fixture_id": fixture["fixture_id"],
                "generation": fixture["generation"],
                "semantic_hash": fixture["semantic_hash"],
            })
        })
        .collect::<Vec<_>>();
    if actual != Value::Array(expected) {
        return Err("fixture.semantic-identity-stale".to_string());
    }
    Ok(())
}

fn focus_first_linked_node(cdp: &mut Cdp, manifest: &Value) -> Result<String, String> {
    let key = manifest["fixtures"]
        .as_array()
        .and_then(|fixtures| {
            fixtures.iter().find_map(|fixture| {
                fixture["nodes"].as_array()?.iter().find_map(|node| {
                    if node["focus_linked"].as_bool() != Some(true)
                        || node["attributes"]["aria-disabled"] == "true"
                    {
                        return None;
                    }
                    Some(format!(
                        "{}:{}",
                        fixture["fixture_id"].as_str()?,
                        node["id"].as_str()?
                    ))
                })
            })
        })
        .ok_or_else(|| "fixture.focus-target-missing".to_string())?;
    let selector = format!(
        "[data-semantic-key={}]",
        serde_json::to_string(&key).map_err(|_| "fixture.focus-key-invalid".to_string())?
    );
    let expression = format!(
        "document.querySelector({})?.focus()",
        serde_json::to_string(&selector).map_err(|_| "fixture.focus-key-invalid".to_string())?
    );
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result.get("exceptionDetails").is_some() {
        return Err("fixture.focus-operation-failed".to_string());
    }
    Ok(key)
}
