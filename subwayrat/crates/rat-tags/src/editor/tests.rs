#[test]
fn type_to_filter() {
    let mut state = super::State::new(vec![
        "work".to_string(),
        "personal".to_string(),
        "workout".to_string(),
    ]);
    super::handle_action(&mut state, super::Action::TypeChar('w'));
    super::handle_action(&mut state, super::Action::TypeChar('o'));
    assert!(state.popup_visible);
    assert_eq!(state.popup_items, vec!["work", "workout"]);
}

#[test]
fn accept_suggestion() {
    let mut state = super::State::new(vec!["work".to_string()]);
    super::handle_action(&mut state, super::Action::TypeChar('w'));
    super::handle_action(&mut state, super::Action::AcceptSuggestion);
    assert_eq!(state.tags, vec!["work"]);
    assert!(state.input.is_empty());
}

#[test]
fn a_closed_popup_does_not_accept_its_hidden_suggestion() {
    let mut state = super::State::new(vec!["work".to_string()]);
    super::handle_action(&mut state, super::Action::TypeChar('w'));
    super::handle_action(&mut state, super::Action::Close);
    assert!(!state.popup_visible);

    super::handle_action(&mut state, super::Action::AcceptSuggestion);

    assert!(
        state.tags.is_empty(),
        "accepted a suggestion nobody could see"
    );
    assert_eq!(state.input, "w");
}

#[test]
fn accepts_manual_input() {
    let mut state = super::State::new(Vec::new());
    state.input = "newtag".to_string();
    super::handle_action(&mut state, super::Action::AcceptInput);
    assert_eq!(state.tags, vec!["newtag"]);
}

#[test]
fn backspace_empty_removes_last() {
    let mut state = super::State::new(Vec::new());
    state.tags = vec!["a".to_string(), "b".to_string()];
    super::handle_action(&mut state, super::Action::Backspace);
    assert_eq!(state.tags, vec!["a"]);
}
