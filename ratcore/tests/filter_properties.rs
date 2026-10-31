use ratcore::query::{
    DateRange, DateRangeClause, Predicate, Query, QueryOperator, QuerySurface, QueryValue,
    SearchTerm, SortDirection, SortKey, evaluate_records, surface_schema,
};
use std::collections::{BTreeMap, BTreeSet};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
const TITLES: &[&str] = &["ship docs", "Ship viewport", "中文", "éclair", "rust build"];
const TAGS: &[&str] = &["docs", "rust", "ui", "中文"];

type Record = BTreeMap<String, QueryValue>;

fn random_record(rng: &mut Rng) -> Record {
    let mut record = BTreeMap::new();
    record.insert(
        "title".into(),
        QueryValue::Text(TITLES[rng.below(TITLES.len())].into()),
    );
    let tags: Vec<String> = (0..rng.below(3))
        .map(|_| TAGS[rng.below(TAGS.len())].to_string())
        .collect();
    record.insert("tags".into(), QueryValue::Tags(tags));
    record.insert(
        "date".into(),
        QueryValue::DateOrdinal(20_260_601 + rng.below(30) as i32),
    );
    record.insert(
        "priority".into(),
        QueryValue::Number(1 + rng.below(3) as i64),
    );
    record.insert("done".into(), QueryValue::Bool(rng.below(2) == 0));
    record
}

fn random_predicate(rng: &mut Rng, depth: usize) -> Predicate {
    if depth == 0 || rng.below(3) != 0 {
        let (field, op, value) = match rng.below(6) {
            0 => (
                "title",
                QueryOperator::Contains,
                QueryValue::Text(
                    TITLES[rng.below(TITLES.len())]
                        .split(' ')
                        .next()
                        .unwrap()
                        .to_string(),
                ),
            ),
            1 => (
                "title",
                QueryOperator::StartsWith,
                QueryValue::Text(
                    TITLES[rng.below(TITLES.len())]
                        .chars()
                        .take(1)
                        .collect::<String>(),
                ),
            ),
            2 => (
                "tags",
                QueryOperator::Contains,
                QueryValue::Tags(vec![TAGS[rng.below(TAGS.len())].to_string()]),
            ),
            3 => (
                "priority",
                if rng.below(2) == 0 {
                    QueryOperator::GreaterThan
                } else {
                    QueryOperator::Equals
                },
                QueryValue::Number(1 + rng.below(3) as i64),
            ),
            4 => (
                "done",
                QueryOperator::Equals,
                QueryValue::Bool(rng.below(2) == 0),
            ),
            _ => (
                "date",
                QueryOperator::LessThan,
                QueryValue::DateOrdinal(20_260_615),
            ),
        };
        return Predicate::field(field, op, value);
    }
    match rng.below(3) {
        0 => Predicate::And(
            (0..1 + rng.below(3))
                .map(|_| random_predicate(rng, depth - 1))
                .collect(),
        ),
        1 => Predicate::Or(
            (0..1 + rng.below(3))
                .map(|_| random_predicate(rng, depth - 1))
                .collect(),
        ),
        _ => Predicate::Not(Box::new(random_predicate(rng, depth - 1))),
    }
}

fn text_contains(value: &str, needle: &str) -> bool {
    value.to_lowercase().contains(&needle.to_lowercase())
}
fn text_starts(value: &str, prefix: &str) -> bool {
    value.to_lowercase().starts_with(&prefix.to_lowercase())
}
fn tags_contain(tags: &[String], wanted: &[String]) -> bool {
    wanted.iter().all(|want| {
        tags.iter()
            .any(|tag| tag.to_lowercase() == want.to_lowercase())
    })
}

/// Independent predicate evaluation with the documented operator semantics.
fn matches(record: &Record, predicate: &Predicate) -> bool {
    match predicate {
        Predicate::Always => true,
        Predicate::And(children) => children.iter().all(|child| matches(record, child)),
        Predicate::Or(children) => children.iter().any(|child| matches(record, child)),
        Predicate::Not(child) => !matches(record, child),
        Predicate::Field {
            field,
            operator,
            value,
        } => {
            let Some(actual) = record.get(field) else {
                return false;
            };
            if actual.field_type() != value.field_type() {
                return false;
            }
            match (operator, actual, value) {
                (QueryOperator::Equals, actual, expected) => actual == expected,
                (QueryOperator::NotEquals, actual, expected) => actual != expected,
                (QueryOperator::Contains, QueryValue::Text(text), QueryValue::Text(needle)) => {
                    text_contains(text, needle)
                }
                (QueryOperator::Contains, QueryValue::Tags(tags), QueryValue::Tags(wanted)) => {
                    tags_contain(tags, wanted)
                }
                (QueryOperator::StartsWith, QueryValue::Text(text), QueryValue::Text(prefix)) => {
                    text_starts(text, prefix)
                }
                (QueryOperator::GreaterThan, actual, expected) => actual > expected,
                (QueryOperator::LessThan, actual, expected) => actual < expected,
                _ => false,
            }
        }
    }
}

#[test]
fn inclusion_grouping_facets_and_order_match_a_reference() {
    let mut failures = Vec::new();
    for seed in 1..=400u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let records: Vec<Record> = (0..rng.below(12))
            .map(|_| random_record(&mut rng))
            .collect();
        let predicate = random_predicate(&mut rng, 3);
        let search = if rng.below(2) == 0 {
            None
        } else {
            Some(SearchTerm::new(
                vec!["title".into(), "tags".into()],
                TITLES[rng.below(TITLES.len())].split(' ').next().unwrap(),
            ))
        };
        let sort_field = ["priority", "date", "title"][rng.below(3)];
        let direction = if rng.below(2) == 0 {
            SortDirection::Ascending
        } else {
            SortDirection::Descending
        };
        let group_field = ["done", "priority", "title"][rng.below(3)];
        let facet_field = "tags";
        let mut query = Query::new()
            .with_predicate(predicate.clone())
            .with_sort(SortKey::new(sort_field, direction))
            .with_group_by(group_field)
            .with_facet(facet_field);
        if let Some(search) = &search {
            query = query.with_search(search.clone());
        }
        let date_range = if rng.below(2) == 0 {
            None
        } else {
            let (start, end) = (
                20_260_601 + rng.below(15) as i32,
                20_260_601 + 15 + rng.below(15) as i32,
            );
            let clause = DateRangeClause::new("date", DateRange::new(start, end));
            query = query.with_date_range(clause.clone());
            Some((start, end))
        };
        let output = evaluate_records(&surface_schema(QuerySurface::Agenda), &query, &records)
            .expect("accepted query");

        // Inclusion: predicate AND every search term AND the date range.
        let expected: BTreeSet<usize> = records
            .iter()
            .enumerate()
            .filter(|(_, record)| matches(record, &predicate))
            .filter(|(_, record)| {
                search.as_ref().is_none_or(|term| {
                    let needle = term.term.to_lowercase();
                    ["title", "tags"]
                        .iter()
                        .any(|field| match record.get(*field) {
                            Some(QueryValue::Text(text)) => text.to_lowercase().contains(&needle),
                            Some(QueryValue::Tags(tags)) => {
                                tags.iter().any(|tag| tag.to_lowercase().contains(&needle))
                            }
                            _ => false,
                        })
                })
            })
            .filter(|(_, record)| {
                date_range.is_none_or(|(start, end)| match record.get("date") {
                    Some(QueryValue::DateOrdinal(date)) => *date >= start && *date <= end,
                    _ => false,
                })
            })
            .map(|(index, _)| index)
            .collect();
        let actual: BTreeSet<usize> = output.rows.iter().map(|row| row.index).collect();
        if actual != expected {
            failures.push(format!(
                "seed {seed}: included {actual:?}, expected {expected:?}"
            ));
            continue;
        }
        // Groups partition the included rows.
        let mut grouped: Vec<usize> = output.groups.values().flatten().copied().collect();
        grouped.sort_unstable();
        let mut included: Vec<usize> = actual.iter().copied().collect();
        included.sort_unstable();
        if grouped != included {
            failures.push(format!(
                "seed {seed}: groups {grouped:?} do not partition {included:?}"
            ));
        }
        // Facets count each tag once per included record.
        let mut expected_facets: BTreeMap<String, usize> = BTreeMap::new();
        for index in &actual {
            if let Some(QueryValue::Tags(tags)) = records[*index].get(facet_field) {
                for tag in tags.iter().collect::<BTreeSet<_>>() {
                    *expected_facets.entry(tag.clone()).or_default() += 1;
                }
            }
        }
        let actual_facets: BTreeMap<String, usize> = output
            .facets
            .get(facet_field)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect();
        if actual_facets != expected_facets {
            failures.push(format!(
                "seed {seed}: facets {actual_facets:?}, expected {expected_facets:?}"
            ));
        }
        // Rows are ordered by the sort key.
        let key = |index: usize| records[index].get(sort_field).cloned();
        for pair in output.rows.windows(2) {
            let (left, right) = (key(pair[0].index), key(pair[1].index));
            let ordered = match (&left, &right, direction) {
                (Some(left), Some(right), SortDirection::Ascending) => left <= right,
                (Some(left), Some(right), SortDirection::Descending) => left >= right,
                _ => true,
            };
            if !ordered {
                failures.push(format!(
                    "seed {seed}: {left:?} then {right:?} is not {direction:?}"
                ));
                break;
            }
        }
    }
    assert!(failures.is_empty());
}
