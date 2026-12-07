//! Crate-boundary and hygiene tests.

use crate::model::AppModel;

/// The model crate is renderer-free: only `ratcore` may appear as a dependency.
#[test]
fn model_manifest_declares_only_ratcore() {
    let manifest = include_str!("../Cargo.toml");
    let dependency_section = manifest
        .split("[dependencies]")
        .nth(1)
        .expect("manifest has a dependency section")
        .split('[')
        .next()
        .expect("dependency section body");
    let names = dependency_section
        .lines()
        .filter_map(|line| line.split('=').next())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>();
    assert_eq!(names, vec!["ratcore"], "crate dependencies: {names:?}");
    for forbidden in [
        "ratatui",
        "crossterm",
        "dioxus",
        "iced",
        "serde",
        "tokio",
        "reqwest",
        "wasm-bindgen",
        "met-core",
        "rat-widgets",
    ] {
        assert!(
            !manifest.contains(&format!("{forbidden} ")),
            "rats-workbench must not depend on {forbidden}"
        );
    }
}

#[test]
fn projections_are_read_only_and_repeatable() {
    let model = AppModel::new();
    let first = model.view();
    let second = model.view();
    assert_eq!(first, second);
    assert_eq!(model.revision(), 0);
}
