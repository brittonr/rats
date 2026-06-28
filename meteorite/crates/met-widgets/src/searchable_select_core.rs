//! Pure searchable-select decision helpers ported from Seaglass.

const MAX_OPTION_COUNT: usize = 10_000;
const MAX_SEARCH_TERM_BYTES: usize = 1_000;

/// Pure dropdown visibility decision for a searchable select shell.
pub fn should_show_dropdown(is_open: bool, is_disabled: bool) -> bool {
    is_open && !is_disabled
}

/// Pure searchable-select filtering over explicit option facts.
pub fn filter_options(options: &[String], search_term: &str) -> Vec<String> {
    debug_assert!(options.len() <= MAX_OPTION_COUNT);
    debug_assert!(search_term.len() <= MAX_SEARCH_TERM_BYTES);

    if search_term.is_empty() {
        return options.to_vec();
    }

    let search_lower = search_term.to_lowercase();
    let mut results: Vec<String> =
        options.iter().filter(|option| option.to_lowercase().contains(&search_lower)).cloned().collect();
    results.sort_by_key(|option| option.to_lowercase() != search_lower);
    results
}

/// Pure Enter-key selection decision for the current filtered options.
pub fn preferred_enter_selection(filtered_options: &[String], typed_value: &str) -> Option<String> {
    debug_assert!(filtered_options.len() <= MAX_OPTION_COUNT);
    debug_assert!(typed_value.len() <= MAX_SEARCH_TERM_BYTES);

    let typed_lower = typed_value.to_lowercase();
    if let Some(exact_match) = filtered_options.iter().find(|option| option.to_lowercase() == typed_lower) {
        return Some(exact_match.clone());
    }

    filtered_options.first().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn dropdown_visibility_allows_open_enabled_select() {
        assert!(should_show_dropdown(true, false));
    }

    #[test]
    fn dropdown_visibility_rejects_disabled_select() {
        assert!(!should_show_dropdown(true, true));
    }

    #[test]
    fn filter_exact_match_sorts_first() {
        let options = opts(&["Trim", "TrimEnd", "TrimStart"]);
        let result = filter_options(&options, "Trim");
        assert_eq!(result[0], "Trim", "exact match must be first");
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn filter_exact_match_case_insensitive() {
        let options = opts(&["ValueMap", "ValueMapExpr"]);
        let result = filter_options(&options, "valuemap");
        assert_eq!(result[0], "ValueMap", "case-insensitive exact match must be first");
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn filter_no_exact_match_preserves_order() {
        let options = opts(&["ValueMap", "ValueMapExpr"]);
        let result = filter_options(&options, "Val");
        assert_eq!(result, vec!["ValueMap", "ValueMapExpr"]);
    }

    #[test]
    fn filter_empty_term_returns_all() {
        let options = opts(&["Alpha", "Beta", "Gamma"]);
        let result = filter_options(&options, "");
        assert_eq!(result, options);
    }

    #[test]
    fn filter_no_matches_returns_empty() {
        let options = opts(&["Trim", "Upper"]);
        let result = filter_options(&options, "xyz");
        assert!(result.is_empty());
    }

    #[test]
    fn filter_substring_match_works() {
        let options = opts(&["UpperCase", "LowerCase", "TrimEnd"]);
        let result = filter_options(&options, "case");
        assert_eq!(result, vec!["UpperCase", "LowerCase"]);
    }

    #[test]
    fn filter_empty_options_returns_empty() {
        let options = Vec::new();
        let result = filter_options(&options, "anything");
        assert!(result.is_empty());
    }

    #[test]
    fn preferred_enter_selection_prefers_case_insensitive_exact_match() {
        let options = opts(&["ValueMapExpr", "ValueMap"]);
        let selection = preferred_enter_selection(&options, "valuemap");
        assert_eq!(selection.as_deref(), Some("ValueMap"));
    }

    #[test]
    fn preferred_enter_selection_falls_back_to_first_option() {
        let options = opts(&["TrimStart", "TrimEnd"]);
        let selection = preferred_enter_selection(&options, "Trim");
        assert_eq!(selection.as_deref(), Some("TrimStart"));
    }

    #[test]
    fn preferred_enter_selection_returns_none_without_options() {
        let options = Vec::new();
        let selection = preferred_enter_selection(&options, "Trim");
        assert!(selection.is_none());
    }
}
