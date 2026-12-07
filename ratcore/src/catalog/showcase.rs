use super::*;

#[path = "showcase/data.rs"]
mod data;
const FIXTURE_DIALOG_BASIC: &str = "dialog.basic";
const FIXTURE_CHROME_SHELL: &str = "chrome.shell";
const FIXTURE_KNOWLEDGE_WORKFLOW: &str = "knowledge.workflow";
const FIXTURE_THEME_TOKENS: &str = "theme.tokens";
const FAMILY_DIALOG: &str = "dialog";
const FAMILY_CHROME: &str = "chrome";
const FAMILY_KNOWLEDGE: &str = "knowledge";
const FAMILY_THEME: &str = "theme";
const DOC_DIALOG_BASIC: &str = "docs/generated/components/dialog-basic.md";
const DOC_CHROME_SHELL: &str = "docs/generated/components/chrome-shell.md";
const DOC_KNOWLEDGE_WORKFLOW: &str = "docs/generated/components/knowledge-workflow.md";
const DOC_THEME_TOKENS: &str = "docs/generated/components/theme-tokens.md";
const KNOWLEDGE_STATE_CAPTURE: &str = "capture";
const KNOWLEDGE_LABEL_CAPTURE_BACKLINKS: &str = "Capture and backlinks";
const KNOWLEDGE_DATA_GRAPH: &str = "graph";
const KNOWLEDGE_GRAPH_FACTS: &str = "doc -> other";
const KNOWLEDGE_DATA_AGENDA: &str = "agenda";
const KNOWLEDGE_AGENDA_FACTS: &str = "2026-06-11 Review";
const KNOWLEDGE_DATA_METADATA: &str = "metadata";
const KNOWLEDGE_METADATA_FACTS: &str = "documents=2,tags=1,backlinks=1";
const KNOWLEDGE_DATA_DIAGNOSTICS: &str = "diagnostics";
const KNOWLEDGE_DIAGNOSTIC_FACTS: &str = "valid workspace";
const KNOWLEDGE_CONTROL_SEARCH: &str = "search";
const KNOWLEDGE_CONTROL_SEARCH_LABEL: &str = "Search knowledge graph";
const KNOWLEDGE_CONTROL_CAPTURE: &str = "capture";
const KNOWLEDGE_CONTROL_CAPTURE_LABEL: &str = "Capture to Inbox";

pub use data::{
    built_in_arlan_vault_fixtures, built_in_arlan_vault_parity_rows, built_in_fixture_parity_rows,
    built_in_fixtures, built_in_knowledge_workspace,
};

#[cfg(test)]
#[path = "showcase/tests.rs"]
mod tests;
