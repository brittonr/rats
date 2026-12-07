//! Deterministic built-in Workbench dataset.
//!
//! The dataset is a checked Rust value, not a file or a clock read, so every
//! surface starts from identical records and the cross-surface receipts are
//! reproducible byte for byte.

use std::collections::BTreeMap;

use ratcore::query::{FieldSpec, FieldType, QueryRecord, QueryValue, QuerySchema};
use ratcore::tree::{NodeId, SimpleTree};

/// Stable record identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecordId(u32);

impl RecordId {
    /// Creates a record identity from its deterministic numeric value.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the numeric identity.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl std::fmt::Display for RecordId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "r{:02}", self.0)
    }
}

/// Record workflow state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RecordStatus {
    /// Not started.
    Backlog,
    /// Being worked.
    Active,
    /// Waiting for review.
    Review,
    /// Complete.
    Done,
}

impl RecordStatus {
    /// Stable display label, also used as the query text value.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Active => "active",
            Self::Review => "review",
            Self::Done => "done",
        }
    }

    /// Every status in deterministic order.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[Self::Backlog, Self::Active, Self::Review, Self::Done]
    }
}

/// One deterministic work record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    id: RecordId,
    title: String,
    area: String,
    status: RecordStatus,
    priority: u32,
    modified: u32,
    query_values: BTreeMap<String, QueryValue>,
}

impl Record {
    fn new(
        index: u32,
        title: &str,
        area: &str,
        status: RecordStatus,
        priority: u32,
        modified: u32,
    ) -> Self {
        let mut query_values = BTreeMap::new();
        query_values.insert(
            "title".to_string(),
            QueryValue::Text(title.to_string()),
        );
        query_values.insert(
            "area".to_string(),
            QueryValue::Text(area.to_string()),
        );
        query_values.insert(
            "status".to_string(),
            QueryValue::Text(status.label().to_string()),
        );
        query_values.insert(
            "priority".to_string(),
            QueryValue::Number(i64::from(priority)),
        );
        query_values.insert(
            "modified".to_string(),
            QueryValue::Number(i64::from(modified)),
        );
        Self {
            id: RecordId::new(index),
            title: title.to_string(),
            area: area.to_string(),
            status,
            priority,
            modified,
            query_values,
        }
    }

    /// Returns the stable identity.
    #[must_use]
    pub const fn id(&self) -> RecordId {
        self.id
    }

    /// Returns the display title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns the owning area label.
    #[must_use]
    pub fn area(&self) -> &str {
        &self.area
    }

    /// Returns the workflow status.
    #[must_use]
    pub const fn status(&self) -> RecordStatus {
        self.status
    }

    /// Returns the priority.
    #[must_use]
    pub const fn priority(&self) -> u32 {
        self.priority
    }

    /// Returns the deterministic modification ordinal.
    #[must_use]
    pub const fn modified(&self) -> u32 {
        self.modified
    }
}

impl QueryRecord for Record {
    fn get_value(&self, field: &str) -> Option<&QueryValue> {
        self.query_values.get(field)
    }
}

/// Area root labels in deterministic order.
pub const AREAS: [&str; 4] = ["Runtime", "Renderer", "Evidence", "Workbench"];

/// Schema exposed by the Workbench records.
#[must_use]
pub fn record_schema() -> QuerySchema {
    QuerySchema::new(vec![
        FieldSpec::new("title", FieldType::Text),
        FieldSpec::new("area", FieldType::Text),
        FieldSpec::new("status", FieldType::Text),
        FieldSpec::new("priority", FieldType::Number),
        FieldSpec::new("modified", FieldType::Number),
    ])
}

/// The checked-in deterministic dataset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkbenchDataset {
    records: Vec<Record>,
}

impl WorkbenchDataset {
    /// Returns the built-in twelve-record dataset.
    #[must_use]
    pub fn builtin() -> Self {
        Self {
            records: vec![
                Record::new(1, "Effect ledger", "Runtime", RecordStatus::Active, 2, 12),
                Record::new(2, "Docking split", "Runtime", RecordStatus::Review, 3, 18),
                Record::new(3, "Palette routing", "Runtime", RecordStatus::Done, 4, 9),
                Record::new(4, "Theme tokens", "Renderer", RecordStatus::Active, 1, 21),
                Record::new(5, "Virtualized table", "Renderer", RecordStatus::Review, 2, 17),
                Record::new(6, "Tree projection", "Renderer", RecordStatus::Backlog, 3, 7),
                Record::new(7, "Cross-surface receipts", "Evidence", RecordStatus::Active, 5, 23),
                Record::new(8, "Linux PTY smoke", "Evidence", RecordStatus::Done, 2, 11),
                Record::new(9, "Browser smoke", "Evidence", RecordStatus::Backlog, 4, 6),
                Record::new(10, "Mobile smoke", "Evidence", RecordStatus::Backlog, 4, 4),
                Record::new(11, "Query filter", "Workbench", RecordStatus::Active, 3, 19),
                Record::new(12, "Modal dialog", "Workbench", RecordStatus::Review, 2, 14),
            ],
        }
    }

    /// Returns every record in deterministic dataset order.
    #[must_use]
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// Returns one record by identity.
    #[must_use]
    pub fn record(&self, id: RecordId) -> Option<&Record> {
        self.records.iter().find(|record| record.id == id)
    }

    /// Returns the record at a dataset index.
    #[must_use]
    pub fn record_at(&self, index: usize) -> Option<&Record> {
        self.records.get(index)
    }

    /// Returns the index of a record identity.
    #[must_use]
    pub fn index_of(&self, id: RecordId) -> Option<usize> {
        self.records.iter().position(|record| record.id == id)
    }

    /// Builds the area/record tree used by the navigator surface.
    ///
    /// Area roots use `100 + area index`; record leaves use `1000 + dataset index`.
    #[must_use]
    pub fn tree(&self) -> WorkbenchTree {
        let mut entries = Vec::with_capacity(AREAS.len() + self.records.len());
        for (index, area) in AREAS.iter().enumerate() {
            entries.push((area_node_id(index), None, (*area).to_string()));
        }
        for (index, record) in self.records.iter().enumerate() {
            let area_index = AREAS
                .iter()
                .position(|area| *area == record.area())
                .unwrap_or(0);
            entries.push((
                record_node_id(index),
                Some(area_node_id(area_index)),
                record.title().to_string(),
            ));
        }
        WorkbenchTree {
            tree: SimpleTree::new(entries),
        }
    }
}

/// Tree plus the leaf-to-record mapping.
pub struct WorkbenchTree {
    tree: SimpleTree,
}

impl WorkbenchTree {
    /// Returns the shared tree adapter.
    #[must_use]
    pub fn tree(&self) -> &SimpleTree {
        &self.tree
    }

    /// Returns the record index a leaf node points at.
    #[must_use]
    pub fn record_index(&self, node: NodeId) -> Option<usize> {
        let value = node.get();
        let leaf = 1000_u32;
        (value >= leaf).then(|| usize::try_from(value - leaf).ok()).flatten()
    }
}

/// Area root node identity.
#[must_use]
pub const fn area_node_id(index: usize) -> NodeId {
    NodeId::new(100 + index as u32)
}

/// Record leaf node identity.
#[must_use]
pub const fn record_node_id(index: usize) -> NodeId {
    NodeId::new(1000 + index as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::tree::TreeData;

    #[test]
    fn builtin_dataset_is_stable_and_complete() {
        let dataset = WorkbenchDataset::builtin();
        assert_eq!(dataset.records().len(), 12);
        assert_eq!(dataset.records()[0].id().to_string(), "r01");
        assert_eq!(dataset.records()[11].title(), "Modal dialog");
        let tree = dataset.tree();
        assert_eq!(tree.record_index(record_node_id(0)), Some(0));
        assert_eq!(tree.record_index(area_node_id(0)), None);
        assert_eq!(dataset.tree().tree().root_count(), AREAS.len());
    }

    #[test]
    fn every_record_exposes_the_query_schema_fields() {
        let schema = record_schema();
        for record in WorkbenchDataset::builtin().records() {
            for field in schema.fields() {
                assert!(
                    record.get_value(&field.name).is_some(),
                    "{} is missing {}",
                    record.id(),
                    field.name
                );
            }
        }
    }
}
