use super::*;

fn snapshot(lines: &[&str], width: u32) -> SelectionTextSnapshot {
    snapshot_from_plain_lines(
        SelectionSnapshotId::new(7),
        SelectionSnapshotGeneration::new(11),
        &lines
            .iter()
            .map(|line| (*line).to_string())
            .collect::<Vec<_>>(),
        width,
    )
    .expect("valid test snapshot")
}

fn point(
    snapshot: &SelectionTextSnapshot,
    row: u32,
    cell: u32,
    affinity: BoundaryAffinity,
) -> SnapshotCellPoint {
    SnapshotCellPoint::new(
        snapshot.id(),
        snapshot.generation(),
        VisualRowIndex::new(row),
        DisplayCellBoundary::new(cell),
        affinity,
    )
}

fn linear(
    snapshot: &SelectionTextSnapshot,
    anchor: SnapshotCellPoint,
    head: SnapshotCellPoint,
) -> LinearSelection {
    let mut selection =
        LinearSelection::start(snapshot, anchor, CellClampPolicy::Reject).expect("valid anchor");
    selection
        .update(snapshot, head, CellClampPolicy::Reject)
        .expect("valid head");
    selection.finish();
    selection
}

#[test]
fn plain_snapshot_separates_grapheme_bytes_and_cells() {
    let snapshot = snapshot(&["aé界e\u{301}👩‍💻"], 20);
    let row = &snapshot.rows()[0];
    assert_eq!(row.graphemes.len(), 5);
    assert_eq!(row.graphemes[1].text(), "é");
    assert_eq!(
        row.graphemes[1].byte_end().get() - row.graphemes[1].byte_start().get(),
        2
    );
    assert_eq!(
        row.graphemes[2].cell_end().get() - row.graphemes[2].cell_start().get(),
        2
    );
    assert_eq!(row.graphemes[3].text(), "e\u{301}");
    assert_eq!(row.graphemes[4].text(), "👩‍💻");
    assert_eq!(
        snapshot.policy().as_str(),
        SelectionPolicyId::PLAIN_UNICODE_V1
    );
}

#[test]
fn soft_wrap_and_hard_break_extraction_are_exact() {
    let snapshot = snapshot(&["ab界c", "dé"], 4);
    assert_eq!(snapshot.rows().len(), 3);
    assert_eq!(snapshot.rows()[0].break_after, RowBreak::SoftWrap);
    assert_eq!(snapshot.rows()[1].break_after, RowBreak::HardBreak);

    let selection = linear(
        &snapshot,
        point(&snapshot, 0, 1, BoundaryAffinity::Before),
        point(&snapshot, 2, 2, BoundaryAffinity::After),
    );
    let extracted = extract_linear(&snapshot, &selection, CellClampPolicy::Reject)
        .expect("exact extraction")
        .expect("nonempty");
    assert_eq!(extracted.text(), "b界c\ndé");
    assert_eq!(extracted.grapheme_count, 5);
    assert_eq!(extracted.line_count, 2);
    assert_eq!(extracted.byte_count(), "b界c\ndé".len());
    assert_eq!(extracted.digest.len(), 64);
}

#[test]
fn reverse_linear_drag_matches_forward_drag() {
    let snapshot = snapshot(&["alpha", "beta"], 20);
    let start = point(&snapshot, 0, 1, BoundaryAffinity::Before);
    let end = point(&snapshot, 1, 2, BoundaryAffinity::After);
    let forward = extract_linear(
        &snapshot,
        &linear(&snapshot, start, end),
        CellClampPolicy::Reject,
    )
    .unwrap()
    .unwrap();
    let reverse = extract_linear(
        &snapshot,
        &linear(&snapshot, end, start),
        CellClampPolicy::Reject,
    )
    .unwrap()
    .unwrap();
    assert_eq!(forward, reverse);
    assert_eq!(forward.text(), "lpha\nbe");
}

#[test]
fn wide_continuation_affinity_never_bisects_grapheme() {
    let snapshot = snapshot(&["a界b"], 10);
    let before = point_to_boundary(
        &snapshot,
        point(&snapshot, 0, 2, BoundaryAffinity::Before),
        CellClampPolicy::Reject,
    )
    .unwrap();
    let after = point_to_boundary(
        &snapshot,
        point(&snapshot, 0, 2, BoundaryAffinity::After),
        CellClampPolicy::Reject,
    )
    .unwrap();
    assert_eq!(before.grapheme, GraphemeBoundary::new(1));
    assert_eq!(after.grapheme, GraphemeBoundary::new(2));
}

#[test]
fn rectangular_copy_requires_whole_wide_grapheme() {
    let snapshot = snapshot(&["a界b", "cde"], 10);
    let mut rectangle = RectangularSelection::start(
        &snapshot,
        point(&snapshot, 0, 1, BoundaryAffinity::Before),
        CellClampPolicy::Reject,
    )
    .unwrap();
    rectangle
        .update(
            &snapshot,
            point(&snapshot, 1, 3, BoundaryAffinity::After),
            CellClampPolicy::Reject,
        )
        .unwrap();
    let extracted = extract_rectangular(&snapshot, &rectangle, CellClampPolicy::Reject)
        .unwrap()
        .unwrap();
    assert_eq!(extracted.text(), "界\nde");
    assert_eq!(extracted.class, SelectionClass::Rectangular);
}

#[test]
fn selected_trailing_spaces_are_preserved() {
    let snapshot = snapshot(&["value  "], 20);
    let selection = linear(
        &snapshot,
        point(&snapshot, 0, 5, BoundaryAffinity::Before),
        point(&snapshot, 0, 7, BoundaryAffinity::After),
    );
    assert_eq!(
        extract_linear(&snapshot, &selection, CellClampPolicy::Reject)
            .unwrap()
            .unwrap()
            .text(),
        "  "
    );
}

#[test]
fn empty_selection_emits_no_text_or_clipboard_request() {
    let snapshot = snapshot(&["value"], 20);
    let at = point(&snapshot, 0, 2, BoundaryAffinity::Before);
    let selection = linear(&snapshot, at, at);
    assert_eq!(
        extract_linear(&snapshot, &selection, CellClampPolicy::Reject),
        Ok(None)
    );
}

#[test]
fn selection_across_a_soft_wrap_point_with_no_text_is_empty() {
    // "abcdef" wraps into "abc" + "def": the end of row 0 and the start of
    // row 1 are the same text position, so nothing is selected between them.
    let snapshot = snapshot(&["abcdef"], 3);
    let selection = linear(
        &snapshot,
        point(&snapshot, 0, 3, BoundaryAffinity::Before),
        point(&snapshot, 1, 0, BoundaryAffinity::Before),
    );

    assert_eq!(
        extract_linear(&snapshot, &selection, CellClampPolicy::Reject),
        Ok(None)
    );
}

#[test]
fn multi_row_rectangle_containing_no_whole_grapheme_is_empty() {
    // "界" spans cells 0..2: a rectangle over cells 1..2 contains none of it.
    let snapshot = snapshot(&["界", "界"], 10);
    let mut rectangle = RectangularSelection::start(
        &snapshot,
        point(&snapshot, 0, 1, BoundaryAffinity::Before),
        CellClampPolicy::Reject,
    )
    .unwrap();
    rectangle
        .update(
            &snapshot,
            point(&snapshot, 1, 2, BoundaryAffinity::After),
            CellClampPolicy::Reject,
        )
        .unwrap();

    assert_eq!(
        extract_rectangular(&snapshot, &rectangle, CellClampPolicy::Reject),
        Ok(None)
    );
}

#[test]
fn stale_and_invalid_updates_preserve_accepted_selection() {
    let snapshot = snapshot(&["value"], 20);
    let mut selection = LinearSelection::start(
        &snapshot,
        point(&snapshot, 0, 1, BoundaryAffinity::Before),
        CellClampPolicy::Reject,
    )
    .unwrap();
    let accepted = selection.clone();
    let stale = SnapshotCellPoint::new(
        snapshot.id(),
        SelectionSnapshotGeneration::new(10),
        VisualRowIndex::new(0),
        DisplayCellBoundary::new(2),
        BoundaryAffinity::After,
    );
    assert_eq!(
        selection.update(&snapshot, stale, CellClampPolicy::Reject),
        Err(SelectionError::StaleSnapshot)
    );
    assert_eq!(selection, accepted);
    assert_eq!(
        selection.update(
            &snapshot,
            point(&snapshot, 0, 99, BoundaryAffinity::After),
            CellClampPolicy::Reject,
        ),
        Err(SelectionError::OutOfBounds)
    );
    assert_eq!(selection, accepted);
}

#[test]
fn explicit_clamp_policy_is_bounded_to_current_row() {
    let snapshot = snapshot(&["abc"], 20);
    let boundary = point_to_boundary(
        &snapshot,
        point(&snapshot, 0, 99, BoundaryAffinity::After),
        CellClampPolicy::Clamp,
    )
    .unwrap();
    assert_eq!(boundary.grapheme, GraphemeBoundary::new(3));
}

#[test]
fn unicode_word_identifier_path_uri_and_punctuation_runs_are_deterministic() {
    let snapshot = snapshot(
        &["café_value /tmp/file.rs https://example.test/a?b=1 !!!"],
        100,
    );
    let policy = UnicodeRunPolicy::standard().unwrap();
    for (cell, expected) in [
        (2, "café_value"),
        (13, "/tmp/file.rs"),
        (28, "https://example.test/a?b=1"),
        (53, "!!!"),
    ] {
        let selection = snap_unicode_run(
            &snapshot,
            point(&snapshot, 0, cell, BoundaryAffinity::Before),
            &policy,
        )
        .expect("run snaps");
        let extraction = extract_linear(&snapshot, &selection, CellClampPolicy::Reject)
            .unwrap()
            .unwrap();
        assert_eq!(extraction.text(), expected, "cell {cell}");
    }
}

#[test]
fn a_word_wrapped_across_rows_snaps_as_one_run() {
    let snapshot = snapshot(&["example"], 3);
    assert_eq!(snapshot.rows().len(), 3);
    assert_eq!(
        snapshot.rows()[1].break_after,
        RowBreak::SoftWrap,
        "the middle row must be a soft-wrapped continuation"
    );
    let policy = UnicodeRunPolicy::standard().unwrap();
    let selection = snap_unicode_run(
        &snapshot,
        point(&snapshot, 1, 1, BoundaryAffinity::Before),
        &policy,
    )
    .expect("run snaps");
    let extraction = extract_linear(&snapshot, &selection, CellClampPolicy::Reject)
        .unwrap()
        .unwrap();
    assert_eq!(extraction.text(), "example");
}

#[test]
fn a_path_wrapped_across_rows_snaps_as_one_run() {
    let snapshot = snapshot(&["/usr/local/bin"], 6);
    let policy = UnicodeRunPolicy::standard().unwrap();
    let selection = snap_unicode_run(
        &snapshot,
        point(&snapshot, 1, 0, BoundaryAffinity::Before),
        &policy,
    )
    .expect("run snaps");
    let extraction = extract_linear(&snapshot, &selection, CellClampPolicy::Reject)
        .unwrap()
        .unwrap();
    assert_eq!(extraction.text(), "/usr/local/bin");
}

#[test]
fn malformed_snapshot_spans_and_breaks_reject_atomically() {
    let policy = SelectionPolicyId::try_new("explicit-test").unwrap();
    let malformed_span = SelectionVisualRow {
        visual_row: VisualRowIndex::new(0),
        logical_row: LogicalRowIndex::new(0),
        graphemes: vec![GraphemeSpan::new(
            "é",
            GraphemeBoundary::new(0),
            Utf8Boundary::new(0),
            Utf8Boundary::new(1),
            DisplayCellBoundary::new(0),
            DisplayCellBoundary::new(1),
        )],
        break_after: RowBreak::End,
        cell_width: 1,
    };
    assert_eq!(
        SelectionTextSnapshot::try_from_visual_rows(
            SelectionSnapshotId::new(1),
            SelectionSnapshotGeneration::new(1),
            policy.clone(),
            vec![malformed_span],
        ),
        Err(SnapshotError::MalformedSpan)
    );
    let wrong_end = SelectionVisualRow {
        visual_row: VisualRowIndex::new(0),
        logical_row: LogicalRowIndex::new(0),
        graphemes: Vec::new(),
        break_after: RowBreak::HardBreak,
        cell_width: 0,
    };
    assert!(matches!(
        SelectionTextSnapshot::try_from_visual_rows(
            SelectionSnapshotId::new(1),
            SelectionSnapshotGeneration::new(1),
            policy,
            vec![wrong_end],
        ),
        Err(SnapshotError::MalformedBreak)
    ));
}

#[test]
fn extraction_capacity_fails_without_partial_result() {
    let source = "x".repeat(MAX_SELECTION_EXTRACTION_BYTES + 1);
    let snapshot = snapshot(&[&source], 128);
    let final_row = u32::try_from(snapshot.rows().len() - 1).unwrap();
    let final_cell = snapshot.rows().last().unwrap().cell_width;
    let selection = linear(
        &snapshot,
        point(&snapshot, 0, 0, BoundaryAffinity::Before),
        point(&snapshot, final_row, final_cell, BoundaryAffinity::After),
    );
    assert_eq!(
        extract_linear(&snapshot, &selection, CellClampPolicy::Reject),
        Err(SelectionError::ExtractionCapacity)
    );
}

#[test]
fn ratatui_adapter_checks_border_scroll_and_measurement_generation() {
    let snapshot = snapshot(&["zero", "one", "two"], 20);
    let measurement = RatatuiSelectionMeasurement {
        generation: SelectionMeasurementGeneration::new(4),
        area: ratatui::layout::Rect::new(10, 5, 22, 5),
        scroll_visual_rows: 1,
    };
    let accepted = ratatui_screen_to_snapshot_point(
        measurement,
        SelectionMeasurementGeneration::new(4),
        &snapshot,
        12,
        6,
        BoundaryAffinity::Before,
    )
    .unwrap();
    assert_eq!(accepted.row, VisualRowIndex::new(1));
    assert_eq!(accepted.cell, DisplayCellBoundary::new(1));
    assert_eq!(
        ratatui_screen_to_snapshot_point(
            measurement,
            SelectionMeasurementGeneration::new(3),
            &snapshot,
            12,
            6,
            BoundaryAffinity::Before,
        ),
        Err(SelectionAdapterError::StaleMeasurement)
    );
    assert_eq!(
        ratatui_screen_to_snapshot_point(
            measurement,
            SelectionMeasurementGeneration::new(4),
            &snapshot,
            10,
            5,
            BoundaryAffinity::Before,
        ),
        Err(SelectionAdapterError::OutsideContent)
    );
}

#[test]
fn exact_extraction_builds_generation_bound_clipboard_intent() {
    let snapshot = snapshot(&["private value"], 20);
    let selection = linear(
        &snapshot,
        point(&snapshot, 0, 0, BoundaryAffinity::Before),
        point(&snapshot, 0, 13, BoundaryAffinity::After),
    );
    let extraction = extract_linear(&snapshot, &selection, CellClampPolicy::Reject)
        .unwrap()
        .unwrap();
    let request = extraction
        .clipboard_request(ClipboardRequestId(9), ClipboardRequestCause::Pointer)
        .unwrap()
        .unwrap();
    assert_eq!(request.generation(), ClipboardSnapshotGeneration(11));
    assert_eq!(request.text(), "private value");
    assert!(!format!("{request:?}").contains("private value"));
    assert!(!format!("{extraction:?}").contains("private value"));
}

#[test]
fn clipboard_outcomes_stay_content_free_and_do_not_mutate_selection() {
    let request = ClipboardRequest::try_new(
        ClipboardRequestId(7),
        ClipboardSnapshotGeneration(11),
        ClipboardRequestCause::Pointer,
        "private text",
    )
    .unwrap()
    .unwrap();
    let message = ClipboardOutcomeMessage {
        request_id: request.id(),
        generation: request.generation(),
        outcome: ClipboardOutcome::Denied(ClipboardDiagnostic::PolicyDenied),
    };
    assert_eq!(
        classify_clipboard_outcome(&request, message),
        ClipboardOutcomeDisposition::Current(message.outcome)
    );
    let stale = ClipboardOutcomeMessage {
        generation: ClipboardSnapshotGeneration(10),
        ..message
    };
    assert_eq!(
        classify_clipboard_outcome(&request, stale),
        ClipboardOutcomeDisposition::Stale
    );
}
