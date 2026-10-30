use super::super::*;

#[test]
fn tabs_declaration_and_reviewed_inventory_are_complete() {
    let declaration = tabs_contract_declaration();
    let inventory = built_in_headless_inventory();

    assert!(validate_headless_contract(&declaration).is_empty());
    assert!(validate_headless_inventory(&inventory).is_empty());
    let mut tabs_owners = inventory
        .iter()
        .filter(|row| row.component_id == "headless.tabs.v1")
        .map(|row| row.owner.as_str())
        .collect::<Vec<_>>();
    tabs_owners.sort_unstable();
    assert_eq!(tabs_owners, ["iced", "meteorite", "ratcore", "subwayrat"]);
}

#[test]
fn iced_adapter_rows_are_candidates_graded_by_the_evidence_that_exists() {
    // Families whose shared projection carries a semantic snapshot that the Iced
    // projection maps. The rest have named parts only, so their semantics stay partial.
    const SEMANTICS_MAPPED: [&str; 4] = [
        "headless.date-picker.v1",
        "headless.listbox.v1",
        "headless.tabs.v1",
        "headless.tree.v1",
    ];
    let inventory = built_in_headless_inventory();
    let iced = inventory
        .iter()
        .filter(|row| row.owner == "iced")
        .collect::<Vec<_>>();
    let mut families = iced
        .iter()
        .map(|row| row.component_id.as_str())
        .collect::<Vec<_>>();
    families.sort_unstable();
    assert_eq!(
        families,
        [
            "headless.date-picker.v1",
            "headless.dialog.v1",
            "headless.listbox.v1",
            "headless.menu.v1",
            "headless.tabs.v1",
            "headless.time-input.v1",
            "headless.tree.v1"
        ]
    );
    for row in iced {
        assert_eq!(
            row.classification,
            HeadlessComponentClassification::Candidate.as_str(),
            "{}",
            row.component_id
        );
        assert!(
            row.next_action
                .as_deref()
                .is_some_and(|text| !text.trim().is_empty()),
            "a candidate row names its next action: {}",
            row.component_id
        );
        assert_eq!(row.capabilities.len(), 6, "{}", row.component_id);
        for entry in &row.capabilities {
            let subject = format!("{}:{:?}", row.component_id, entry.capability);
            let partial = match entry.capability {
                HeadlessComponentCapability::Focus => true,
                HeadlessComponentCapability::Semantics => {
                    !SEMANTICS_MAPPED.contains(&row.component_id.as_str())
                }
                _ => false,
            };
            if partial {
                assert_eq!(
                    entry.support,
                    HeadlessCapabilitySupport::Partial,
                    "{subject}"
                );
                assert!(entry.reason.is_some(), "{subject}");
                assert!(entry.next_action.is_some(), "{subject}");
            } else {
                assert_eq!(
                    entry.support,
                    HeadlessCapabilitySupport::Direct,
                    "{subject}"
                );
                assert!(entry.evidence.is_some(), "{subject}");
            }
        }
    }
}

#[test]
fn an_iced_row_cannot_be_promoted_to_conforming_while_focus_or_semantics_is_partial() {
    let promoted = |component_id: &str| {
        let mut rows = built_in_headless_inventory();
        rows.iter_mut()
            .find(|row| row.owner == "iced" && row.component_id == component_id)
            .expect("the reviewed inventory has the Iced row")
            .classification = HeadlessComponentClassification::Conforming
            .as_str()
            .to_string();
        validate_headless_inventory(&rows)
    };
    let flagged = |issues: &[HeadlessInventoryIssue], subject: &str| {
        issues.iter().any(|issue| {
            issue.code == HeadlessInventoryIssueCode::ConformanceEvidenceMissing
                && issue.subject == subject
        })
    };

    // Time input has no shared snapshot to map, so both focus and semantics block promotion.
    let issues = promoted("headless.time-input.v1");
    for subject in [
        "headless.time-input.v1:Focus",
        "headless.time-input.v1:Semantics",
    ] {
        assert!(flagged(&issues, subject), "{subject}: {issues:?}");
    }

    // Tabs maps its snapshot, so only focus blocks promotion.
    let issues = promoted("headless.tabs.v1");
    assert!(flagged(&issues, "headless.tabs.v1:Focus"), "{issues:?}");
    assert!(
        !flagged(&issues, "headless.tabs.v1:Semantics"),
        "a mapped semantics cell is direct evidence: {issues:?}"
    );
}

#[test]
fn rejects_framework_leak_missing_ownership_hidden_diagnostics_and_recomputation() {
    let mut declaration = tabs_contract_declaration();
    declaration.ownership = None;
    declaration
        .shared_type_paths
        .push("dioxus::prelude::Element".to_string());
    declaration.adapter_recomputes_semantics = true;
    declaration.diagnostics_exposed = false;
    declaration.evidence.clear();
    declaration
        .facets
        .remove(&HeadlessContractFacet::CallerOwnedSlots);

    let codes = validate_headless_contract(&declaration)
        .into_iter()
        .map(|issue| issue.code)
        .collect::<std::collections::BTreeSet<_>>();
    assert!(codes.contains(&HeadlessContractIssueCode::MissingOwnership));
    assert!(codes.contains(&HeadlessContractIssueCode::FrameworkTypeLeak));
    assert!(codes.contains(&HeadlessContractIssueCode::AdapterRecomputesSemantics));
    assert!(codes.contains(&HeadlessContractIssueCode::DiagnosticsHidden));
    assert!(codes.contains(&HeadlessContractIssueCode::MissingEvidence));
    assert!(codes.contains(&HeadlessContractIssueCode::MissingFacet));
}

#[test]
fn inventory_rejects_duplicate_unknown_and_unsupported_claims_without_evidence() {
    let mut rows = built_in_headless_inventory();
    let duplicate = rows[0].clone();
    rows.push(duplicate);
    rows.push(HeadlessComponentInventoryRow {
        component_id: "headless.unknown.v1".to_string(),
        owner: "renderer".to_string(),
        classification: "complete-ish".to_string(),
        reason: None,
        next_action: None,
        capabilities: Vec::new(),
    });
    rows.push(HeadlessComponentInventoryRow {
        component_id: "headless.unsupported.v1".to_string(),
        owner: "renderer".to_string(),
        classification: HeadlessComponentClassification::RendererOwned
            .as_str()
            .to_string(),
        reason: None,
        next_action: None,
        capabilities: vec![HeadlessCapabilityEntry {
            capability: HeadlessComponentCapability::Keyboard,
            support: HeadlessCapabilitySupport::Unsupported,
            evidence: None,
            reason: None,
            next_action: None,
        }],
    });

    let codes = validate_headless_inventory(&rows)
        .into_iter()
        .map(|issue| issue.code)
        .collect::<std::collections::BTreeSet<_>>();
    assert!(codes.contains(&HeadlessInventoryIssueCode::DuplicateRow));
    assert!(codes.contains(&HeadlessInventoryIssueCode::UnknownClassification));
    assert!(codes.contains(&HeadlessInventoryIssueCode::OwnershipReasonMissing));
    assert!(codes.contains(&HeadlessInventoryIssueCode::CapabilityReasonMissing));
    assert!(codes.contains(&HeadlessInventoryIssueCode::NextActionMissing));
}
