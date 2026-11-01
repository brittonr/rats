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

#[test]
fn the_popup_scrolls_so_the_selected_suggestion_stays_on_screen() {
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::widgets::StatefulWidget;

    let mut state = super::State::new(vec![
        "a1".to_string(),
        "a2".to_string(),
        "a3".to_string(),
        "a4".to_string(),
    ]);
    super::handle_action(&mut state, super::Action::TypeChar('a'));
    super::handle_action(&mut state, super::Action::SelectNext);
    super::handle_action(&mut state, super::Action::SelectNext);
    assert_eq!(state.popup_selected, 2);

    // Two popup rows below the input row: the selected third item has to be one of them.
    let area = Rect::new(0, 0, 20, 3);
    let mut buffer = Buffer::empty(area);
    super::Widget::new(super::Style::default()).render(area, &mut buffer, &mut state);

    let rows: Vec<String> = (0..area.height)
        .map(|y| (0..area.width).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    assert!(rows.iter().any(|row| row.starts_with("  a3")), "{rows:?}");
    assert!(!rows.iter().any(|row| row.starts_with("  a1")), "{rows:?}");
}

#[test]
fn wide_chips_do_not_hide_the_input_row() {
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::widgets::StatefulWidget;

    let mut state = super::State::new(Vec::new());
    state.tags = vec!["verylongtagname".to_string()];
    state.input = "ab".to_string();

    let area = Rect::new(0, 0, 20, 1);
    let mut buffer = Buffer::empty(area);
    super::Widget::new(super::Style::default()).render(area, &mut buffer, &mut state);

    let row: String = (0..area.width).map(|x| buffer[(x, 0)].symbol()).collect();
    assert!(row.contains("ab"), "typed text was clipped away: {row:?}");
    assert!(row.contains('▎'), "cursor was clipped away: {row:?}");
}
