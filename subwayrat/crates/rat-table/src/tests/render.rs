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
    assert_eq!(table.get_visible_columns(20), vec![("Name", 20)]);
    assert!(table.get_visible_columns(0).is_empty());
}

fn render_reference_full_table(
    table: &crate::DataTable,
    width: u16,
    height: u16,
    block: Option<ratatui::widgets::Block>,
    style: &crate::DataTableStyle,
) -> ratatui::buffer::Buffer {
    let backend = ratatui::backend::TestBackend::new(width, height);
    let mut terminal = ratatui::Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|frame| {
            let area = frame.area();
            let render_area = if let Some(block) = block.clone() {
                let inner = block.inner(area);
                frame.render_widget(block, area);
                inner
            } else {
                area
            };
            if table.columns.is_empty() {
                let rows: Vec<ratatui::widgets::Row> = Vec::new();
                let constraints: Vec<ratatui::layout::Constraint> = Vec::new();
                frame.render_widget(ratatui::widgets::Table::new(rows, constraints), render_area);
                return;
            }
            let visible_columns = table.get_visible_columns(render_area.width);
            if visible_columns.is_empty() {
                let rows: Vec<ratatui::widgets::Row> = Vec::new();
                let constraints: Vec<ratatui::layout::Constraint> = Vec::new();
                frame.render_widget(ratatui::widgets::Table::new(rows, constraints), render_area);
                return;
            }
            let constraints: Vec<ratatui::layout::Constraint> = visible_columns
                .iter()
                .map(|(_, w)| {
                    ratatui::layout::Constraint::Length(w.saturating_add(style.column_spacing))
                })
                .collect();
            let header_cells: Vec<ratatui::widgets::Cell> = visible_columns
                .iter()
                .map(|(col_name, w)| {
                    let display_name = crate::truncate_cell(col_name, *w, &style.truncation_suffix);
                    ratatui::widgets::Cell::from(display_name).style(style.header_style)
                })
                .collect();
            let header_row = ratatui::widgets::Row::new(header_cells);
            let data_rows: Vec<ratatui::widgets::Row> = table
                .rows
                .iter()
                .enumerate()
                .map(|(row_idx, row_data)| {
                    let cells: Vec<ratatui::widgets::Cell> = visible_columns
                        .iter()
                        .enumerate()
                        .map(|(visible_idx, (_, w))| {
                            let col_idx = table.scroll_col.get() as usize + visible_idx;
                            let cell_content = row_data.get(col_idx).map_or("", String::as_str);
                            let display_content =
                                crate::truncate_cell(cell_content, *w, &style.truncation_suffix);
                            let cell_style = if row_idx == table.selected_row.get() as usize {
                                style.selected_style
                            } else {
                                style.normal_style
                            };
                            ratatui::widgets::Cell::from(display_content).style(cell_style)
                        })
                        .collect();
                    ratatui::widgets::Row::new(cells)
                })
                .collect();
            let widget = ratatui::widgets::Table::new(data_rows, constraints).header(header_row);
            let mut state = ratatui::widgets::TableState::new();
            if !table.rows.is_empty() {
                state.select(Some(table.selected_row.get() as usize));
            }
            frame.render_stateful_widget(widget, render_area, &mut state);
        })
        .expect("draw reference");
    terminal.backend().buffer().clone()
}

fn render_actual(
    table: &crate::DataTable,
    width: u16,
    height: u16,
    block: Option<ratatui::widgets::Block>,
    style: &crate::DataTableStyle,
) -> ratatui::buffer::Buffer {
    let backend = ratatui::backend::TestBackend::new(width, height);
    let mut terminal = ratatui::Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|frame| table.render(frame, frame.area(), block.clone(), style))
        .expect("draw actual");
    terminal.backend().buffer().clone()
}

fn sample_large_table(row_count: usize) -> crate::DataTable {
    let columns = (0..6).map(|c| format!("column-{c}")).collect();
    let rows = (0..row_count)
        .map(|r| (0..6).map(|c| format!("r{r:04}-c{c}")).collect())
        .collect();
    crate::DataTable::new(columns, rows)
}

#[test]
fn viewport_render_matches_full_table_at_top_middle_and_bottom() {
    let style = crate::DataTableStyle::default();
    let mut table = sample_large_table(200);
    for target_row in [0usize, 1, 15, 36, 37, 38, 100, 198, 199] {
        table.selected_row = crate::TableRowIndex::from_zero_based(target_row as u64);
        let block = Some(ratatui::widgets::Block::bordered().title("Table"));
        let actual = render_actual(&table, 120, 40, block.clone(), &style);
        let expected = render_reference_full_table(&table, 120, 40, block, &style);
        assert_eq!(actual, expected, "mismatch at selected_row={target_row}");
    }
}

#[test]
fn viewport_render_matches_full_table_for_edge_heights_and_empty_tables() {
    let style = crate::DataTableStyle::default();
    let mut table = sample_large_table(50);
    for (width, height, selected) in [
        (0, 0, 0),
        (40, 0, 0),
        (40, 1, 0),
        (40, 1, 25),
        (40, 2, 0),
        (40, 2, 25),
        (40, 2, 49),
        (40, 3, 0),
        (40, 3, 49),
        (120, 60, 10),
    ] {
        table.selected_row = crate::TableRowIndex::from_zero_based(selected);
        let actual = render_actual(&table, width, height, None, &style);
        let expected = render_reference_full_table(&table, width, height, None, &style);
        assert_eq!(
            actual, expected,
            "mismatch at {width}x{height} selected={selected}"
        );
    }

    let empty_rows = crate::DataTable::new(vec!["A".into(), "B".into()], vec![]);
    assert_eq!(
        render_actual(&empty_rows, 40, 10, None, &style),
        render_reference_full_table(&empty_rows, 40, 10, None, &style)
    );

    let empty_cols = crate::DataTable::new(vec![], vec![]);
    assert_eq!(
        render_actual(&empty_cols, 40, 10, None, &style),
        render_reference_full_table(&empty_cols, 40, 10, None, &style)
    );
}

#[test]
fn viewport_render_matches_full_table_with_horizontal_scroll() {
    let style = crate::DataTableStyle::default();
    let mut table = sample_large_table(100);
    table.scroll_right();
    table.scroll_right();
    table.selected_row = crate::TableRowIndex::from_zero_based(73);
    let actual = render_actual(&table, 40, 12, None, &style);
    let expected = render_reference_full_table(&table, 40, 12, None, &style);
    assert_eq!(actual, expected);
}

#[test]
fn viewport_render_matches_full_table_for_narrow_overflow_and_truncation() {
    let style = crate::DataTableStyle::default();
    let table = crate::DataTable::new(
        vec!["ColA".into(), "ColB".into(), "ColC".into()],
        vec![
            vec!["alpha-very-long-value".into(), "beta".into(), "line1\nline2".into()],
            vec!["日本語テスト".into(), "gamma".into(), "delta".into()],
        ],
    )
    .with_max_cell_width(10);

    for width in [1u16, 4, 10, 12, 16, 20, 22, 30] {
        let actual = render_actual(&table, width, 5, None, &style);
        let expected = render_reference_full_table(&table, width, 5, None, &style);
        assert_eq!(actual, expected, "mismatch at narrow width={width}");
    }
}
