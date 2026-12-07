use super::*;

/// Builds a deterministic action registry snapshot.
#[must_use]
pub fn build_registry(actions: Vec<ActionDescriptor>) -> ActionRegistryBuild {
    let action_count = actions.len();
    let duplicate_ids = duplicate_ids(&actions);
    let mut issues = Vec::with_capacity(action_count);
    let mut valid_actions = Vec::with_capacity(action_count);

    for action in actions {
        let mut action_issues = validate_descriptor(&action);
        if duplicate_ids.contains(&action.id) {
            action_issues.push(ActionRegistryIssue::field_issue(
                ActionRegistryIssueCode::DuplicateId,
                action.id.clone(),
                FIELD_ID,
                "duplicate action id",
            ));
        }
        if action_issues.is_empty() {
            valid_actions.push(action);
        } else {
            issues.extend(action_issues);
        }
    }

    valid_actions.sort_by(|left, right| {
        left.category
            .cmp(&right.category)
            .then_with(|| left.label.cmp(&right.label))
            .then_with(|| left.id.cmp(&right.id))
    });

    issues.sort_by(|left, right| {
        left.code
            .cmp(&right.code)
            .then_with(|| left.action_ids.cmp(&right.action_ids))
            .then_with(|| left.field.cmp(&right.field))
            .then_with(|| left.message.cmp(&right.message))
    });

    ActionRegistryBuild {
        snapshot: ActionRegistrySnapshot {
            actions: valid_actions,
            blocked_reasons: std::collections::BTreeMap::new(),
        },
        issues,
    }
}

fn duplicate_ids(actions: &[ActionDescriptor]) -> std::collections::BTreeSet<ActionId> {
    let mut seen = std::collections::BTreeSet::new();
    let mut duplicates = std::collections::BTreeSet::new();
    for action in actions {
        let id = action.id.clone();
        if id.as_str().trim().is_empty() {
            continue;
        }
        if !seen.insert(id.clone()) {
            duplicates.insert(id);
        }
    }
    duplicates
}

fn validate_descriptor(action: &ActionDescriptor) -> Vec<ActionRegistryIssue> {
    let mut issues = Vec::new();
    push_if_empty(
        &mut issues,
        action.id.as_str().trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptyId,
            action.id.clone(),
            FIELD_ID,
            "action id must not be empty",
        ),
    );
    let id = action.id.as_str();
    if id.trim() != id && !id.trim().is_empty() {
        issues.push(ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::MalformedId,
            action.id.clone(),
            FIELD_ID,
            "action id must not have leading or trailing whitespace",
        ));
    }
    push_if_empty(
        &mut issues,
        action.label.trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptyLabel,
            action.id.clone(),
            FIELD_LABEL,
            "action label must not be empty",
        ),
    );
    push_if_empty(
        &mut issues,
        action.category.trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptyCategory,
            action.id.clone(),
            FIELD_CATEGORY,
            "action category must not be empty",
        ),
    );
    push_if_empty(
        &mut issues,
        action.source.name.trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptySource,
            action.id.clone(),
            FIELD_SOURCE,
            "action source must not be empty",
        ),
    );
    issues
}

fn push_if_empty(
    issues: &mut impl Extend<ActionRegistryIssue>,
    value: &str,
    issue: ActionRegistryIssue,
) {
    if value.is_empty() {
        issues.extend(std::iter::once(issue));
    }
}
