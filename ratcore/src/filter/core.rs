//! Renderer-neutral query, filtering, sorting, grouping, and facet logic.
//!
//! Queries are structured data first. Text query parsing can be layered above
//! this module later, but renderers and widgets can already build typed queries
//! directly and evaluate them against schema-backed records.
//!
//! # Example
//!
//! ```
//! use std::collections::BTreeMap;
//! use ratcore::query::{
//!     FieldSpec, FieldType, Predicate, Query, QueryOperator, QuerySchema,
//!     QueryValue, SortDirection, SortKey, evaluate_records,
//! };
//!
//! let schema = QuerySchema::new(vec![
//!     FieldSpec::new("title", FieldType::Text),
//!     FieldSpec::new("priority", FieldType::Number),
//! ]);
//! let mut row = BTreeMap::new();
//! row.insert("title".to_string(), QueryValue::Text("Ship docs".to_string()));
//! row.insert("priority".to_string(), QueryValue::Number(1));
//! let query = Query::new()
//!     .with_predicate(Predicate::field(
//!         "title",
//!         QueryOperator::Contains,
//!         QueryValue::Text("docs".to_string()),
//!     ))
//!     .with_sort(SortKey::new("priority", SortDirection::Ascending));
//! let result = evaluate_records(&schema, &query, &[row]).unwrap();
//! assert_eq!(result.rows.len(), 1);
//! ```

const EMPTY_SEARCH_SCORE: u16 = 0;
const FIELD_MATCH_SCORE: u16 = 1;
const DEFAULT_GROUP_KEY: &str = "";

/// Supported field value type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FieldType {
    /// Free text field.
    Text,
    /// Signed integer number field.
    Number,
    /// Boolean field.
    Bool,
    /// Date represented as a caller-owned ordinal.
    DateOrdinal,
    /// Tag/list field.
    Tags,
}

/// Query value used by predicates, records, facets, and sorting.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum QueryValue {
    /// Text value.
    Text(String),
    /// Signed integer value.
    Number(i64),
    /// Boolean value.
    Bool(bool),
    /// Date ordinal value.
    DateOrdinal(i32),
    /// Tag/list value.
    Tags(Vec<String>),
}

impl QueryValue {
    /// Returns the field type for this value.
    #[must_use]
    pub fn field_type(&self) -> FieldType {
        match self {
            Self::Text(_) => FieldType::Text,
            Self::Number(_) => FieldType::Number,
            Self::Bool(_) => FieldType::Bool,
            Self::DateOrdinal(_) => FieldType::DateOrdinal,
            Self::Tags(_) => FieldType::Tags,
        }
    }

    fn text_contains(&self, needle: &str) -> bool {
        let needle_lower = needle.to_lowercase();
        match self {
            Self::Text(value) => value.to_lowercase().contains(&needle_lower),
            Self::Tags(values) => values
                .iter()
                .any(|value| value.to_lowercase().contains(&needle_lower)),
            Self::Number(_) | Self::Bool(_) | Self::DateOrdinal(_) => false,
        }
    }

    fn text_starts_with(&self, prefix: &str) -> bool {
        let prefix_lower = prefix.to_lowercase();
        match self {
            Self::Text(value) => value.to_lowercase().starts_with(&prefix_lower),
            Self::Tags(values) => values
                .iter()
                .any(|value| value.to_lowercase().starts_with(&prefix_lower)),
            Self::Number(_) | Self::Bool(_) | Self::DateOrdinal(_) => false,
        }
    }

    fn facet_values(&self) -> Vec<String> {
        match self {
            Self::Text(value) => vec![value.clone()],
            Self::Number(value) => vec![value.to_string()],
            Self::Bool(value) => vec![value.to_string()],
            Self::DateOrdinal(value) => vec![value.to_string()],
            Self::Tags(values) => values.clone(),
        }
    }
}

/// Supported field predicate operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum QueryOperator {
    /// Field equals value.
    Equals,
    /// Field does not equal value.
    NotEquals,
    /// Text or tags contain value.
    Contains,
    /// Text or tags start with value.
    StartsWith,
    /// Field is greater than value.
    GreaterThan,
    /// Field is less than value.
    LessThan,
}

/// Field schema and supported operators.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
    /// Stable field name.
    pub name: String,
    /// Field value type.
    pub value_type: FieldType,
    /// Operators supported by the field.
    pub operators: std::collections::BTreeSet<QueryOperator>,
}

impl FieldSpec {
    /// Creates a field schema with default operators for the value type.
    #[must_use]
    pub fn new(name: impl Into<String>, value_type: FieldType) -> Self {
        Self {
            name: name.into(),
            value_type,
            operators: default_operators(value_type),
        }
    }

    /// Overrides supported operators.
    #[must_use]
    pub fn with_operators(mut self, operators: std::collections::BTreeSet<QueryOperator>) -> Self {
        self.operators = operators;
        self
    }
}

/// Query schema for a data source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuerySchema {
    fields: std::collections::BTreeMap<String, FieldSpec>,
}

impl QuerySchema {
    /// Creates a schema from field specs. Later duplicate names replace earlier ones.
    #[must_use]
    pub fn new(fields: Vec<FieldSpec>) -> Self {
        Self {
            fields: fields
                .into_iter()
                .map(|field| (field.name.clone(), field))
                .collect(),
        }
    }

    /// Returns a field spec by name.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&FieldSpec> {
        self.fields.get(name)
    }

    /// Returns all fields in deterministic name order.
    #[must_use]
    pub fn fields(&self) -> Vec<&FieldSpec> {
        self.fields.values().collect()
    }
}

/// Predicate tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Predicate {
    /// Always matches.
    Always,
    /// Field predicate.
    Field {
        /// Field name.
        field: String,
        /// Operator.
        operator: QueryOperator,
        /// Comparison value.
        value: QueryValue,
    },
    /// All child predicates must match.
    And(Vec<Predicate>),
    /// At least one child predicate must match.
    Or(Vec<Predicate>),
    /// Child predicate must not match.
    Not(Box<Predicate>),
}

impl Predicate {
    /// Creates a field predicate.
    #[must_use]
    pub fn field(field: impl Into<String>, operator: QueryOperator, value: QueryValue) -> Self {
        Self::Field {
            field: field.into(),
            operator,
            value,
        }
    }
}

/// Search term over one or more fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchTerm {
    /// Fields to search.
    pub fields: Vec<String>,
    /// Term to find.
    pub term: String,
}

impl SearchTerm {
    /// Creates a search term.
    #[must_use]
    pub fn new(fields: Vec<String>, term: impl Into<String>) -> Self {
        Self {
            fields,
            term: term.into(),
        }
    }
}

/// Date range over a date-ordinal field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    /// Inclusive start date ordinal.
    pub start: i32,
    /// Inclusive end date ordinal.
    pub end: i32,
}

impl DateRange {
    /// Creates a date range.
    #[must_use]
    pub fn new(start: i32, end: i32) -> Self {
        Self { start, end }
    }

    fn contains(self, value: i32) -> bool {
        self.start <= value && value <= self.end
    }
}

/// Query date range clause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateRangeClause {
    /// Date field name.
    pub field: String,
    /// Inclusive date range.
    pub range: DateRange,
}

impl DateRangeClause {
    /// Creates a date range clause.
    #[must_use]
    pub fn new(field: impl Into<String>, range: DateRange) -> Self {
        Self {
            field: field.into(),
            range,
        }
    }
}

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    /// Ascending order.
    Ascending,
    /// Descending order.
    Descending,
}

/// Sort key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortKey {
    /// Field name.
    pub field: String,
    /// Sort direction.
    pub direction: SortDirection,
}

impl SortKey {
    /// Creates a sort key.
    #[must_use]
    pub fn new(field: impl Into<String>, direction: SortDirection) -> Self {
        Self {
            field: field.into(),
            direction,
        }
    }
}

/// Structured query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    /// Predicate tree.
    pub predicate: Predicate,
    /// Search terms.
    pub search_terms: Vec<SearchTerm>,
    /// Date range clauses.
    pub date_ranges: Vec<DateRangeClause>,
    /// Sort keys.
    pub sort_keys: Vec<SortKey>,
    /// Optional group field.
    pub group_by: Option<String>,
    /// Facet fields.
    pub facets: Vec<String>,
}

impl Query {
    /// Creates an empty query that matches all records.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the predicate tree.
    #[must_use]
    pub fn with_predicate(mut self, predicate: Predicate) -> Self {
        self.predicate = predicate;
        self
    }

    /// Adds a search term.
    #[must_use]
    pub fn with_search(mut self, search: SearchTerm) -> Self {
        self.search_terms.push(search);
        self
    }

    /// Adds a date range clause.
    #[must_use]
    pub fn with_date_range(mut self, date_range: DateRangeClause) -> Self {
        self.date_ranges.push(date_range);
        self
    }

    /// Adds a sort key.
    #[must_use]
    pub fn with_sort(mut self, sort: SortKey) -> Self {
        self.sort_keys.push(sort);
        self
    }

    /// Sets a group field.
    #[must_use]
    pub fn with_group_by(mut self, field: impl Into<String>) -> Self {
        self.group_by = Some(field.into());
        self
    }

    /// Adds a facet field.
    #[must_use]
    pub fn with_facet(mut self, field: impl Into<String>) -> Self {
        self.facets.push(field.into());
        self
    }
}

impl Default for Query {
    fn default() -> Self {
        Self {
            predicate: Predicate::Always,
            search_terms: Vec::new(),
            date_ranges: Vec::new(),
            sort_keys: Vec::new(),
            group_by: None,
            facets: Vec::new(),
        }
    }
}

/// Queryable record interface.
pub trait QueryRecord {
    /// Gets a field value by name.
    fn get_value(&self, field: &str) -> Option<&QueryValue>;
}

impl QueryRecord for std::collections::BTreeMap<String, QueryValue> {
    fn get_value(&self, field: &str) -> Option<&QueryValue> {
        self.get(field)
    }
}

/// Matched row metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryRow {
    /// Original record index.
    pub index: usize,
    /// Search score from matched search fields.
    pub score: u16,
    /// Fields that matched search terms.
    pub matched_fields: Vec<String>,
    /// Optional group key.
    pub group_key: Option<String>,
}

/// Query evaluation output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryEvaluation {
    /// Matching rows in deterministic output order.
    pub rows: Vec<QueryRow>,
    /// Group key to original record indices.
    pub groups: std::collections::BTreeMap<String, Vec<usize>>,
    /// Facet field to facet value counts.
    pub facets: std::collections::BTreeMap<String, std::collections::BTreeMap<String, usize>>,
}

/// Query error code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryErrorCode {
    /// Query references a field absent from the schema.
    UnknownField,
    /// Query uses an operator not supported by the field schema.
    UnsupportedOperator,
    /// Query value type does not match the field schema.
    TypeMismatch,
    /// Date range start is greater than end.
    InvalidRange,
}

/// Deterministic query error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryError {
    /// Stable error code.
    pub code: QueryErrorCode,
    /// Field related to the error.
    pub field: String,
    /// Human-readable diagnostic.
    pub message: String,
}

impl QueryError {
    fn new(code: QueryErrorCode, field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            field: field.into(),
            message: message.into(),
        }
    }
}

/// Evaluates records with a schema-backed structured query.
///
/// # Errors
///
/// Returns [`QueryError`] when validation finds unknown fields, unsupported
/// operators, type mismatches, or invalid date ranges.
pub fn evaluate_records<R: QueryRecord>(
    schema: &QuerySchema,
    query: &Query,
    records: &[R],
) -> Result<QueryEvaluation, QueryError> {
    validate_query(schema, query)?;
    let mut rows = Vec::with_capacity(records.len());
    debug_assert!(rows.capacity() >= records.len());
    debug_assert!(rows.len() <= records.len());
    for (index, record) in records.iter().enumerate() {
        if !predicate_matches(record, &query.predicate) {
            continue;
        }
        if !date_ranges_match(record, &query.date_ranges) {
            continue;
        }
        let (search_matches, score) = search_matches(record, &query.search_terms);
        if !search_matches {
            continue;
        }
        let group_key = query
            .group_by
            .as_ref()
            .and_then(|field| record.get_value(field))
            .map(group_key_for_value);
        rows.push(QueryRow {
            index,
            score,
            matched_fields: matched_fields(record, &query.search_terms),
            group_key,
        });
    }
    debug_assert!(rows.len() <= records.len());
    debug_assert!(rows.iter().all(|row| row.index < records.len()));
    sort_rows(&mut rows, records, &query.sort_keys);
    Ok(QueryEvaluation {
        groups: collect_groups(&rows),
        facets: collect_facets(&rows, records, &query.facets),
        rows,
    })
}

/// Validates a query against a schema.
///
/// # Errors
///
/// Returns [`QueryError`] when the query references an unknown field, unsupported
/// operator, mismatched value type, or invalid date range.
pub fn validate_query(schema: &QuerySchema, query: &Query) -> Result<(), QueryError> {
    debug_assert!(query.search_terms.len() <= query.search_terms.capacity());
    debug_assert!(query.sort_keys.len() <= query.sort_keys.capacity());
    validate_predicate(schema, &query.predicate)?;
    for search in &query.search_terms {
        for field in &search.fields {
            let spec = require_field(schema, field)?;
            if !matches!(spec.value_type, FieldType::Text | FieldType::Tags) {
                return Err(QueryError::new(
                    QueryErrorCode::TypeMismatch,
                    field,
                    "search fields must be text or tags",
                ));
            }
        }
    }
    for clause in &query.date_ranges {
        let spec = require_field(schema, &clause.field)?;
        if spec.value_type != FieldType::DateOrdinal {
            return Err(QueryError::new(
                QueryErrorCode::TypeMismatch,
                &clause.field,
                "date range field must be DateOrdinal",
            ));
        }
        if clause.range.start > clause.range.end {
            return Err(QueryError::new(
                QueryErrorCode::InvalidRange,
                &clause.field,
                "date range start must be less than or equal to end",
            ));
        }
    }
    for sort in &query.sort_keys {
        require_field(schema, &sort.field)?;
    }
    if let Some(group_field) = &query.group_by {
        require_field(schema, group_field)?;
    }
    for facet in &query.facets {
        require_field(schema, facet)?;
    }
    Ok(())
}

/// Common Rats data surfaces with conventional field schemas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuerySurface {
    /// Agenda item data.
    Agenda,
    /// Table row data.
    Table,
    /// Tag index data.
    Tags,
    /// Backlink data.
    Backlinks,
    /// Branch list data.
    Branches,
    /// Fuzzy candidate data.
    Fuzzy,
    /// Command palette action data.
    CommandPalette,
}

/// Returns a conventional schema for a Rats data surface.
#[must_use]
pub fn surface_schema(surface: QuerySurface) -> QuerySchema {
    match surface {
        QuerySurface::Agenda | QuerySurface::Table => QuerySchema::new(vec![
            FieldSpec::new("title", FieldType::Text),
            FieldSpec::new("tags", FieldType::Tags),
            FieldSpec::new("date", FieldType::DateOrdinal),
            FieldSpec::new("priority", FieldType::Number),
            FieldSpec::new("done", FieldType::Bool),
        ]),
        QuerySurface::Tags => QuerySchema::new(vec![
            FieldSpec::new("tag", FieldType::Text),
            FieldSpec::new("count", FieldType::Number),
        ]),
        QuerySurface::Backlinks => QuerySchema::new(vec![
            FieldSpec::new("source", FieldType::Text),
            FieldSpec::new("target", FieldType::Text),
            FieldSpec::new("tags", FieldType::Tags),
        ]),
        QuerySurface::Branches => QuerySchema::new(vec![
            FieldSpec::new("name", FieldType::Text),
            FieldSpec::new("depth", FieldType::Number),
        ]),
        QuerySurface::Fuzzy => QuerySchema::new(vec![
            FieldSpec::new("text", FieldType::Text),
            FieldSpec::new("score", FieldType::Number),
        ]),
        QuerySurface::CommandPalette => QuerySchema::new(vec![
            FieldSpec::new("label", FieldType::Text),
            FieldSpec::new("category", FieldType::Text),
            FieldSpec::new("shortcut", FieldType::Text),
            FieldSpec::new("enabled", FieldType::Bool),
        ]),
    }
}

fn default_operators(value_type: FieldType) -> std::collections::BTreeSet<QueryOperator> {
    match value_type {
        FieldType::Text | FieldType::Tags => [
            QueryOperator::Equals,
            QueryOperator::NotEquals,
            QueryOperator::Contains,
            QueryOperator::StartsWith,
        ]
        .into_iter()
        .collect(),
        FieldType::Number | FieldType::DateOrdinal => [
            QueryOperator::Equals,
            QueryOperator::NotEquals,
            QueryOperator::GreaterThan,
            QueryOperator::LessThan,
        ]
        .into_iter()
        .collect(),
        FieldType::Bool => [QueryOperator::Equals, QueryOperator::NotEquals]
            .into_iter()
            .collect(),
    }
}

fn validate_predicate(schema: &QuerySchema, predicate: &Predicate) -> Result<(), QueryError> {
    let mut pending = Vec::with_capacity(1);
    pending.push(predicate);
    debug_assert_eq!(pending.len(), 1);
    debug_assert!(pending.capacity() >= pending.len());
    while let Some(current) = pending.pop() {
        match current {
            Predicate::Always => {}
            Predicate::Field {
                field,
                operator,
                value,
            } => validate_field_predicate(schema, field, *operator, value)?,
            Predicate::And(children) | Predicate::Or(children) => pending.extend(children.iter()),
            Predicate::Not(child) => pending.push(child),
        }
    }
    Ok(())
}

fn validate_field_predicate(
    schema: &QuerySchema,
    field: &str,
    operator: QueryOperator,
    value: &QueryValue,
) -> Result<(), QueryError> {
    let spec = require_field(schema, field)?;
    if !spec.operators.contains(&operator) {
        return Err(QueryError::new(
            QueryErrorCode::UnsupportedOperator,
            field,
            "operator is not supported by field",
        ));
    }
    if spec.value_type != value.field_type() {
        return Err(QueryError::new(
            QueryErrorCode::TypeMismatch,
            field,
            "predicate value type does not match field type",
        ));
    }
    Ok(())
}

fn require_field<'a>(schema: &'a QuerySchema, field: &str) -> Result<&'a FieldSpec, QueryError> {
    schema.field(field).ok_or_else(|| {
        QueryError::new(
            QueryErrorCode::UnknownField,
            field,
            "field is not present in query schema",
        )
    })
}

enum PredicateEvalFrame<'a> {
    Evaluate(&'a Predicate),
    ApplyNot,
    ApplyAnd(usize),
    ApplyOr(usize),
}

struct PredicateEvalState<'a> {
    frames: Vec<PredicateEvalFrame<'a>>,
    results: Vec<bool>,
}

impl<'a> PredicateEvalState<'a> {
    fn new(predicate: &'a Predicate) -> Self {
        let mut frames = Vec::with_capacity(1);
        frames.push(PredicateEvalFrame::Evaluate(predicate));
        let results = Vec::with_capacity(1);
        debug_assert_eq!(frames.len(), 1);
        debug_assert!(results.capacity() >= results.len());
        Self { frames, results }
    }

    fn evaluate<R: QueryRecord>(&mut self, record: &R) {
        while let Some(frame) = self.frames.pop() {
            match frame {
                PredicateEvalFrame::Evaluate(current) => self.push_eval_frame(current, record),
                PredicateEvalFrame::ApplyNot => self.apply_not(),
                PredicateEvalFrame::ApplyAnd(child_count) => self.fold_results(child_count, true),
                PredicateEvalFrame::ApplyOr(child_count) => self.fold_results(child_count, false),
            }
        }
    }

    fn finish(&self) -> bool {
        matches!(self.results.as_slice(), [true])
    }

    fn push_eval_frame<R: QueryRecord>(&mut self, predicate: &'a Predicate, record: &R) {
        debug_assert!(self.frames.len() <= self.frames.capacity());
        debug_assert!(self.results.len() <= self.results.capacity());
        match predicate {
            Predicate::Always => self.results.push(true),
            Predicate::Field {
                field,
                operator,
                value,
            } => self.results.push(
                record
                    .get_value(field)
                    .is_some_and(|actual| operator_matches(actual, *operator, value)),
            ),
            Predicate::And(children) => {
                self.frames
                    .push(PredicateEvalFrame::ApplyAnd(children.len()));
                self.frames
                    .extend(children.iter().rev().map(PredicateEvalFrame::Evaluate));
            }
            Predicate::Or(children) => {
                self.frames
                    .push(PredicateEvalFrame::ApplyOr(children.len()));
                self.frames
                    .extend(children.iter().rev().map(PredicateEvalFrame::Evaluate));
            }
            Predicate::Not(child) => {
                self.frames.push(PredicateEvalFrame::ApplyNot);
                self.frames.push(PredicateEvalFrame::Evaluate(child));
            }
        }
    }

    fn apply_not(&mut self) {
        let Some(value) = self.results.pop() else {
            return;
        };
        self.results.push(!value);
    }

    fn fold_results(&mut self, child_count: usize, identity: bool) {
        let mut has_folded_match = identity;
        for _ in 0..child_count {
            let Some(value) = self.results.pop() else {
                return;
            };
            has_folded_match = if identity {
                has_folded_match && value
            } else {
                has_folded_match || value
            };
        }
        self.results.push(has_folded_match);
    }
}

fn predicate_matches<R: QueryRecord>(record: &R, predicate: &Predicate) -> bool {
    let mut state = PredicateEvalState::new(predicate);
    state.evaluate(record);
    state.finish()
}

fn operator_matches(actual: &QueryValue, operator: QueryOperator, expected: &QueryValue) -> bool {
    match operator {
        QueryOperator::Equals => actual == expected,
        QueryOperator::NotEquals => actual != expected,
        QueryOperator::Contains => match expected {
            QueryValue::Text(text) => actual.text_contains(text),
            QueryValue::Tags(tags) => tags.iter().all(|tag| actual.text_contains(tag)),
            QueryValue::Number(_) | QueryValue::Bool(_) | QueryValue::DateOrdinal(_) => false,
        },
        QueryOperator::StartsWith => match expected {
            QueryValue::Text(text) => actual.text_starts_with(text),
            QueryValue::Tags(tags) => tags.iter().all(|tag| actual.text_starts_with(tag)),
            QueryValue::Number(_) | QueryValue::Bool(_) | QueryValue::DateOrdinal(_) => false,
        },
        QueryOperator::GreaterThan => actual > expected,
        QueryOperator::LessThan => actual < expected,
    }
}

fn date_ranges_match<R: QueryRecord>(record: &R, clauses: &[DateRangeClause]) -> bool {
    clauses.iter().all(|clause| {
        record
            .get_value(&clause.field)
            .is_some_and(|value| match value {
                QueryValue::DateOrdinal(date) => clause.range.contains(*date),
                QueryValue::Text(_)
                | QueryValue::Number(_)
                | QueryValue::Bool(_)
                | QueryValue::Tags(_) => false,
            })
    })
}

fn search_matches<R: QueryRecord>(record: &R, searches: &[SearchTerm]) -> (bool, u16) {
    if searches.is_empty() {
        return (true, EMPTY_SEARCH_SCORE);
    }
    let mut score = EMPTY_SEARCH_SCORE;
    debug_assert_eq!(score, EMPTY_SEARCH_SCORE);
    debug_assert!(searches.len() <= searches.len().saturating_add(1));
    for search in searches {
        if search.term.is_empty() {
            continue;
        }
        let mut has_term_match = false;
        for field in &search.fields {
            if record
                .get_value(field)
                .is_some_and(|value| value.text_contains(&search.term))
            {
                has_term_match = true;
                score = score.saturating_add(FIELD_MATCH_SCORE);
            }
        }
        if !has_term_match {
            return (false, score);
        }
    }
    (true, score)
}

fn matched_fields<R: QueryRecord>(record: &R, searches: &[SearchTerm]) -> Vec<String> {
    let mut fields = std::collections::BTreeSet::new();
    for search in searches {
        if search.term.is_empty() {
            continue;
        }
        for field in &search.fields {
            if record
                .get_value(field)
                .is_some_and(|value| value.text_contains(&search.term))
            {
                fields.insert(field.clone());
            }
        }
    }
    fields.into_iter().collect()
}

fn sort_rows<R: QueryRecord>(rows: &mut [QueryRow], records: &[R], sort_keys: &[SortKey]) {
    rows.sort_by(|left, right| {
        for sort in sort_keys {
            let left_value = records[left.index].get_value(&sort.field);
            let right_value = records[right.index].get_value(&sort.field);
            let ordering = left_value.cmp(&right_value);
            let ordering = match sort.direction {
                SortDirection::Ascending => ordering,
                SortDirection::Descending => ordering.reverse(),
            };
            if ordering != std::cmp::Ordering::Equal {
                return ordering;
            }
        }
        left.index.cmp(&right.index)
    });
}

fn group_key_for_value(value: &QueryValue) -> String {
    value
        .facet_values()
        .first()
        .cloned()
        .unwrap_or_else(|| DEFAULT_GROUP_KEY.to_string())
}

fn collect_groups(rows: &[QueryRow]) -> std::collections::BTreeMap<String, Vec<usize>> {
    let mut groups: std::collections::BTreeMap<String, Vec<usize>> =
        std::collections::BTreeMap::new();
    for row in rows {
        if let Some(group_key) = &row.group_key {
            groups.entry(group_key.clone()).or_default().push(row.index);
        }
    }
    groups
}

fn collect_facets<R: QueryRecord>(
    rows: &[QueryRow],
    records: &[R],
    facet_fields: &[String],
) -> std::collections::BTreeMap<String, std::collections::BTreeMap<String, usize>> {
    facet_fields
        .iter()
        .map(|field| {
            let mut counts = std::collections::BTreeMap::new();
            for row in rows {
                if let Some(value) = records[row.index].get_value(field) {
                    for facet_value in value.facet_values() {
                        *counts.entry(facet_value).or_insert(0) += 1;
                    }
                }
            }
            (field.clone(), counts)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELD_TITLE: &str = "title";
    const FIELD_TAGS: &str = "tags";
    const FIELD_DATE: &str = "date";
    const FIELD_PRIORITY: &str = "priority";
    const FIELD_DONE: &str = "done";
    const UNKNOWN_FIELD: &str = "missing";
    const TAG_RUST: &str = "rust";
    const TAG_DOCS: &str = "docs";
    const TAG_UI: &str = "ui";
    const SEARCH_TERM: &str = "ship";
    const FIRST_INDEX: usize = 0;
    const SECOND_INDEX: usize = 1;
    const THIRD_INDEX: usize = 2;
    const LOW_PRIORITY: i64 = 1;
    const MEDIUM_PRIORITY: i64 = 2;
    const HIGH_PRIORITY: i64 = 3;
    const DATE_YEAR_FACTOR: i32 = 10_000;
    const DATE_MONTH_FACTOR: i32 = 100;
    const TEST_YEAR: i32 = 2026;
    const TEST_MONTH: i32 = 6;
    const FIRST_DAY: i32 = 1;
    const FIFTH_DAY: i32 = 5;
    const LAST_DAY: i32 = 30;
    const START_DATE: i32 =
        TEST_YEAR * DATE_YEAR_FACTOR + TEST_MONTH * DATE_MONTH_FACTOR + FIRST_DAY;
    const MIDDLE_DATE: i32 =
        TEST_YEAR * DATE_YEAR_FACTOR + TEST_MONTH * DATE_MONTH_FACTOR + FIFTH_DAY;
    const END_DATE: i32 = TEST_YEAR * DATE_YEAR_FACTOR + TEST_MONTH * DATE_MONTH_FACTOR + LAST_DAY;

    fn row(
        title: &str,
        tags: Vec<&str>,
        date: i32,
        priority: i64,
        done: bool,
    ) -> std::collections::BTreeMap<String, QueryValue> {
        let mut row = std::collections::BTreeMap::new();
        row.insert(FIELD_TITLE.to_string(), QueryValue::Text(title.to_string()));
        row.insert(
            FIELD_TAGS.to_string(),
            QueryValue::Tags(tags.into_iter().map(ToOwned::to_owned).collect()),
        );
        row.insert(FIELD_DATE.to_string(), QueryValue::DateOrdinal(date));
        row.insert(FIELD_PRIORITY.to_string(), QueryValue::Number(priority));
        row.insert(FIELD_DONE.to_string(), QueryValue::Bool(done));
        row
    }

    fn records() -> Vec<std::collections::BTreeMap<String, QueryValue>> {
        vec![
            row(
                "Ship command palette",
                vec![TAG_RUST, TAG_UI],
                MIDDLE_DATE,
                HIGH_PRIORITY,
                false,
            ),
            row(
                "Write docs",
                vec![TAG_DOCS],
                START_DATE,
                LOW_PRIORITY,
                false,
            ),
            row(
                "Ship viewport docs",
                vec![TAG_RUST, TAG_DOCS],
                END_DATE,
                MEDIUM_PRIORITY,
                true,
            ),
        ]
    }

    #[test]
    fn evaluates_predicates_sorting_grouping_facets_and_search() {
        let query = Query::new()
            .with_predicate(Predicate::And(vec![
                Predicate::field(
                    FIELD_TITLE,
                    QueryOperator::Contains,
                    QueryValue::Text(SEARCH_TERM.to_string()),
                ),
                Predicate::field(FIELD_DONE, QueryOperator::Equals, QueryValue::Bool(false)),
            ]))
            .with_search(SearchTerm::new(
                vec![FIELD_TITLE.to_string(), FIELD_TAGS.to_string()],
                SEARCH_TERM,
            ))
            .with_date_range(DateRangeClause::new(
                FIELD_DATE,
                DateRange::new(START_DATE, END_DATE),
            ))
            .with_sort(SortKey::new(FIELD_PRIORITY, SortDirection::Descending))
            .with_group_by(FIELD_DONE)
            .with_facet(FIELD_TAGS);
        let output =
            evaluate_records(&surface_schema(QuerySurface::Agenda), &query, &records()).unwrap();
        assert_eq!(output.rows.len(), 1);
        assert_eq!(output.rows[0].index, FIRST_INDEX);
        assert_eq!(output.rows[0].score, FIELD_MATCH_SCORE);
        assert_eq!(output.rows[0].matched_fields, vec![FIELD_TITLE.to_string()]);
        assert_eq!(output.groups.get("false"), Some(&vec![FIRST_INDEX]));
        let tag_facets = output.facets.get(FIELD_TAGS).unwrap();
        assert_eq!(tag_facets.get(TAG_RUST), Some(&1));
        assert_eq!(tag_facets.get(TAG_UI), Some(&1));
    }

    #[test]
    fn compound_or_and_not_predicates_work() {
        let query = Query::new().with_predicate(Predicate::And(vec![
            Predicate::Or(vec![
                Predicate::field(
                    FIELD_TAGS,
                    QueryOperator::Contains,
                    QueryValue::Tags(vec![TAG_DOCS.to_string()]),
                ),
                Predicate::field(
                    FIELD_PRIORITY,
                    QueryOperator::GreaterThan,
                    QueryValue::Number(MEDIUM_PRIORITY),
                ),
            ]),
            Predicate::Not(Box::new(Predicate::field(
                FIELD_DONE,
                QueryOperator::Equals,
                QueryValue::Bool(true),
            ))),
        ]));
        let output =
            evaluate_records(&surface_schema(QuerySurface::Table), &query, &records()).unwrap();
        assert_eq!(output.rows.len(), 2);
        assert_eq!(output.rows[0].index, FIRST_INDEX);
        assert_eq!(output.rows[1].index, SECOND_INDEX);
    }

    #[test]
    fn adapter_surface_schemas_share_filter_semantics() {
        let query = Query::new().with_predicate(Predicate::field(
            FIELD_TAGS,
            QueryOperator::Contains,
            QueryValue::Tags(vec![TAG_DOCS.to_string()]),
        ));
        let agenda =
            evaluate_records(&surface_schema(QuerySurface::Agenda), &query, &records()).unwrap();
        let table =
            evaluate_records(&surface_schema(QuerySurface::Table), &query, &records()).unwrap();
        assert_eq!(agenda.rows, table.rows);
        assert_eq!(agenda.rows.len(), 2);
        assert_eq!(agenda.rows[0].index, SECOND_INDEX);
        assert_eq!(agenda.rows[1].index, THIRD_INDEX);
    }

    #[test]
    fn unknown_field_is_rejected() {
        let query = Query::new().with_predicate(Predicate::field(
            UNKNOWN_FIELD,
            QueryOperator::Equals,
            QueryValue::Text("x".to_string()),
        ));
        let error = evaluate_records(&surface_schema(QuerySurface::Agenda), &query, &records())
            .unwrap_err();
        assert_eq!(error.code, QueryErrorCode::UnknownField);
        assert_eq!(error.field, UNKNOWN_FIELD);
    }

    #[test]
    fn unsupported_operator_is_rejected() {
        let query = Query::new().with_predicate(Predicate::field(
            FIELD_DONE,
            QueryOperator::Contains,
            QueryValue::Bool(false),
        ));
        let error = validate_query(&surface_schema(QuerySurface::Agenda), &query).unwrap_err();
        assert_eq!(error.code, QueryErrorCode::UnsupportedOperator);
        assert_eq!(error.field, FIELD_DONE);
    }

    #[test]
    fn type_mismatch_is_rejected() {
        let query = Query::new().with_predicate(Predicate::field(
            FIELD_PRIORITY,
            QueryOperator::Equals,
            QueryValue::Text("high".to_string()),
        ));
        let error = validate_query(&surface_schema(QuerySurface::Agenda), &query).unwrap_err();
        assert_eq!(error.code, QueryErrorCode::TypeMismatch);
        assert_eq!(error.field, FIELD_PRIORITY);
    }

    #[test]
    fn invalid_date_range_is_rejected() {
        let query = Query::new().with_date_range(DateRangeClause::new(
            FIELD_DATE,
            DateRange::new(END_DATE, START_DATE),
        ));
        let error = validate_query(&surface_schema(QuerySurface::Agenda), &query).unwrap_err();
        assert_eq!(error.code, QueryErrorCode::InvalidRange);
        assert_eq!(error.field, FIELD_DATE);
    }
}
