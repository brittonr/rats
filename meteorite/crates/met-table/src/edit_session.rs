//! Pure table edit-session state and transitions.
//!
//! The caller owns accepted rows. This module stores a bounded draft and
//! returns commit proposals. It does not execute callbacks or mutate rows.

use std::collections::HashSet;

// r[impl table_edit_session.identity]
// r[impl table_edit_session.model]
// r[impl table_edit_session.reducer]
// r[impl table_edit_session.promotion]

/// Maximum number of rows in one edit snapshot.
pub const MAX_TABLE_EDIT_ROWS: usize = 4_096;
/// Maximum number of columns in one edit snapshot.
pub const MAX_TABLE_EDIT_COLUMNS: usize = 256;
/// Maximum size of one cell value or draft, in UTF-8 bytes.
pub const MAX_TABLE_EDIT_TEXT_BYTES: usize = 16 * 1_024;
const MAX_TARGET_ID_BYTES: usize = 256;

/// Generation of the caller-supplied table snapshot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableGeneration(u64);

impl TableGeneration {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

macro_rules! target_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, TableSnapshotError> {
                let value = value.into();
                if value.is_empty() {
                    return Err(TableSnapshotError::EmptyIdentity);
                }
                if value.len() > MAX_TARGET_ID_BYTES {
                    return Err(TableSnapshotError::IdentityTooLong);
                }
                Ok(Self(value))
            }

            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

target_id!(TableRowId);
target_id!(TableColumnId);

/// Identity guarantees supplied by a table adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableIdentityKind {
    /// Identities belong to the caller and survive reorder or replacement.
    Stable,
    /// Identities come from current vector positions and expire on replacement.
    PositionalCompatibility,
}

/// One column in a table edit snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumnSnapshot {
    pub id: TableColumnId,
    pub is_editable: bool,
}

/// One row and its accepted cell values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRowSnapshot {
    pub id: TableRowId,
    pub values: Vec<String>,
}

/// Errors that reject a complete snapshot before it becomes accepted state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableSnapshotError {
    EmptyIdentity,
    IdentityTooLong,
    DuplicateRow(TableRowId),
    DuplicateColumn(TableColumnId),
    TooManyRows,
    TooManyColumns,
    RowWidthMismatch { expected: usize, actual: usize },
    CellTextTooLong,
    ColumnEditabilityMismatch,
    RowIdentityCountMismatch,
}

/// Atomic table facts used to validate edit targets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableEditSnapshot {
    generation: TableGeneration,
    identity_kind: TableIdentityKind,
    columns: Vec<TableColumnSnapshot>,
    rows: Vec<TableRowSnapshot>,
}

impl TableEditSnapshot {
    /// Creates a validated snapshot with caller-owned stable identities.
    pub fn stable(
        generation: TableGeneration,
        columns: Vec<TableColumnSnapshot>,
        rows: Vec<TableRowSnapshot>,
    ) -> Result<Self, TableSnapshotError> {
        Self::new(generation, TableIdentityKind::Stable, columns, rows)
    }

    /// Creates a weaker snapshot for the legacy vector API.
    ///
    /// The generated row and column identities are valid for this generation
    /// only. A later generation cancels an active edit.
    pub fn positional_compatibility(
        generation: TableGeneration,
        column_keys: &[String],
        column_editability: &[bool],
        rows: &[Vec<String>],
    ) -> Result<Self, TableSnapshotError> {
        if column_keys.len() != column_editability.len() {
            return Err(TableSnapshotError::ColumnEditabilityMismatch);
        }
        let columns = column_keys
            .iter()
            .zip(column_editability)
            .map(|(key, is_editable)| {
                Ok(TableColumnSnapshot {
                    id: TableColumnId::new(key.clone())?,
                    is_editable: *is_editable,
                })
            })
            .collect::<Result<Vec<_>, TableSnapshotError>>()?;
        let rows = rows
            .iter()
            .enumerate()
            .map(|(index, values)| {
                Ok(TableRowSnapshot {
                    id: TableRowId::new(format!("position:{index}"))?,
                    values: values.clone(),
                })
            })
            .collect::<Result<Vec<_>, TableSnapshotError>>()?;
        Self::new(generation, TableIdentityKind::PositionalCompatibility, columns, rows)
    }

    fn new(
        generation: TableGeneration,
        identity_kind: TableIdentityKind,
        columns: Vec<TableColumnSnapshot>,
        rows: Vec<TableRowSnapshot>,
    ) -> Result<Self, TableSnapshotError> {
        if columns.len() > MAX_TABLE_EDIT_COLUMNS {
            return Err(TableSnapshotError::TooManyColumns);
        }
        if rows.len() > MAX_TABLE_EDIT_ROWS {
            return Err(TableSnapshotError::TooManyRows);
        }

        let mut column_ids = HashSet::with_capacity(columns.len());
        for column in &columns {
            if !column_ids.insert(column.id.clone()) {
                return Err(TableSnapshotError::DuplicateColumn(column.id.clone()));
            }
        }

        let mut row_ids = HashSet::with_capacity(rows.len());
        for row in &rows {
            if !row_ids.insert(row.id.clone()) {
                return Err(TableSnapshotError::DuplicateRow(row.id.clone()));
            }
            if row.values.len() != columns.len() {
                return Err(TableSnapshotError::RowWidthMismatch {
                    expected: columns.len(),
                    actual: row.values.len(),
                });
            }
            if row.values.iter().any(|value| value.len() > MAX_TABLE_EDIT_TEXT_BYTES) {
                return Err(TableSnapshotError::CellTextTooLong);
            }
        }

        Ok(Self {
            generation,
            identity_kind,
            columns,
            rows,
        })
    }

    #[must_use]
    pub const fn generation(&self) -> TableGeneration {
        self.generation
    }

    #[must_use]
    pub const fn identity_kind(&self) -> TableIdentityKind {
        self.identity_kind
    }

    #[must_use]
    pub fn rows(&self) -> &[TableRowSnapshot] {
        &self.rows
    }

    #[must_use]
    pub fn columns(&self) -> &[TableColumnSnapshot] {
        &self.columns
    }

    #[must_use]
    pub fn target_at(&self, row: usize, column: usize) -> Option<TableEditTarget> {
        Some(TableEditTarget {
            generation: self.generation,
            row: self.rows.get(row)?.id.clone(),
            column: self.columns.get(column)?.id.clone(),
        })
    }

    fn cell(&self, target: &TableEditTarget) -> Option<(&str, bool)> {
        let row = self.rows.iter().find(|row| row.id == target.row)?;
        let (column_index, column) = self.columns.iter().enumerate().find(|(_, column)| column.id == target.column)?;
        Some((row.values.get(column_index)?.as_str(), column.is_editable))
    }
}

/// Stable target for one table cell edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableEditTarget {
    pub generation: TableGeneration,
    pub row: TableRowId,
    pub column: TableColumnId,
}

/// Action that a blur event requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableBlurPolicy {
    Commit,
    Cancel,
}

/// Action for an accepted external cell update during editing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableExternalUpdatePolicy {
    Cancel,
    PreserveDraft,
}

/// Explicit close and replacement policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableEditPolicy {
    pub blur: TableBlurPolicy,
    pub external_update: TableExternalUpdatePolicy,
}

impl Default for TableEditPolicy {
    fn default() -> Self {
        Self {
            blur: TableBlurPolicy::Commit,
            external_update: TableExternalUpdatePolicy::Cancel,
        }
    }
}

/// Active edit draft. Accepted table rows stay outside the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditingCell {
    pub target: TableEditTarget,
    pub original: String,
    pub draft: String,
}

/// Accepted edit-session state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableEditState {
    Idle,
    Editing(EditingCell),
}

/// Pure table edit-session model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableEditModel {
    snapshot: TableEditSnapshot,
    state: TableEditState,
    policy: TableEditPolicy,
}

impl TableEditModel {
    #[must_use]
    pub const fn new(snapshot: TableEditSnapshot, policy: TableEditPolicy) -> Self {
        Self {
            snapshot,
            state: TableEditState::Idle,
            policy,
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> &TableEditSnapshot {
        &self.snapshot
    }

    #[must_use]
    pub const fn state(&self) -> &TableEditState {
        &self.state
    }

    #[must_use]
    pub const fn policy(&self) -> TableEditPolicy {
        self.policy
    }

    #[must_use]
    pub fn editing(&self, target: &TableEditTarget) -> Option<&EditingCell> {
        match &self.state {
            TableEditState::Editing(editing) if editing.target == *target => Some(editing),
            TableEditState::Idle | TableEditState::Editing(_) => None,
        }
    }

    /// Applies one semantic edit message without callbacks or row mutation.
    #[must_use]
    pub fn dispatch(&self, message: TableEditMessage) -> TableEditTransition {
        match message {
            TableEditMessage::Begin { target } => self.begin(target),
            TableEditMessage::ReplaceDraft { target, draft } => self.replace_draft(target, draft),
            TableEditMessage::Commit { target } => self.commit(target),
            TableEditMessage::Cancel { target } => self.cancel(target),
            TableEditMessage::Blur { target } => match self.policy.blur {
                TableBlurPolicy::Commit => self.commit(target),
                TableBlurPolicy::Cancel => self.cancel(target),
            },
            TableEditMessage::ReplaceSnapshot(snapshot) => self.replace_snapshot(snapshot),
            TableEditMessage::ReplacePolicy(policy) => self.replace_policy(policy),
        }
    }

    fn begin(&self, target: TableEditTarget) -> TableEditTransition {
        let Some((value, is_editable)) = self.valid_cell(&target) else {
            return self.rejected(TableEditDiagnostic::UnknownOrStaleTarget);
        };
        if !is_editable {
            return self.rejected(TableEditDiagnostic::DisabledTarget);
        }
        let mut model = self.clone();
        model.state = TableEditState::Editing(EditingCell {
            target,
            original: value.to_string(),
            draft: value.to_string(),
        });
        TableEditTransition::accepted(model, TableEditDiagnostic::EditBegan)
    }

    fn replace_draft(&self, target: TableEditTarget, draft: String) -> TableEditTransition {
        if draft.len() > MAX_TABLE_EDIT_TEXT_BYTES {
            return self.rejected(TableEditDiagnostic::DraftTooLong);
        }
        let TableEditState::Editing(current) = &self.state else {
            return self.rejected(TableEditDiagnostic::NoActiveEdit);
        };
        if current.target != target || self.valid_cell(&target).is_none() {
            return self.rejected(TableEditDiagnostic::UnknownOrStaleTarget);
        }
        let mut model = self.clone();
        let TableEditState::Editing(editing) = &mut model.state else {
            unreachable!("the cloned state matches the accepted editing state")
        };
        editing.draft = draft;
        TableEditTransition::accepted(model, TableEditDiagnostic::DraftReplaced)
    }

    fn commit(&self, target: TableEditTarget) -> TableEditTransition {
        let TableEditState::Editing(current) = &self.state else {
            return self.rejected(TableEditDiagnostic::NoActiveEdit);
        };
        if current.target != target {
            return self.rejected(TableEditDiagnostic::UnknownOrStaleTarget);
        }
        let Some((accepted, is_editable)) = self.valid_cell(&target) else {
            return self.rejected(TableEditDiagnostic::UnknownOrStaleTarget);
        };
        if !is_editable {
            return self.rejected(TableEditDiagnostic::DisabledTarget);
        }
        if accepted != current.original {
            return self.rejected(TableEditDiagnostic::AcceptedValueChanged);
        }

        let mut model = self.clone();
        model.state = TableEditState::Idle;
        if current.draft == current.original {
            return TableEditTransition::accepted(model, TableEditDiagnostic::UnchangedCommit);
        }
        let proposal = CellEditProposed {
            target: current.target.clone(),
            original: current.original.clone(),
            draft: current.draft.clone(),
            source_generation: current.target.generation,
        };
        TableEditTransition {
            model,
            proposal: Some(proposal),
            diagnostic: TableEditDiagnostic::CommitProposed,
            accepted: true,
        }
    }

    fn cancel(&self, target: TableEditTarget) -> TableEditTransition {
        let TableEditState::Editing(current) = &self.state else {
            return self.rejected(TableEditDiagnostic::NoActiveEdit);
        };
        if current.target != target {
            return self.rejected(TableEditDiagnostic::UnknownOrStaleTarget);
        }
        let mut model = self.clone();
        model.state = TableEditState::Idle;
        TableEditTransition::accepted(model, TableEditDiagnostic::EditCancelled)
    }

    fn replace_snapshot(&self, snapshot: TableEditSnapshot) -> TableEditTransition {
        if snapshot.generation < self.snapshot.generation
            || (snapshot.generation == self.snapshot.generation && snapshot != self.snapshot)
        {
            return self.rejected(TableEditDiagnostic::StaleSnapshot);
        }
        if snapshot == self.snapshot {
            return TableEditTransition::accepted(self.clone(), TableEditDiagnostic::SnapshotUnchanged);
        }

        let mut model = self.clone();
        model.snapshot = snapshot;
        let TableEditState::Editing(current) = &self.state else {
            return TableEditTransition::accepted(model, TableEditDiagnostic::SnapshotReplaced);
        };

        if self.snapshot.identity_kind != TableIdentityKind::Stable
            || model.snapshot.identity_kind != TableIdentityKind::Stable
        {
            model.state = TableEditState::Idle;
            return TableEditTransition::accepted(model, TableEditDiagnostic::CompatibilityEditCancelled);
        }

        let mut next_target = current.target.clone();
        next_target.generation = model.snapshot.generation;
        let Some((accepted_value, is_editable)) = model.snapshot.cell(&next_target) else {
            model.state = TableEditState::Idle;
            return TableEditTransition::accepted(model, TableEditDiagnostic::RemovedTargetCancelled);
        };
        if !is_editable {
            model.state = TableEditState::Idle;
            return TableEditTransition::accepted(model, TableEditDiagnostic::DisabledTargetCancelled);
        }
        if accepted_value != current.original && self.policy.external_update == TableExternalUpdatePolicy::Cancel {
            model.state = TableEditState::Idle;
            return TableEditTransition::accepted(model, TableEditDiagnostic::ExternalUpdateCancelled);
        }

        model.state = TableEditState::Editing(EditingCell {
            target: next_target,
            original: accepted_value.to_string(),
            draft: current.draft.clone(),
        });
        TableEditTransition::accepted(model, TableEditDiagnostic::EditPreserved)
    }

    fn replace_policy(&self, policy: TableEditPolicy) -> TableEditTransition {
        if policy == self.policy {
            return TableEditTransition::accepted(self.clone(), TableEditDiagnostic::PolicyUnchanged);
        }
        let mut model = self.clone();
        model.policy = policy;
        TableEditTransition::accepted(model, TableEditDiagnostic::PolicyReplaced)
    }

    fn valid_cell(&self, target: &TableEditTarget) -> Option<(&str, bool)> {
        if target.generation != self.snapshot.generation {
            return None;
        }
        self.snapshot.cell(target)
    }

    fn rejected(&self, diagnostic: TableEditDiagnostic) -> TableEditTransition {
        TableEditTransition {
            model: self.clone(),
            proposal: None,
            diagnostic,
            accepted: false,
        }
    }
}

/// Semantic messages accepted by the edit reducer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableEditMessage {
    Begin { target: TableEditTarget },
    ReplaceDraft { target: TableEditTarget, draft: String },
    Commit { target: TableEditTarget },
    Cancel { target: TableEditTarget },
    Blur { target: TableEditTarget },
    ReplaceSnapshot(TableEditSnapshot),
    ReplacePolicy(TableEditPolicy),
}

/// Caller-owned edit intent. The caller must validate current authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellEditProposed {
    pub target: TableEditTarget,
    pub original: String,
    pub draft: String,
    pub source_generation: TableGeneration,
}

/// Deterministic outcome detail for one transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableEditDiagnostic {
    EditBegan,
    DraftReplaced,
    CommitProposed,
    UnchangedCommit,
    EditCancelled,
    NoActiveEdit,
    UnknownOrStaleTarget,
    DisabledTarget,
    DraftTooLong,
    AcceptedValueChanged,
    StaleSnapshot,
    SnapshotUnchanged,
    SnapshotReplaced,
    PolicyUnchanged,
    PolicyReplaced,
    EditPreserved,
    CompatibilityEditCancelled,
    RemovedTargetCancelled,
    DisabledTargetCancelled,
    ExternalUpdateCancelled,
}

/// State and optional caller intent returned by one dispatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableEditTransition {
    pub model: TableEditModel,
    pub proposal: Option<CellEditProposed>,
    pub diagnostic: TableEditDiagnostic,
    pub accepted: bool,
}

impl TableEditTransition {
    fn accepted(model: TableEditModel, diagnostic: TableEditDiagnostic) -> Self {
        Self {
            model,
            proposal: None,
            diagnostic,
            accepted: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stable_snapshot(generation: u64, value: &str) -> TableEditSnapshot {
        TableEditSnapshot::stable(
            TableGeneration::new(generation),
            vec![TableColumnSnapshot {
                id: TableColumnId::new("name").unwrap(),
                is_editable: true,
            }],
            vec![TableRowSnapshot {
                id: TableRowId::new("row-a").unwrap(),
                values: vec![value.to_string()],
            }],
        )
        .unwrap()
    }

    fn model() -> (TableEditModel, TableEditTarget) {
        let snapshot = stable_snapshot(1, "old");
        let target = snapshot.target_at(0, 0).unwrap();
        (TableEditModel::new(snapshot, TableEditPolicy::default()), target)
    }

    fn editing_model(draft: &str) -> (TableEditModel, TableEditTarget) {
        let (model, target) = model();
        let begun = model.dispatch(TableEditMessage::Begin { target: target.clone() });
        let changed = begun.model.dispatch(TableEditMessage::ReplaceDraft {
            target: target.clone(),
            draft: draft.to_string(),
        });
        (changed.model, target)
    }

    // r[verify table_edit_session.identity.scenario]
    #[test]
    fn snapshot_rejects_duplicate_and_malformed_cells_atomically() {
        let duplicate = TableEditSnapshot::stable(
            TableGeneration::new(1),
            vec![],
            vec![
                TableRowSnapshot {
                    id: TableRowId::new("same").unwrap(),
                    values: vec![],
                },
                TableRowSnapshot {
                    id: TableRowId::new("same").unwrap(),
                    values: vec![],
                },
            ],
        );
        assert!(matches!(duplicate, Err(TableSnapshotError::DuplicateRow(_))));

        let malformed = TableEditSnapshot::stable(
            TableGeneration::new(1),
            vec![TableColumnSnapshot {
                id: TableColumnId::new("name").unwrap(),
                is_editable: true,
            }],
            vec![TableRowSnapshot {
                id: TableRowId::new("row").unwrap(),
                values: vec![],
            }],
        );
        assert_eq!(malformed, Err(TableSnapshotError::RowWidthMismatch { expected: 1, actual: 0 }));
    }

    // r[verify table_edit_session.model.scenario]
    #[test]
    fn draft_stays_separate_from_the_accepted_snapshot() {
        let (editing, target) = editing_model("draft");
        assert_eq!(editing.snapshot().cell(&target), Some(("old", true)));
        assert_eq!(editing.editing(&target).unwrap().draft, "draft");
        assert_eq!(editing.editing(&target).unwrap().original, "old");
    }

    // r[verify table_edit_session.reducer.scenario]
    #[test]
    fn enter_proposes_and_escape_cancels_without_mutating_rows() {
        let (editing, target) = editing_model("new");
        let committed = editing.dispatch(TableEditMessage::Commit { target: target.clone() });
        assert_eq!(committed.diagnostic, TableEditDiagnostic::CommitProposed);
        assert_eq!(committed.proposal.unwrap().draft, "new");
        assert_eq!(committed.model.snapshot().cell(&target), Some(("old", true)));
        assert_eq!(committed.model.state(), &TableEditState::Idle);

        let (editing, target) = editing_model("discarded");
        let cancelled = editing.dispatch(TableEditMessage::Cancel { target: target.clone() });
        assert_eq!(cancelled.diagnostic, TableEditDiagnostic::EditCancelled);
        assert!(cancelled.proposal.is_none());
        assert_eq!(cancelled.model.snapshot().cell(&target), Some(("old", true)));
    }

    // r[verify table_edit_session.identity.scenario]
    #[test]
    fn positional_replacement_cancels_instead_of_retargeting_by_index() {
        let rows = vec![vec!["old".to_string()]];
        let snapshot = TableEditSnapshot::positional_compatibility(
            TableGeneration::new(10),
            &["name".to_string()],
            &[true],
            &rows,
        )
        .unwrap();
        let target = snapshot.target_at(0, 0).unwrap();
        let model = TableEditModel::new(snapshot, TableEditPolicy::default())
            .dispatch(TableEditMessage::Begin { target })
            .model;
        let replacement = TableEditSnapshot::positional_compatibility(
            TableGeneration::new(11),
            &["name".to_string()],
            &[true],
            &[vec!["different row".to_string()]],
        )
        .unwrap();
        let transition = model.dispatch(TableEditMessage::ReplaceSnapshot(replacement));
        assert_eq!(transition.diagnostic, TableEditDiagnostic::CompatibilityEditCancelled);
        assert_eq!(transition.model.state(), &TableEditState::Idle);
    }

    // r[verify table_edit_session.ordering]
    #[test]
    fn enter_then_blur_emits_at_most_one_proposal() {
        let (editing, target) = editing_model("new");
        let enter = editing.dispatch(TableEditMessage::Commit { target: target.clone() });
        assert!(enter.proposal.is_some());
        let blur = enter.model.dispatch(TableEditMessage::Blur { target });
        assert_eq!(blur.diagnostic, TableEditDiagnostic::NoActiveEdit);
        assert!(blur.proposal.is_none());
        assert!(!blur.accepted);
    }

    // r[verify table_edit_session.text_boundary.scenario]
    #[test]
    fn stale_and_oversized_input_cannot_propose_a_commit() {
        let (editing, target) = editing_model("new");
        let mut stale = target.clone();
        stale.generation = TableGeneration::new(0);
        let stale_input = editing.dispatch(TableEditMessage::ReplaceDraft {
            target: stale,
            draft: "stale".to_string(),
        });
        assert!(!stale_input.accepted);
        assert!(stale_input.proposal.is_none());

        let oversized = editing.dispatch(TableEditMessage::ReplaceDraft {
            target,
            draft: "x".repeat(MAX_TABLE_EDIT_TEXT_BYTES + 1),
        });
        assert_eq!(oversized.diagnostic, TableEditDiagnostic::DraftTooLong);
        assert!(oversized.proposal.is_none());
    }

    // r[verify table_edit_session.authority.scenario]
    #[test]
    fn removed_disabled_and_changed_targets_do_not_propose() {
        let (editing, target) = editing_model("new");
        let removed = TableEditSnapshot::stable(
            TableGeneration::new(2),
            vec![TableColumnSnapshot {
                id: TableColumnId::new("name").unwrap(),
                is_editable: true,
            }],
            vec![],
        )
        .unwrap();
        let removed = editing.dispatch(TableEditMessage::ReplaceSnapshot(removed));
        assert_eq!(removed.diagnostic, TableEditDiagnostic::RemovedTargetCancelled);
        assert!(removed.proposal.is_none());

        let disabled_snapshot = TableEditSnapshot::stable(
            TableGeneration::new(1),
            vec![TableColumnSnapshot {
                id: TableColumnId::new("name").unwrap(),
                is_editable: false,
            }],
            vec![TableRowSnapshot {
                id: TableRowId::new("row-a").unwrap(),
                values: vec!["old".to_string()],
            }],
        )
        .unwrap();
        let disabled_target = disabled_snapshot.target_at(0, 0).unwrap();
        let disabled =
            TableEditModel::new(disabled_snapshot, TableEditPolicy::default()).dispatch(TableEditMessage::Begin {
                target: disabled_target,
            });
        assert_eq!(disabled.diagnostic, TableEditDiagnostic::DisabledTarget);
        assert!(disabled.proposal.is_none());

        let (editing, _) = editing_model("new");
        let changed = editing.dispatch(TableEditMessage::ReplaceSnapshot(stable_snapshot(2, "external")));
        assert_eq!(changed.diagnostic, TableEditDiagnostic::ExternalUpdateCancelled);
        assert!(changed.proposal.is_none());
        assert_eq!(changed.model.state(), &TableEditState::Idle);

        let commit_after_cancel = changed.model.dispatch(TableEditMessage::Commit { target });
        assert!(commit_after_cancel.proposal.is_none());
    }

    #[test]
    fn stable_reorder_preserves_the_same_unchanged_target() {
        let (editing, _) = editing_model("new");
        let replacement = TableEditSnapshot::stable(
            TableGeneration::new(2),
            vec![TableColumnSnapshot {
                id: TableColumnId::new("name").unwrap(),
                is_editable: true,
            }],
            vec![
                TableRowSnapshot {
                    id: TableRowId::new("row-b").unwrap(),
                    values: vec!["other".to_string()],
                },
                TableRowSnapshot {
                    id: TableRowId::new("row-a").unwrap(),
                    values: vec!["old".to_string()],
                },
            ],
        )
        .unwrap();
        let transition = editing.dispatch(TableEditMessage::ReplaceSnapshot(replacement));
        assert_eq!(transition.diagnostic, TableEditDiagnostic::EditPreserved);
        let TableEditState::Editing(editing) = transition.model.state() else {
            panic!("the stable target must remain editing")
        };
        assert_eq!(editing.target.row.as_str(), "row-a");
        assert_eq!(editing.target.generation, TableGeneration::new(2));
        assert_eq!(editing.draft, "new");
    }
}
