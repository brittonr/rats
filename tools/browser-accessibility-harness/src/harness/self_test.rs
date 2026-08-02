fn self_test() -> Result<(), String> {
    let expected = json!({"id":"node", "role":"button", "name":"Allowed", "attributes":{}});
    let expected_nodes = [expected.clone()];
    let allowlist = BTreeSet::from(["Allowed".to_string()]);
    let valid = json!({"nodes":[{"ignored":false,"role":{"value":"button"},"name":{"value":"Allowed"},"backendDOMNodeId":999,"properties":[]}]});
    let mut text = 0;
    let normalized = normalize_ax_node(
        "fixture:node",
        &expected,
        &expected_nodes,
        &valid,
        &allowlist,
        &mut text,
    )?;
    if normalized.to_string().contains("999") {
        return Err("self-test.volatile-id-leaked".to_string());
    }
    if normalize_ax_node(
        "fixture:node",
        &expected,
        &expected_nodes,
        &json!({"nodes":[]}),
        &allowlist,
        &mut 0,
    )
    .is_ok()
    {
        return Err("self-test.missing-tree-failed-open".to_string());
    }
    let missing_role = json!({"nodes":[{"ignored":false,"role":{"value":"group"},"name":{"value":"Allowed"},"properties":[]}]});
    if normalize_ax_node(
        "fixture:node",
        &expected,
        &expected_nodes,
        &missing_role,
        &allowlist,
        &mut 0,
    )
    .is_ok()
    {
        return Err("self-test.missing-role-manufactured".to_string());
    }
    let sensitive = json!({"nodes":[{"ignored":false,"role":{"value":"button"},"name":{"value":"ambient secret"},"properties":[]}]});
    if normalize_ax_node(
        "fixture:node",
        &expected,
        &expected_nodes,
        &sensitive,
        &allowlist,
        &mut 0,
    )
    .is_ok()
    {
        return Err("self-test.privacy-failed-open".to_string());
    }
    let disabled = json!({"id":"node", "role":"button", "name":"Allowed", "attributes":{"aria-disabled":"true"}});
    if normalize_ax_node(
        "fixture:node",
        &disabled,
        &expected_nodes,
        &valid,
        &allowlist,
        &mut 0,
    )
    .is_ok()
    {
        return Err("self-test.missing-state-manufactured".to_string());
    }
    let hidden_expected = json!({"id":"node", "role":"button", "name":"Allowed", "attributes":{"aria-hidden":"true"}});
    let hidden = json!({"nodes":[{"ignored":true,"role":{"value":"none"},"properties":[]}]});
    if normalize_ax_node(
        "fixture:node",
        &hidden_expected,
        &expected_nodes,
        &hidden,
        &allowlist,
        &mut 0,
    )
    .is_err()
    {
        return Err("self-test.hidden-node-rejected".to_string());
    }
    let large_text = "x".repeat(MAX_TEXT_BYTES + 1);
    let large_expected = json!({"id":"node", "role":"button", "name":large_text, "attributes":{}});
    let large_allowlist = BTreeSet::from([large_text.clone()]);
    let large_node = json!({"nodes":[{"ignored":false,"role":{"value":"button"},"name":{"value":large_text},"properties":[]}]});
    if normalize_ax_node(
        "fixture:node",
        &large_expected,
        &expected_nodes,
        &large_node,
        &large_allowlist,
        &mut 0,
    )
    .is_ok()
    {
        return Err("self-test.text-bound-failed-open".to_string());
    }
    let malformed_manifest = json!({
        "schema":"meteorite-browser-accessibility-manifest-v1",
        "fixtures":[{
            "fixture_id":"accessibility.malformed",
            "generation":1,
            "semantic_hash":"a".repeat(64),
            "nodes":[{
                "id":"semantic.node",
                "parent":null,
                "role":"button",
                "name":"Allowed",
                "description":null,
                "attributes":{"aria-controls":"semantic.missing"}
            }]
        }]
    });
    if validate_manifest(&malformed_manifest).is_ok() {
        return Err("self-test.malformed-relationship-accepted".to_string());
    }
    if validate_browser_identity(
        &json!({"product":"Chrome/0", "protocolVersion":PINNED_PROTOCOL_VERSION}),
    )
    .is_ok()
        || validate_browser_identity(
            &json!({"product":PINNED_BROWSER_PRODUCT, "protocolVersion":"0"}),
        )
        .is_ok()
    {
        return Err("self-test.browser-pin-failed-open".to_string());
    }
    let incomplete_matrix = b"fact\tbrowser_observation\tstatus\treason\tnext_action\nrole.button\tAX role button\tuntested\t\t\n";
    if validate_matrix(incomplete_matrix).is_ok() {
        return Err("self-test.matrix-failed-open".to_string());
    }
    Ok(())
}
