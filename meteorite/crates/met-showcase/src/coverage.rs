//! Maintained component inventory for the showcase.
//!
//! Every entry names one component this crate renders in the `Showcase` tree.
//! `tools/check-showcase-components.sh` compares this list with the component
//! exports of the Meteorite crates and fails when a component has no example.

/// Component ids demonstrated by this showcase.
pub const COMPONENT_EXAMPLES: &[&str] = &[
    "accordion",
    "alert",
    "badge",
    "board-view",
    "button",
    "card",
    "checkbox",
    "chrome",
    "command-palette",
    "code-viewer",
    "container",
    "context-menu",
    "data-table-basic",
    "data-table-edit",
    "dependency-graph",
    "date-picker",
    "diff-view",
    "dialog",
    "divider",
    "form-controls",
    "form-field",
    "fact-grid",
    "grid",
    "icon",
    "knowledge-graph",
    "leader-key",
    "log-view",
    "loading-overlay",
    "markdown",
    "mobile",
    "modal",
    "native-select",
    "panel",
    "parameter-input",
    "popover",
    "progress",
    "record-inspector",
    "record-peek",
    "radio-group",
    "ratzilla-embed",
    "searchable-select",
    "select",
    "shortcuts-overlay",
    "sidebar",
    "simple-tabs",
    "slider",
    "spinner-loader",
    "split",
    "status-badge",
    "story-comparison",
    "switch",
    "tabs",
    "text-input",
    "textarea",
    "time-input",
    "toast",
    "tooltip",
    "tree",
    "activity-list",
    "engineering-recipes",
    "navigation-rail",
    "page-header",
    "rich-data-table",
    "rich-icon",
    "workspace-shell",
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::COMPONENT_EXAMPLES;

    #[test]
    fn component_examples_are_unique() {
        let unique = COMPONENT_EXAMPLES.iter().copied().collect::<BTreeSet<_>>();
        assert_eq!(unique.len(), COMPONENT_EXAMPLES.len());
    }

    #[test]
    fn component_examples_cover_the_collection_and_form_gaps() {
        for expected in [
            "accordion",
            "command-palette",
            "data-table-basic",
            "data-table-edit",
            "date-picker",
            "leader-key",
            "loading-overlay",
            "markdown",
            "modal",
            "radio-group",
            "shortcuts-overlay",
            "simple-tabs",
            "status-badge",
            "text-input",
            "textarea",
            "time-input",
            "tree",
        ] {
            assert!(COMPONENT_EXAMPLES.contains(&expected), "{expected} has no example entry");
        }
    }
}
