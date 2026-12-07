//! Deterministic tab metadata and routing for the showcase shell.

const WIDGETS_FOCUSABLE_COUNT: usize = 4;
const INPUTS_FOCUSABLE_COUNT: usize = 2;
const TABLE_FOCUSABLE_COUNT: usize = 1;
const SPREADSHEET_FOCUSABLE_COUNT: usize = 1;
const MARKDOWN_FOCUSABLE_COUNT: usize = 0;
const EDITOR_FOCUSABLE_COUNT: usize = 1;
const DIALOGS_FOCUSABLE_COUNT: usize = 3;
const TREE_FOCUSABLE_COUNT: usize = 1;
const TILER_FOCUSABLE_COUNT: usize = 0;
const OUTLINE_FOCUSABLE_COUNT: usize = 1;
const AGENDA_FOCUSABLE_COUNT: usize = 1;
const DATE_PICKER_FOCUSABLE_COUNT: usize = 2;
const MISC_FOCUSABLE_COUNT: usize = 0;
const EXTRAS_FOCUSABLE_COUNT: usize = 0;
const PARITY_FOCUSABLE_COUNT: usize = 0;
const TERMINAL_IDE_FOCUSABLE_COUNT: usize = 5;
const CHROME_FOCUSABLE_COUNT: usize = 0;
const LAST_TAB_OFFSET: usize = 1;
const TERMINAL_IDE_TAB_OFFSET_FROM_END: usize = 2;
const PARITY_TAB_OFFSET_FROM_END: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowcaseTab {
    Widgets,
    Inputs,
    Table,
    Spreadsheet,
    Markdown,
    Editor,
    Dialogs,
    Tree,
    Tiler,
    Outline,
    Agenda,
    DatePick,
    Misc,
    Extras,
    #[cfg(feature = "typst")]
    Typst,
    Overlays,
    Parity,
    TerminalIde,
    Chrome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabKeyRoute {
    Widgets,
    Inputs,
    Table,
    Spreadsheet,
    Editor,
    Dialogs,
    Tree,
    Tiler,
    Outline,
    Agenda,
    DatePicker,
    TerminalIde,
    Noop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportDiagnostic {
    UnknownTab,
    NoExportContributor,
}

pub const TAB_REGISTRY: &[ShowcaseTab] = &[
    ShowcaseTab::Widgets,
    ShowcaseTab::Inputs,
    ShowcaseTab::Table,
    ShowcaseTab::Spreadsheet,
    ShowcaseTab::Markdown,
    ShowcaseTab::Editor,
    ShowcaseTab::Dialogs,
    ShowcaseTab::Tree,
    ShowcaseTab::Tiler,
    ShowcaseTab::Outline,
    ShowcaseTab::Agenda,
    ShowcaseTab::DatePick,
    ShowcaseTab::Misc,
    ShowcaseTab::Extras,
    #[cfg(feature = "typst")]
    ShowcaseTab::Typst,
    ShowcaseTab::Overlays,
    ShowcaseTab::Parity,
    ShowcaseTab::TerminalIde,
    ShowcaseTab::Chrome,
];

pub const WIDGETS_TAB_INDEX: usize = 0;
pub const CHROME_TAB_INDEX: usize = TAB_REGISTRY.len() - LAST_TAB_OFFSET;
pub const TERMINAL_IDE_TAB_INDEX: usize = TAB_REGISTRY.len() - TERMINAL_IDE_TAB_OFFSET_FROM_END;
pub const PARITY_TAB_INDEX: usize = TAB_REGISTRY.len() - PARITY_TAB_OFFSET_FROM_END;
pub const OVERLAYS_TAB_INDEX: usize = PARITY_TAB_INDEX - 1;
#[cfg(feature = "typst")]
pub const TYPST_TAB_INDEX: usize = PARITY_TAB_INDEX - 2;
#[cfg(feature = "typst")]
pub const EXTRAS_TAB_INDEX: usize = PARITY_TAB_INDEX - 3;
#[cfg(not(feature = "typst"))]
pub const EXTRAS_TAB_INDEX: usize = PARITY_TAB_INDEX - 2;

impl ShowcaseTab {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Widgets => "Widgets",
            Self::Inputs => "Inputs",
            Self::Table => "Table",
            Self::Spreadsheet => "Spreadsheet",
            Self::Markdown => "Markdown",
            Self::Editor => "Editor",
            Self::Dialogs => "Dialogs",
            Self::Tree => "Tree",
            Self::Tiler => "Tiler",
            Self::Outline => "Outline",
            Self::Agenda => "Agenda",
            Self::DatePick => "DatePick",
            Self::Misc => "Misc",
            Self::Extras => "Extras",
            #[cfg(feature = "typst")]
            Self::Typst => "Typst",
            Self::Overlays => "Overlays",
            Self::Parity => "Parity",
            Self::TerminalIde => "Terminal IDE",
            Self::Chrome => "Chrome",
        }
    }

    pub const fn focusable_count(self) -> usize {
        match self {
            Self::Widgets => WIDGETS_FOCUSABLE_COUNT,
            Self::Inputs => INPUTS_FOCUSABLE_COUNT,
            Self::Table => TABLE_FOCUSABLE_COUNT,
            Self::Spreadsheet => SPREADSHEET_FOCUSABLE_COUNT,
            Self::Markdown => MARKDOWN_FOCUSABLE_COUNT,
            Self::Editor => EDITOR_FOCUSABLE_COUNT,
            Self::Dialogs => DIALOGS_FOCUSABLE_COUNT,
            Self::Tree => TREE_FOCUSABLE_COUNT,
            Self::Tiler => TILER_FOCUSABLE_COUNT,
            Self::Outline => OUTLINE_FOCUSABLE_COUNT,
            Self::Agenda => AGENDA_FOCUSABLE_COUNT,
            Self::DatePick => DATE_PICKER_FOCUSABLE_COUNT,
            Self::Misc => MISC_FOCUSABLE_COUNT,
            Self::Extras => EXTRAS_FOCUSABLE_COUNT,
            #[cfg(feature = "typst")]
            Self::Typst => EXTRAS_FOCUSABLE_COUNT,
            Self::Overlays => EXTRAS_FOCUSABLE_COUNT,
            Self::Parity => PARITY_FOCUSABLE_COUNT,
            Self::TerminalIde => TERMINAL_IDE_FOCUSABLE_COUNT,
            Self::Chrome => CHROME_FOCUSABLE_COUNT,
        }
    }

    pub const fn key_route(self) -> TabKeyRoute {
        match self {
            Self::Widgets => TabKeyRoute::Widgets,
            Self::Inputs => TabKeyRoute::Inputs,
            Self::Table => TabKeyRoute::Table,
            Self::Spreadsheet => TabKeyRoute::Spreadsheet,
            Self::Editor => TabKeyRoute::Editor,
            Self::Dialogs => TabKeyRoute::Dialogs,
            Self::Tree => TabKeyRoute::Tree,
            Self::Tiler => TabKeyRoute::Tiler,
            Self::Outline => TabKeyRoute::Outline,
            Self::Agenda => TabKeyRoute::Agenda,
            Self::DatePick => TabKeyRoute::DatePicker,
            Self::TerminalIde => TabKeyRoute::TerminalIde,
            Self::Extras | Self::Overlays => TabKeyRoute::Noop,
            #[cfg(feature = "typst")]
            Self::Typst => TabKeyRoute::Noop,
            Self::Markdown | Self::Misc | Self::Parity | Self::Chrome => TabKeyRoute::Noop,
        }
    }

    pub const fn contributes_export(self) -> bool {
        matches!(self, Self::Parity | Self::TerminalIde | Self::Chrome)
    }
}

pub fn tab_labels() -> Vec<&'static str> {
    TAB_REGISTRY.iter().map(|tab| tab.label()).collect()
}

pub fn tab_at(index: usize) -> Option<ShowcaseTab> {
    TAB_REGISTRY.get(index).copied()
}

pub fn valid_tab_index(index: usize) -> Option<usize> {
    tab_at(index).map(|_| index)
}

pub fn focusable_count(index: usize) -> usize {
    tab_at(index)
        .map(ShowcaseTab::focusable_count)
        .unwrap_or_default()
}

pub fn key_route_for_index(index: usize) -> TabKeyRoute {
    tab_at(index)
        .map(ShowcaseTab::key_route)
        .unwrap_or(TabKeyRoute::Noop)
}

pub fn export_diagnostic(index: usize) -> Option<ExportDiagnostic> {
    let tab = match tab_at(index) {
        Some(tab) => tab,
        None => return Some(ExportDiagnostic::UnknownTab),
    };

    if tab.contributes_export() {
        None
    } else {
        Some(ExportDiagnostic::NoExportContributor)
    }
}

pub fn export_contributors() -> Vec<ShowcaseTab> {
    TAB_REGISTRY
        .iter()
        .copied()
        .filter(|tab| tab.contributes_export())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNKNOWN_TAB_INDEX: usize = usize::MAX;
    #[cfg(not(feature = "typst"))]
    const EXPECTED_TAB_COUNT: usize = 18;
    #[cfg(feature = "typst")]
    const EXPECTED_TAB_COUNT: usize = 19;
    const EXPECTED_EXPORT_CONTRIBUTOR_COUNT: usize = 3;

    #[test]
    fn tab_labels_preserve_order() {
        let labels = tab_labels();

        assert_eq!(labels.len(), EXPECTED_TAB_COUNT);
        assert_eq!(labels.first(), Some(&"Widgets"));
        assert_eq!(labels.get(EXTRAS_TAB_INDEX), Some(&"Extras"));
        assert_eq!(labels.get(OVERLAYS_TAB_INDEX), Some(&"Overlays"));
        assert_eq!(labels.get(PARITY_TAB_INDEX), Some(&"Parity"));
        assert_eq!(labels.get(TERMINAL_IDE_TAB_INDEX), Some(&"Terminal IDE"));
        assert_eq!(labels.get(CHROME_TAB_INDEX), Some(&"Chrome"));
    }

    #[test]
    fn focusable_counts_are_deterministic() {
        assert_eq!(focusable_count(CHROME_TAB_INDEX), CHROME_FOCUSABLE_COUNT);
        assert_eq!(
            focusable_count(TERMINAL_IDE_TAB_INDEX),
            TERMINAL_IDE_FOCUSABLE_COUNT
        );
        assert_eq!(focusable_count(UNKNOWN_TAB_INDEX), 0);
    }

    #[test]
    fn key_routes_known_tabs() {
        assert_eq!(key_route_for_index(WIDGETS_TAB_INDEX), TabKeyRoute::Widgets);
        assert_eq!(
            key_route_for_index(TERMINAL_IDE_TAB_INDEX),
            TabKeyRoute::TerminalIde
        );
        assert_eq!(key_route_for_index(CHROME_TAB_INDEX), TabKeyRoute::Noop);
        assert_eq!(key_route_for_index(EXTRAS_TAB_INDEX), TabKeyRoute::Noop);
        assert_eq!(key_route_for_index(OVERLAYS_TAB_INDEX), TabKeyRoute::Noop);
    }

    #[test]
    fn invalid_tab_routes_fail_safely() {
        assert_eq!(valid_tab_index(UNKNOWN_TAB_INDEX), None);
        assert_eq!(key_route_for_index(UNKNOWN_TAB_INDEX), TabKeyRoute::Noop);
        assert_eq!(
            export_diagnostic(UNKNOWN_TAB_INDEX),
            Some(ExportDiagnostic::UnknownTab)
        );
    }

    #[test]
    fn non_export_tabs_report_missing_contributor() {
        assert_eq!(
            export_diagnostic(WIDGETS_TAB_INDEX),
            Some(ExportDiagnostic::NoExportContributor)
        );
    }

    #[test]
    fn export_contributors_are_stable() {
        let contributors = export_contributors();

        assert_eq!(contributors.len(), EXPECTED_EXPORT_CONTRIBUTOR_COUNT);
        assert_eq!(
            contributors,
            vec![
                ShowcaseTab::Parity,
                ShowcaseTab::TerminalIde,
                ShowcaseTab::Chrome
            ]
        );
    }

    #[cfg(feature = "typst")]
    #[test]
    fn typst_tab_is_registered_between_extras_and_overlays() {
        assert_eq!(tab_labels().len(), EXPECTED_TAB_COUNT);
        assert_eq!(tab_labels()[TYPST_TAB_INDEX], "Typst");
        assert_eq!(EXTRAS_TAB_INDEX + 1, TYPST_TAB_INDEX);
        assert_eq!(TYPST_TAB_INDEX + 1, OVERLAYS_TAB_INDEX);
        assert_eq!(key_route_for_index(TYPST_TAB_INDEX), TabKeyRoute::Noop);
        assert_eq!(focusable_count(TYPST_TAB_INDEX), 0);
        assert_eq!(
            export_contributors().len(),
            EXPECTED_EXPORT_CONTRIBUTOR_COUNT
        );
    }
}
