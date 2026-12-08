//! Maintained component inventory for the showcase.
//!
//! Every entry names one component this crate renders in the `Showcase` tree.
//! `cargo xtask check showcase-coverage` compares this list with the component
//! exports of the Meteorite crates and fails when a component has no example.

/// Component ids demonstrated by this showcase.
pub const COMPONENT_EXAMPLES: &[&str] = &[
    "accordion",
    "alert",
    "badge",
    "board-view",
    "button",
    "card",
    "catalog-leader",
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
    "motion-twos",
    "native-select",
    "panel",
    "parameter-input",
    "popover",
    "progress",
    "record-inspector",
    "record-peek",
    "render-progress",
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
    "splat-canvas",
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

/// Normalizes a section title into the stable anchor suffix used by
/// `SectionDivider`.
pub(crate) fn section_slug(title: &str) -> String {
    let mut slug = String::with_capacity(title.len());
    let mut last_was_separator = true;
    for character in title.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
            last_was_separator = false;
        } else if !last_was_separator && !slug.is_empty() {
            slug.push('-');
            last_was_separator = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

/// Section titles rendered by the main gallery. Every anchor in
/// [`GALLERY_SECTION_BY_COMPONENT`] must resolve to one of these.
#[cfg(test)]
pub(crate) const GALLERY_SECTION_TITLES: &[&str] = &[
    "Buttons",
    "Badges",
    "Alerts",
    "Cards",
    "Desktop Chrome",
    "Panels",
    "Icons",
    "Form Controls",
    "Form Field",
    "Parameter Input",
    "Checkbox & Switch",
    "Slider",
    "Select",
    "Searchable Select",
    "Progress",
    "Tabs",
    "Spinner & Loader",
    "Tooltip",
    "Dialog",
    "Popover",
    "Context Menu",
    "Toast",
    "Divider",
    "Knowledge Workflow",
    "Workspace Shell",
    "Mobile UI Primitives",
    "Accordion, Date & Time, Markdown, Palette",
    "Data Tables & Tree",
    "Form & Status Primitives",
    "Modal, Shortcuts & Leader Key",
    "Layout Primitives",
    "Animation Parity",
    "Embedded Ratzilla Surface",
    "Motion (On Twos)",
    "Rich Icons and Status",
    "Splat Canvas",
    "Engineering Recipes",
    "Rich Display Table",
    "Code Viewer",
    "Supplied Diff",
    "Bounded Log",
    "Dependency Graph",
    "Board Selection and Move Requests",
    "Facts, Records and Activity",
    "Record Peek",
    "Navigation Rail and Page Header",
    "Story Comparison",
    "Tiled Render Progress",
    "Fixture Parity",
    "Edge States",
];

/// Component example id to the section anchor that demonstrates it in the
/// full gallery. `cargo xtask check showcase-coverage` proves the example
/// exists; this table routes the reader to it.
pub(crate) const GALLERY_SECTION_BY_COMPONENT: &[(&str, &str)] = &[
    ("accordion", "accordion-date-time-markdown-palette"),
    ("alert", "alerts"),
    ("badge", "badges"),
    ("board-view", "board-selection-and-move-requests"),
    ("button", "buttons"),
    ("card", "cards"),
    ("catalog-leader", "modal-shortcuts-leader-key"),
    ("checkbox", "checkbox-switch"),
    ("chrome", "desktop-chrome"),
    ("command-palette", "accordion-date-time-markdown-palette"),
    ("code-viewer", "code-viewer"),
    ("container", "layout-primitives"),
    ("context-menu", "context-menu"),
    ("data-table-basic", "data-tables-tree"),
    ("data-table-edit", "data-tables-tree"),
    ("dependency-graph", "dependency-graph"),
    ("date-picker", "accordion-date-time-markdown-palette"),
    ("diff-view", "supplied-diff"),
    ("dialog", "dialog"),
    ("divider", "divider"),
    ("form-controls", "form-controls"),
    ("form-field", "form-field"),
    ("fact-grid", "facts-records-and-activity"),
    ("grid", "layout-primitives"),
    ("icon", "icons"),
    ("knowledge-graph", "knowledge-workflow"),
    ("leader-key", "modal-shortcuts-leader-key"),
    ("log-view", "bounded-log"),
    ("loading-overlay", "form-status-primitives"),
    ("markdown", "accordion-date-time-markdown-palette"),
    ("mobile", "mobile-ui-primitives"),
    ("modal", "modal-shortcuts-leader-key"),
    ("motion-twos", "motion-on-twos"),
    ("native-select", "form-controls"),
    ("panel", "panels"),
    ("parameter-input", "parameter-input"),
    ("popover", "popover"),
    ("progress", "progress"),
    ("record-inspector", "facts-records-and-activity"),
    ("record-peek", "record-peek"),
    ("render-progress", "tiled-render-progress"),
    ("radio-group", "form-status-primitives"),
    ("ratzilla-embed", "embedded-ratzilla-surface"),
    ("searchable-select", "searchable-select"),
    ("select", "select"),
    ("shortcuts-overlay", "modal-shortcuts-leader-key"),
    ("sidebar", "layout-primitives"),
    ("splat-canvas", "splat-canvas"),
    ("simple-tabs", "form-status-primitives"),
    ("slider", "slider"),
    ("spinner-loader", "spinner-loader"),
    ("split", "layout-primitives"),
    ("status-badge", "form-status-primitives"),
    ("story-comparison", "story-comparison"),
    ("switch", "checkbox-switch"),
    ("tabs", "tabs"),
    ("text-input", "form-controls"),
    ("textarea", "form-controls"),
    ("time-input", "accordion-date-time-markdown-palette"),
    ("toast", "toast"),
    ("tooltip", "tooltip"),
    ("tree", "data-tables-tree"),
    ("activity-list", "facts-records-and-activity"),
    ("engineering-recipes", "engineering-recipes"),
    ("navigation-rail", "navigation-rail-and-page-header"),
    ("page-header", "navigation-rail-and-page-header"),
    ("rich-data-table", "rich-display-table"),
    ("rich-icon", "rich-icons-and-status"),
    ("workspace-shell", "workspace-shell"),
];

pub(crate) fn gallery_section_for(component: &str) -> Option<&'static str> {
    GALLERY_SECTION_BY_COMPONENT
        .iter()
        .find(|(id, _)| *id == component)
        .map(|(_, section)| *section)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{
        COMPONENT_EXAMPLES, GALLERY_SECTION_BY_COMPONENT, GALLERY_SECTION_TITLES, gallery_section_for,
        section_slug,
    };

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

    #[test]
    fn every_component_example_has_a_gallery_section() {
        for component in COMPONENT_EXAMPLES {
            assert!(
                gallery_section_for(component).is_some(),
                "{component} has no gallery section anchor"
            );
        }
        assert_eq!(GALLERY_SECTION_BY_COMPONENT.len(), COMPONENT_EXAMPLES.len());
    }

    #[test]
    fn gallery_section_anchors_are_derived_from_rendered_titles() {
        let slugs = GALLERY_SECTION_TITLES
            .iter()
            .map(|title| section_slug(title))
            .collect::<BTreeSet<_>>();
        for (component, anchor) in GALLERY_SECTION_BY_COMPONENT {
            assert!(slugs.contains(*anchor), "{component} points at unknown anchor {anchor}");
        }
        let showcase_source = include_str!("lib.rs");
        for title in GALLERY_SECTION_TITLES {
            assert!(
                showcase_source.contains(&format!("title: \"{title}\"")),
                "gallery title {title} is not rendered by the showcase"
            );
        }
    }
}
