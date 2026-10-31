#[test]
fn visible_columns_respects_scroll_and_width() {
    let table = crate::DataTable::new(
        vec![
            "AAAAAAAAAA".to_string(),
            "BBBBBBBBBB".to_string(),
            "CCCCCCCCCC".to_string(),
        ],
        vec![vec![
            "1234567890".to_string(),
            "1234567890".to_string(),
            "1234567890".to_string(),
        ]],
    );

    let visible = table.get_visible_columns(200);
    assert_eq!(visible.len(), 3);

    let visible = table.get_visible_columns(15);
    assert_eq!(visible.len(), 1);
}

#[test]
fn first_column_wider_than_the_area_is_clipped_not_dropped() {
    let table = crate::DataTable::new(vec!["Name".to_string()], vec![vec!["x".repeat(30)]]);

    // The column is 30 cells wide: with 20 available it shows clipped to 20,
    // rather than leaving the table blank.
    assert_eq!(
        table.get_visible_columns(20),
        vec![("Name".to_string(), 20)]
    );
    assert!(table.get_visible_columns(0).is_empty());
}
