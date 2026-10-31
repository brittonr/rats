//! Pure mobile search projection.

use super::base::*;

const STATE_COLLAPSED: &str = "collapsed";
const STATE_FOCUSED: &str = "focused";
const RECENT_PREFIX: &str = "recent:";
const DIAG_STALE_SUGGESTION: &str = "suggestion belongs to an older query";
const DIAG_DUPLICATE_RESULT: &str = "search result identifiers are duplicated";
const DIAG_QUERY_POLICY: &str = "query violates configured search policy";
const DIAG_EMPTY_SUBMIT: &str = "empty submit is disabled";
const DIAG_KEYBOARD_COVER: &str = "keyboard covers suggestion list";
const SEARCH_HEIGHT_PX: u32 = 56;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuggestionSpec {
    pub id: String,
    pub label: String,
    pub query: String,
}

impl SuggestionSpec {
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>, query: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            query: query.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchInput {
    pub query: String,
    pub focused: bool,
    pub suggestions: Vec<SuggestionSpec>,
    pub recent_queries: Vec<String>,
    pub selected_id: Option<String>,
    pub min_query_chars: u32,
    pub max_query_chars: u32,
    pub allow_empty_submit: bool,
    pub keyboard_top_px: u32,
    pub list_bottom_px: u32,
}

#[must_use]
pub fn project_search(input: &SearchInput) -> Projection {
    let normalized = normalized_query(&input.query);
    let mut projection = Projection::new(
        PrimitiveKind::SearchBar,
        if input.focused { STATE_FOCUSED } else { STATE_COLLAPSED },
        Bounds {
            x_px: u32::default(),
            y_px: u32::default(),
            width_px: u32::default(),
            height_px: SEARCH_HEIGHT_PX,
        },
    );
    validate_search(input, &normalized, &mut projection);
    projection.items = search_items(input, &normalized);
    if valid_submit(input, &normalized) {
        projection.intents.push(Intent::Submit(normalized.clone()));
    }
    // Every suggestion and recent row can be chosen, not only the selected one.
    projection.intents.extend(projection.items.iter().map(|item| Intent::Select(item.id.clone())));
    if let Some(selected_id) = &input.selected_id
        && !projection.items.iter().any(|item| item.id == *selected_id)
    {
        projection.intents.push(Intent::Select(selected_id.clone()));
    }
    projection.intents.push(Intent::Cancel);
    projection
}

fn validate_search(input: &SearchInput, normalized: &str, projection: &mut Projection) {
    if input.suggestions.iter().any(|suggestion| suggestion.query != normalized) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::StaleInteraction, DIAG_STALE_SUGGESTION, None));
    }
    if duplicate_ids(input.suggestions.iter().map(|suggestion| suggestion.id.as_str())) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::DuplicateIdentifier, DIAG_DUPLICATE_RESULT, None));
    }
    if query_violates_policy(input, normalized) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::InvalidGeometry, DIAG_QUERY_POLICY, None));
    }
    if normalized.is_empty() && !input.allow_empty_submit {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::MissingRequiredSelection, DIAG_EMPTY_SUBMIT, None));
    }
    if input.keyboard_top_px != u32::default() && input.list_bottom_px > input.keyboard_top_px {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::KeyboardOccludesContent, DIAG_KEYBOARD_COVER, None));
    }
}

fn search_items(input: &SearchInput, normalized: &str) -> Vec<ItemProjection> {
    let mut items = input
        .suggestions
        .iter()
        .map(|suggestion| suggestion_item(suggestion, input.selected_id.as_deref()))
        .collect::<Vec<_>>();
    if normalized.is_empty() {
        items.extend(input.recent_queries.iter().map(recent_item));
    }
    items
}

fn suggestion_item(suggestion: &SuggestionSpec, selected_id: Option<&str>) -> ItemProjection {
    ItemProjection {
        id: suggestion.id.clone(),
        label: suggestion.label.clone(),
        role: ActionRole::Normal,
        active: selected_id == Some(suggestion.id.as_str()),
        disabled: false,
        hidden: false,
        badge: None,
        disabled_reason: None,
    }
}

fn recent_item(query: &String) -> ItemProjection {
    ItemProjection {
        id: format!("{RECENT_PREFIX}{query}"),
        label: query.clone(),
        role: ActionRole::Normal,
        active: false,
        disabled: false,
        hidden: false,
        badge: Some("recent".to_string()),
        disabled_reason: None,
    }
}

fn valid_submit(input: &SearchInput, normalized: &str) -> bool {
    if normalized.is_empty() {
        return input.allow_empty_submit;
    }
    !query_violates_policy(input, normalized)
}

fn query_violates_policy(input: &SearchInput, normalized: &str) -> bool {
    let query_len = normalized.chars().count().try_into().unwrap_or(u32::MAX);
    if query_len < input.min_query_chars && !normalized.is_empty() {
        return true;
    }
    input.max_query_chars != u32::default() && query_len > input.max_query_chars
}

fn normalized_query(query: &str) -> String {
    query.trim().to_ascii_lowercase()
}
