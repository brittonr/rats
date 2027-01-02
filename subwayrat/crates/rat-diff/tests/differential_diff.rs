//! Differential property tests for `rat-diff` against `similar::TextDiff`
//! and an independent unified-patch reconstruction oracle.

use proptest::prelude::*;
use rat_diff::{
    DiffContentSnapshot, DiffCurrentContent, DiffDiagnostic, DiffLineKind, DiffOriginalContent,
    DiffView, DiffViewKind,
};
use similar::{ChangeTag, TextDiff};

/// Line generator covering ASCII, CJK, accented Latin, emojis, empty lines,
/// whitespace, punctuation, and diff-marker lookalikes (`+`, `-`, `@@`).
fn line_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just(" ".to_string()),
        Just("--- a/fake".to_string()),
        Just("+++ b/fake".to_string()),
        Just("@@ -1,1 +1,1 @@".to_string()),
        Just("+leading plus".to_string()),
        Just("-leading minus".to_string()),
        Just("日本語テスト".to_string()),
        Just("🚀✨👩‍💻🔥".to_string()),
        Just("café résumé naïve".to_string()),
        "[a-zA-Z0-9 _+\\-@#/:.]{0,24}",
    ]
}

fn doc_strategy() -> impl Strategy<Value = String> {
    (
        prop::collection::vec(line_strategy(), 0..24),
        any::<bool>(), // whether the last line has a trailing '\n'
    )
        .prop_map(|(lines, trailing_nl)| {
            if lines.is_empty() {
                String::new()
            } else {
                let mut joined = lines.join("\n");
                if trailing_nl {
                    joined.push('\n');
                }
                joined
            }
        })
}

/// Pair strategy that mixes completely unrelated docs, small edits on a base doc,
/// identical docs, empty/non-empty transitions, and single-line docs.
fn doc_pair_strategy() -> impl Strategy<Value = (String, String)> {
    prop_oneof![
        // Arbitrary independent documents
        (doc_strategy(), doc_strategy()),
        // Identical documents
        doc_strategy().prop_map(|d| (d.clone(), d)),
        // Small localized mutations on a shared base (produces multi-hunk diffs)
        (
            prop::collection::vec(line_strategy(), 1..30),
            prop::collection::vec(
                (
                    0usize..30,
                    prop_oneof![Just(0u8), Just(1u8), Just(2u8)],
                    line_strategy()
                ),
                0..8
            ),
            any::<bool>(),
            any::<bool>(),
        )
            .prop_map(|(base, edits, old_nl, new_nl)| {
                let mut mutated = base.clone();
                for (idx, op, text) in edits {
                    match op {
                        0 => {
                            let pos = idx % (mutated.len() + 1);
                            mutated.insert(pos, text);
                        }
                        1 if !mutated.is_empty() => {
                            let pos = idx % mutated.len();
                            mutated.remove(pos);
                        }
                        _ if !mutated.is_empty() => {
                            let pos = idx % mutated.len();
                            mutated[pos] = text;
                        }
                        _ => {}
                    }
                }
                let to_doc = |lines: Vec<String>, nl: bool| {
                    if lines.is_empty() {
                        String::new()
                    } else {
                        let mut s = lines.join("\n");
                        if nl {
                            s.push('\n');
                        }
                        s
                    }
                };
                (to_doc(base, old_nl), to_doc(mutated, new_nl))
            }),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ParsedHunkHeader {
    old_start: usize,
    old_len: usize,
    new_start: usize,
    new_len: usize,
}

fn parse_hunk_header(header: &str) -> ParsedHunkHeader {
    let inner = header
        .strip_prefix("@@ -")
        .and_then(|s| s.strip_suffix(" @@"))
        .unwrap_or_else(|| panic!("malformed hunk header: {header:?}"));
    let (old_part, new_part) = inner
        .split_once(" +")
        .unwrap_or_else(|| panic!("missing '+' section in hunk header: {header:?}"));
    let (old_start, old_len) = old_part
        .split_once(',')
        .unwrap_or_else(|| panic!("missing ',' in old hunk range: {header:?}"));
    let (new_start, new_len) = new_part
        .split_once(',')
        .unwrap_or_else(|| panic!("missing ',' in new hunk range: {header:?}"));
    ParsedHunkHeader {
        old_start: old_start.parse().expect("old_start usize"),
        old_len: old_len.parse().expect("old_len usize"),
        new_start: new_start.parse().expect("new_start usize"),
        new_len: new_len.parse().expect("new_len usize"),
    }
}

/// Independent patch applier: applies `DiffView`'s unified diff hunks to `old_lines`
/// and verifies every hunk header, prefix character, context line, and deleted line,
/// returning the reconstructed `new_lines`.
fn apply_diff_view_patch(old_lines: &[String], view: &DiffView) -> Vec<String> {
    if view.empty {
        return old_lines.to_vec();
    }

    let mut reconstructed = Vec::new();
    let mut old_cursor = 0usize;
    let mut idx = 0usize;

    // Skip leading Info / FileHeader lines before first HunkHeader.
    while idx < view.lines.len() && view.lines[idx].kind != DiffLineKind::HunkHeader {
        assert!(
            matches!(
                view.lines[idx].kind,
                DiffLineKind::FileHeader | DiffLineKind::Info
            ),
            "unexpected line kind before first hunk: {:?}",
            view.lines[idx]
        );
        idx += 1;
    }

    while idx < view.lines.len() {
        assert_eq!(view.lines[idx].kind, DiffLineKind::HunkHeader);
        let hdr = parse_hunk_header(&view.lines[idx].text);
        idx += 1;

        // Convert 1-based unified diff start to 0-based slice index.
        // For an empty old range (`old_len == 0`), `old_start` is the 1-based
        // preceding line (0 when before line 1), which equals the 0-based insertion index.
        let hunk_old_index = if hdr.old_len > 0 {
            hdr.old_start
                .checked_sub(1)
                .expect("non-empty old range has start >= 1")
        } else {
            hdr.old_start
        };
        assert!(
            hunk_old_index >= old_cursor && hunk_old_index <= old_lines.len(),
            "hunk old index {hunk_old_index} out of monotonic bounds [{old_cursor}, {}]",
            old_lines.len()
        );

        // Copy untouched lines before this hunk.
        reconstructed.extend_from_slice(&old_lines[old_cursor..hunk_old_index]);
        old_cursor = hunk_old_index;

        let expected_new_index = if hdr.new_len > 0 {
            hdr.new_start
                .checked_sub(1)
                .expect("non-empty new range has start >= 1")
        } else {
            hdr.new_start
        };
        assert_eq!(
            reconstructed.len(),
            expected_new_index,
            "hunk new_start mismatch: reconstructed {} lines vs header {hdr:?}",
            reconstructed.len()
        );

        let mut hunk_old_count = 0usize;
        let mut hunk_new_count = 0usize;

        while idx < view.lines.len() && view.lines[idx].kind != DiffLineKind::HunkHeader {
            let line = &view.lines[idx];
            match &line.kind {
                DiffLineKind::Context => {
                    let body = line
                        .text
                        .strip_prefix(' ')
                        .expect("context line starts with ' '");
                    assert_eq!(
                        old_lines[old_cursor], body,
                        "context line mismatch at old index {old_cursor}"
                    );
                    reconstructed.push(body.to_string());
                    old_cursor += 1;
                    hunk_old_count += 1;
                    hunk_new_count += 1;
                }
                DiffLineKind::Removed => {
                    let body = line
                        .text
                        .strip_prefix('-')
                        .expect("removed line starts with '-'");
                    assert_eq!(
                        old_lines[old_cursor], body,
                        "removed line mismatch at old index {old_cursor}"
                    );
                    old_cursor += 1;
                    hunk_old_count += 1;
                }
                DiffLineKind::Added => {
                    let body = line
                        .text
                        .strip_prefix('+')
                        .expect("added line starts with '+'");
                    reconstructed.push(body.to_string());
                    hunk_new_count += 1;
                }
                other => panic!("unexpected line kind inside hunk: {other:?}"),
            }
            idx += 1;
        }

        assert_eq!(
            hunk_old_count, hdr.old_len,
            "hunk old_len count mismatch for {hdr:?}"
        );
        assert_eq!(
            hunk_new_count, hdr.new_len,
            "hunk new_len count mismatch for {hdr:?}"
        );
    }

    // Copy remaining untouched lines after the last hunk.
    reconstructed.extend_from_slice(&old_lines[old_cursor..]);
    reconstructed
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn diff_view_agrees_with_similar_text_diff_and_reconstructs_new_lines(
        (old, new) in doc_pair_strategy(),
        label in "[a-zA-Z0-9._/-]{1,24}",
    ) {
        let view = DiffView::from_contents(&label, &old, &new).expect("valid snapshot");
        let oracle = TextDiff::from_lines(&old, &new);

        if old == new {
            prop_assert!(view.empty);
            prop_assert_eq!(view.kind, DiffViewKind::Unchanged);
            prop_assert!(view.lines.is_empty());
            prop_assert_eq!(view.additions, 0);
            prop_assert_eq!(view.deletions, 0);
        } else {
            prop_assert!(!view.empty);
            prop_assert_eq!(view.kind, DiffViewKind::Modified);

            // Verify file headers.
            prop_assert!(view.lines.len() >= 2);
            prop_assert_eq!(&view.lines[0].kind, &DiffLineKind::FileHeader);
            prop_assert_eq!(&view.lines[0].text, &format!("--- a/{label}"));
            prop_assert_eq!(&view.lines[1].kind, &DiffLineKind::FileHeader);
            prop_assert_eq!(&view.lines[1].text, &format!("+++ b/{label}"));

            // Build exact expected sequence of hunk headers + classified lines from `similar::TextDiff`.
            let mut expected_lines: Vec<(DiffLineKind, String)> = Vec::new();
            let mut expected_adds = 0usize;
            let mut expected_dels = 0usize;

            for group in oracle.grouped_ops(3) {
                let first = group.first().expect("non-empty group");
                let last = group.last().expect("non-empty group");
                let old_len = last.old_range().end - first.old_range().start;
                let new_len = last.new_range().end - first.new_range().start;
                let old_start = first.old_range().start + usize::from(old_len > 0);
                let new_start = first.new_range().start + usize::from(new_len > 0);
                expected_lines.push((
                    DiffLineKind::HunkHeader,
                    format!("@@ -{old_start},{old_len} +{new_start},{new_len} @@"),
                ));

                for op in &group {
                    for change in oracle.iter_changes(op) {
                        let (kind, prefix) = match change.tag() {
                            ChangeTag::Equal => (DiffLineKind::Context, ' '),
                            ChangeTag::Insert => {
                                expected_adds += 1;
                                (DiffLineKind::Added, '+')
                            }
                            ChangeTag::Delete => {
                                expected_dels += 1;
                                (DiffLineKind::Removed, '-')
                            }
                        };
                        let trimmed = change
                            .as_str()
                            .expect("utf-8 slice")
                            .trim_end_matches(['\n', '\r']);
                        expected_lines.push((kind, format!("{prefix}{trimmed}")));
                    }
                }
            }

            let actual_body: Vec<(DiffLineKind, String)> = view.lines[2..]
                .iter()
                .map(|l| (l.kind.clone(), l.text.clone()))
                .collect();

            prop_assert_eq!(actual_body, expected_lines);
            prop_assert_eq!(view.additions, expected_adds);
            prop_assert_eq!(view.deletions, expected_dels);

            // Patch reconstruction invariant: old_lines + hunks == new_lines.
            let old_lines: Vec<String> = (0usize..)
                .map_while(|i| oracle.old_slice(i))
                .map(|s| s.trim_end_matches(['\n', '\r']).to_string())
                .collect();
            let new_lines: Vec<String> = (0usize..)
                .map_while(|i| oracle.new_slice(i))
                .map(|s| s.trim_end_matches(['\n', '\r']).to_string())
                .collect();

            let reconstructed = apply_diff_view_patch(&old_lines, &view);
            prop_assert_eq!(reconstructed, new_lines);
        }
    }

    #[test]
    fn new_and_deleted_file_snapshots_reconstruct_content_lines(
        doc in doc_strategy(),
        generation in any::<u64>(),
    ) {
        let new_view = DiffView::from_snapshot(
            generation,
            DiffContentSnapshot {
                generation,
                label: "file.txt",
                original: DiffOriginalContent::Absent,
                current: DiffCurrentContent::Present(&doc),
            },
        )
        .expect("new file snapshot");
        prop_assert_eq!(new_view.kind, DiffViewKind::New);
        prop_assert!(!new_view.empty);
        prop_assert_eq!(new_view.deletions, 0);

        let expected_lines: Vec<String> = doc.lines().map(ToString::to_string).collect();
        prop_assert_eq!(new_view.additions, expected_lines.len());
        let reconstructed_new = apply_diff_view_patch(&[], &new_view);
        prop_assert_eq!(reconstructed_new, expected_lines.clone());

        let del_view = DiffView::from_snapshot(
            generation,
            DiffContentSnapshot {
                generation,
                label: "file.txt",
                original: DiffOriginalContent::Present(&doc),
                current: DiffCurrentContent::Deleted,
            },
        )
        .expect("deleted file snapshot");
        prop_assert_eq!(del_view.kind, DiffViewKind::Deleted);
        prop_assert!(!del_view.empty);
        prop_assert_eq!(del_view.additions, 0);
        prop_assert_eq!(del_view.deletions, expected_lines.len());
        let reconstructed_del = apply_diff_view_patch(&expected_lines, &del_view);
        prop_assert!(reconstructed_del.is_empty());
    }

    #[test]
    fn stale_generation_and_empty_label_fail_closed(
        expected_gen in any::<u64>(),
        actual_gen in any::<u64>(),
        old in doc_strategy(),
        new in doc_strategy(),
    ) {
        prop_assume!(expected_gen != actual_gen);
        let err = DiffView::from_snapshot(
            expected_gen,
            DiffContentSnapshot {
                generation: actual_gen,
                label: "a.rs",
                original: DiffOriginalContent::Present(&old),
                current: DiffCurrentContent::Present(&new),
            },
        )
        .unwrap_err();
        prop_assert_eq!(err, DiffDiagnostic::Stale);

        let label_err = DiffView::from_contents("", &old, &new).unwrap_err();
        prop_assert_eq!(label_err, DiffDiagnostic::InvalidLabel);
    }
}

#[test]
fn edge_cases_empty_single_line_unicode_and_trailing_newline_reconstruct() {
    let cases = [
        ("", ""),
        ("", "single"),
        ("single", ""),
        ("single", "single\n"),
        ("single\n", "single"),
        ("🚀\n", "🚀\n✨\n"),
        ("a\nb\nc\n", "a\nb\nc\n\n"),
        ("line1\r\nline2\r\n", "line1\r\nline2_mod\r\n"),
        ("日本語\n한국어\n", "日本語\n中文\n한국어\n"),
    ];

    for (old, new) in cases {
        let view = DiffView::from_contents("edge.txt", old, new).expect("edge case diff");
        let oracle = TextDiff::from_lines(old, new);
        let old_lines: Vec<String> = (0usize..)
            .map_while(|i| oracle.old_slice(i))
            .map(|s| s.trim_end_matches(['\n', '\r']).to_string())
            .collect();
        let new_lines: Vec<String> = (0usize..)
            .map_while(|i| oracle.new_slice(i))
            .map(|s| s.trim_end_matches(['\n', '\r']).to_string())
            .collect();
        let reconstructed = apply_diff_view_patch(&old_lines, &view);
        assert_eq!(reconstructed, new_lines, "failed for ({old:?}, {new:?})");
    }
}
