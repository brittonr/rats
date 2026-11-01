use rat_selection::{
    BoundaryAffinity, CellClampPolicy, DisplayCellBoundary, LinearSelection,
    SelectionSnapshotGeneration, SelectionSnapshotId, SelectionTextSnapshot, SnapshotCellPoint,
    VisualRowIndex, extract_linear, snapshot_from_plain_lines,
};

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

const GLYPHS: &[&str] = &["a", "b", " ", "中", "é", "e\u{301}", "z"];

fn random_line(rng: &mut Rng) -> String {
    (0..rng.below(12))
        .map(|_| GLYPHS[rng.below(GLYPHS.len())])
        .collect()
}

/// The (logical row, byte offset) a boundary names, derived from the snapshot's own spans.
fn byte_position(snapshot: &SelectionTextSnapshot, row: usize, grapheme: usize) -> (usize, usize) {
    let visual = &snapshot.rows()[row];
    if grapheme < visual.graphemes.len() {
        let span = &visual.graphemes[grapheme];
        (
            visual.logical_row.get() as usize,
            span.byte_start().get() as usize,
        )
    } else {
        // End of the row: the last span's end, or the line start for an empty row.
        match visual.graphemes.last() {
            Some(span) => (
                visual.logical_row.get() as usize,
                span.byte_end().get() as usize,
            ),
            None => (visual.logical_row.get() as usize, 0),
        }
    }
}

#[test]
fn linear_extraction_returns_the_original_text_between_the_boundaries() {
    let mut failures = Vec::new();
    for seed in 1..=300u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let lines: Vec<String> = (0..1 + rng.below(4))
            .map(|_| random_line(&mut rng))
            .collect();
        let width = 4 + rng.below(8) as u32;
        let snapshot = snapshot_from_plain_lines(
            SelectionSnapshotId::new(1),
            SelectionSnapshotGeneration::new(1),
            &lines,
            width,
        )
        .expect("fixture snapshot");

        let row_count = snapshot.rows().len();
        let point = |row: usize, cell: u32| {
            SnapshotCellPoint::new(
                SelectionSnapshotId::new(1),
                SelectionSnapshotGeneration::new(1),
                VisualRowIndex::new(row as u32),
                DisplayCellBoundary::new(cell),
                BoundaryAffinity::Before,
            )
        };
        let row_a = rng.below(row_count);
        let row_b = rng.below(row_count);
        let cell_a = rng.below(width as usize + 1) as u32;
        let cell_b = rng.below(width as usize + 1) as u32;
        let mut selection =
            LinearSelection::start(&snapshot, point(row_a, cell_a), CellClampPolicy::Clamp)
                .expect("start");
        selection
            .update(&snapshot, point(row_b, cell_b), CellClampPolicy::Clamp)
            .expect("update");

        let (start, end) = selection
            .normalized(&snapshot, CellClampPolicy::Clamp)
            .expect("normalized");
        let (start_row, start_grapheme) = (start.row.get() as usize, start.grapheme.get() as usize);
        let (end_row, end_grapheme) = (end.row.get() as usize, end.grapheme.get() as usize);
        let (mut start_logical, mut start_byte) =
            byte_position(&snapshot, start_row, start_grapheme);
        let (mut end_logical, mut end_byte) = byte_position(&snapshot, end_row, end_grapheme);
        if (start_logical, start_byte) > (end_logical, end_byte) {
            std::mem::swap(&mut start_logical, &mut end_logical);
            std::mem::swap(&mut start_byte, &mut end_byte);
        }

        let expected = if start_logical == end_logical {
            lines[start_logical][start_byte..end_byte].to_string()
        } else {
            let mut text = lines[start_logical][start_byte..].to_string();
            for line in &lines[start_logical + 1..end_logical] {
                text.push('\n');
                text.push_str(line);
            }
            text.push('\n');
            text.push_str(&lines[end_logical][..end_byte]);
            text
        };

        let extracted =
            extract_linear(&snapshot, &selection, CellClampPolicy::Clamp).expect("extract");
        let actual = extracted.map(|extraction| extraction.text().to_string());
        let expected_option = (!expected.is_empty()).then_some(expected.clone());
        if actual != expected_option {
            failures.push(format!(
                "seed {seed}: lines {lines:?} width {width} from {start_row}:{start_grapheme} to {end_row}:{end_grapheme} -> {actual:?}, expected {expected_option:?}"
            ));
        }
    }
    assert!(failures.is_empty());
}
