//! The reviewed adapter source tree must pass the thin-adapter rail.

use std::path::{Path, PathBuf};

use ratcore::headless_components::{built_in_adapter_expectations, validate_adapter_source};

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("ratcore lives under the repository root")
        .to_path_buf()
}

#[test]
fn reviewed_adapters_delegate_and_define_no_second_family_behavior() {
    let root = repository_root();
    let expectations = built_in_adapter_expectations();
    assert!(!expectations.is_empty());
    let mut failures = Vec::new();
    for expectation in expectations {
        let path = root.join(expectation.source_path);
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let issues = validate_adapter_source(expectation, expectation.source_path, &source);
        failures.extend(
            issues
                .iter()
                .map(ratcore::headless_components::AdapterRailIssue::render),
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_reviewed_family_has_at_least_one_adapter_expectation() {
    let expectations = built_in_adapter_expectations();
    for family in ratcore::headless_components::CoreTenFamily::all() {
        assert!(
            expectations
                .iter()
                .any(|expectation| expectation.family == family),
            "{} has no reviewed adapter",
            family.label()
        );
    }
}

#[test]
fn every_expectation_requires_delegation_and_names_a_forbidden_recomputation() {
    for expectation in built_in_adapter_expectations() {
        assert!(
            !expectation.delegations.is_empty(),
            "{} has no delegation",
            expectation.source_path
        );
        assert!(
            !expectation.forbidden.is_empty(),
            "{} has no recomputation guard",
            expectation.source_path
        );
    }
}
