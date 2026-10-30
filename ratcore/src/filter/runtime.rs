use super::*;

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
    /// Search score from distinct matching fields within each search term.
    /// Repeating a field name in one term does not increase its score.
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
    /// Facet field to matched-record counts per value. Repeated tags in one
    /// record contribute only once to that tag's count.
    pub facets: std::collections::BTreeMap<String, std::collections::BTreeMap<String, usize>>,
}

/// Evaluates records with a schema-backed structured query.
///
/// A field predicate does not match a record value of the wrong type, including
/// `NotEquals` predicates. Wrong-typed values are treated as absent for search,
/// sorting, grouping, and facets; records are not otherwise schema-validated.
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
    let searches = matching::prepare_searches(schema, &query.search_terms);
    let group_by = query.group_by.as_deref().map(|field| {
        (
            field,
            schema
                .field(field)
                .expect("validated group field")
                .value_type,
        )
    });
    let mut rows = Vec::with_capacity(records.len());
    debug_assert!(rows.capacity() >= records.len());
    debug_assert!(rows.len() <= records.len());
    for (index, record) in records.iter().enumerate() {
        if !matching::predicate_matches(record, &query.predicate) {
            continue;
        }
        if !matching::date_ranges_match(record, &query.date_ranges) {
            continue;
        }
        let (search_matches, score) = matching::search_matches(record, &searches);
        if !search_matches {
            continue;
        }
        let group_key = group_by
            .and_then(|(field, expected_type)| typed_record_value(record, field, expected_type))
            .map(group_key_for_value);
        rows.push(QueryRow {
            index,
            score,
            matched_fields: matching::matched_fields(record, &searches),
            group_key,
        });
    }
    debug_assert!(rows.len() <= records.len());
    debug_assert!(rows.iter().all(|row| row.index < records.len()));
    sort_rows(schema, &mut rows, records, &query.sort_keys);
    Ok(QueryEvaluation {
        groups: collect_groups(&rows),
        facets: collect_facets(schema, &rows, records, &query.facets),
        rows,
    })
}

fn sort_rows<R: QueryRecord>(
    schema: &QuerySchema,
    rows: &mut [QueryRow],
    records: &[R],
    sort_keys: &[SortKey],
) {
    if rows.len() < 2 || sort_keys.is_empty() {
        return;
    }
    let typed_sort_keys: Vec<_> = sort_keys
        .iter()
        .map(|sort| {
            (
                sort,
                schema
                    .field(&sort.field)
                    .expect("validated sort field")
                    .value_type,
            )
        })
        .collect();
    rows.sort_by(|left, right| {
        for &(sort, expected_type) in &typed_sort_keys {
            let left_value = typed_record_value(&records[left.index], &sort.field, expected_type);
            let right_value = typed_record_value(&records[right.index], &sort.field, expected_type);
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
    schema: &QuerySchema,
    rows: &[QueryRow],
    records: &[R],
    facet_fields: &[String],
) -> std::collections::BTreeMap<String, std::collections::BTreeMap<String, usize>> {
    facet_fields
        .iter()
        .map(|field| {
            let expected_type = schema
                .field(field)
                .expect("validated facet field")
                .value_type;
            let mut counts = std::collections::BTreeMap::new();
            for row in rows {
                if let Some(value) = typed_record_value(&records[row.index], field, expected_type) {
                    let mut facet_values = value.facet_values();
                    if facet_values.len() > 1 {
                        facet_values.sort_unstable();
                        facet_values.dedup();
                    }
                    for facet_value in facet_values {
                        *counts.entry(facet_value).or_insert(0) += 1;
                    }
                }
            }
            (field.clone(), counts)
        })
        .collect()
}
