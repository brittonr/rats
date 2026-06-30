//! Deterministic Typst export registry for showcase evidence.

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Registry {
    contributors: Vec<crate::tab_shell::ShowcaseTab>,
}

impl Registry {
    pub(crate) fn from_tabs() -> Self {
        let contributors = crate::tab_shell::export_contributors();
        debug_assert!(!contributors.is_empty());
        debug_assert!(contributors.iter().all(|tab| tab.contributes_export()));
        Self { contributors }
    }

    pub(crate) fn contributors(&self) -> &[crate::tab_shell::ShowcaseTab] {
        &self.contributors
    }

    pub(crate) fn diagnostic_for(
        &self,
        index: usize,
    ) -> Option<crate::tab_shell::ExportDiagnostic> {
        crate::tab_shell::export_diagnostic(index)
    }

    pub(crate) fn assert_default_routes(&self) {
        debug_assert_eq!(
            self.diagnostic_for(crate::tab_shell::PARITY_TAB_INDEX),
            None
        );
        debug_assert_eq!(
            self.diagnostic_for(crate::tab_shell::WIDGETS_TAB_INDEX),
            Some(crate::tab_shell::ExportDiagnostic::NoExportContributor)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED_CONTRIBUTORS: usize = 3;
    const UNKNOWN_TAB_INDEX: usize = usize::MAX;

    #[test]
    fn registry_preserves_contributor_order() {
        let registry = Registry::from_tabs();

        assert_eq!(registry.contributors().len(), EXPECTED_CONTRIBUTORS);
        assert_eq!(
            registry.contributors(),
            &[
                crate::tab_shell::ShowcaseTab::Parity,
                crate::tab_shell::ShowcaseTab::TerminalIde,
                crate::tab_shell::ShowcaseTab::Chrome,
            ]
        );
    }

    #[test]
    fn registry_reports_missing_and_unknown_tabs() {
        let registry = Registry::from_tabs();

        assert_eq!(
            registry.diagnostic_for(crate::tab_shell::WIDGETS_TAB_INDEX),
            Some(crate::tab_shell::ExportDiagnostic::NoExportContributor)
        );
        assert_eq!(
            registry.diagnostic_for(UNKNOWN_TAB_INDEX),
            Some(crate::tab_shell::ExportDiagnostic::UnknownTab)
        );
    }
}
