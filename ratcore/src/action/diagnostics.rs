use super::ActionId;

/// Stable issue code for registry validation diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionRegistryIssueCode {
    /// An action ID is empty after trimming whitespace.
    EmptyId,
    /// An action ID has leading or trailing whitespace, so it is not a stable identity.
    MalformedId,
    /// An action label is empty after trimming whitespace.
    EmptyLabel,
    /// An action category is empty after trimming whitespace.
    EmptyCategory,
    /// An action source name is empty after trimming whitespace.
    EmptySource,
    /// More than one descriptor declared the same action ID.
    DuplicateId,
}

/// Deterministic registry validation diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRegistryIssue {
    /// Stable issue code.
    pub code: ActionRegistryIssueCode,
    /// Affected descriptor IDs when known.
    pub action_ids: Vec<ActionId>,
    /// Affected field when the issue is field-local.
    pub field: Option<String>,
    /// Human-readable diagnostic.
    pub message: String,
}

impl ActionRegistryIssue {
    pub(super) fn field_issue(
        code: ActionRegistryIssueCode,
        action_id: ActionId,
        field: &str,
        message: &str,
    ) -> Self {
        Self {
            code,
            action_ids: vec![action_id],
            field: Some(field.to_string()),
            message: message.to_string(),
        }
    }
}
