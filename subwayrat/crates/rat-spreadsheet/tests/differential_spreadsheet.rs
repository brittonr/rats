//! Differential property tests for `rat-spreadsheet`:
//! - `CellAddr` A1 parsing/formatting round-trips & invalid-input rejection
//! - `CellRange` normalization, containment, and iteration bounds
//! - `Grid` dynamic storage vs `BTreeMap<(u64, u64), CellValue>`
//! - Formula parsing, arithmetic, `SUM`/`AVG`/`MIN`/`MAX`/`COUNT`/`IF`, and
//!   dependency recalculation vs a simple `BTreeMap<(usize, usize), f64>` oracle
//! - Cycle detection (self-cycles, k-cycles) without infinite loop / stack overflow
//! - Draft commit/cancel isolation on both `SpreadsheetState` and `SpreadsheetInteraction`

use std::collections::BTreeMap;

use proptest::prelude::*;
use rat_spreadsheet::{
    A1ParseError, Action, CellAddr, CellError, CellRange, CellValue, Clipboard, ColumnCount,
    DependencyGraph, DomainProposalResult, DomainRejection, DomainRevision, DraftMessage,
    EditSource, Grid, RowCount, SpreadsheetDiagnostic, SpreadsheetDisposition,
    SpreadsheetDomainProposal, SpreadsheetIntent, SpreadsheetInteraction, SpreadsheetMessage,
    SpreadsheetMessageKind, SpreadsheetState, evaluate, handle_action, parse_formula,
    update_interaction,
};

fn addr(col: u64, row: u64) -> CellAddr {
    CellAddr::from_zero_based_u64(col, row).expect("valid test address")
}

/// Independent bijective base-26 A1 encoder for differential verification.
fn oracle_a1(col: u64, row: u64) -> String {
    let mut n = col;
    let mut letters = Vec::new();
    loop {
        let rem = (n % 26) as u8;
        letters.push((b'A' + rem) as char);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    letters.reverse();
    let col_str: String = letters.into_iter().collect();
    format!("{col_str}{}", row + 1)
}

fn approx_eq(a: f64, b: f64) -> bool {
    if a == b {
        return true;
    }
    let scale = a.abs().max(b.abs()).max(1.0);
    (a - b).abs() <= 1e-9 * scale
}

/// Direct recursive formula AST evaluated purely against a `BTreeMap<(usize, usize), f64>` oracle.
#[derive(Debug, Clone)]
enum RefFormula {
    Lit(i32),
    Cell(usize, usize),
    Bin {
        op: RefOp,
        left: Box<RefFormula>,
        right: Box<RefFormula>,
    },
    Agg {
        kind: AggKind,
        c0: usize,
        r0: usize,
        c1: usize,
        r1: usize,
    },
}

#[derive(Debug, Clone, Copy)]
enum RefOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, Copy)]
enum AggKind {
    Sum,
    Avg,
    Min,
    Max,
    Count,
}

impl RefFormula {
    fn to_formula_string(&self) -> String {
        match self {
            Self::Lit(n) => n.to_string(),
            Self::Cell(c, r) => oracle_a1(*c as u64, *r as u64),
            Self::Bin { op, left, right } => {
                let sym = match op {
                    RefOp::Add => "+",
                    RefOp::Sub => "-",
                    RefOp::Mul => "*",
                    RefOp::Div => "/",
                };
                format!(
                    "({} {sym} {})",
                    left.to_formula_string(),
                    right.to_formula_string()
                )
            }
            Self::Agg {
                kind,
                c0,
                r0,
                c1,
                r1,
            } => {
                let name = match kind {
                    AggKind::Sum => "SUM",
                    AggKind::Avg => "AVG",
                    AggKind::Min => "MIN",
                    AggKind::Max => "MAX",
                    AggKind::Count => "COUNT",
                };
                format!(
                    "{name}({}:{})",
                    oracle_a1(*c0 as u64, *r0 as u64),
                    oracle_a1(*c1 as u64, *r1 as u64)
                )
            }
        }
    }

    fn eval_oracle(
        &self,
        values: &BTreeMap<(usize, usize), f64>,
    ) -> Result<Option<f64>, CellError> {
        match self {
            Self::Lit(n) => Ok(Some(f64::from(*n))),
            Self::Cell(c, r) => Ok(values.get(&(*c, *r)).copied()),
            Self::Bin { op, left, right } => {
                let l = left.eval_oracle(values)?;
                let r = right.eval_oracle(values)?;
                let (Some(l), Some(r)) = (l, r) else {
                    return Err(CellError::ValueError);
                };
                match op {
                    RefOp::Add => Ok(Some(l + r)),
                    RefOp::Sub => Ok(Some(l - r)),
                    RefOp::Mul => Ok(Some(l * r)),
                    RefOp::Div => {
                        if r == 0.0 {
                            Err(CellError::DivByZero)
                        } else {
                            Ok(Some(l / r))
                        }
                    }
                }
            }
            Self::Agg {
                kind,
                c0,
                r0,
                c1,
                r1,
            } => {
                let sc = (*c0).min(*c1);
                let ec = (*c0).max(*c1);
                let sr = (*r0).min(*r1);
                let er = (*r0).max(*r1);
                let mut nums = Vec::new();
                for r in sr..=er {
                    for c in sc..=ec {
                        if let Some(&v) = values.get(&(c, r)) {
                            nums.push(v);
                        }
                    }
                }
                match kind {
                    AggKind::Sum => Ok(Some(nums.iter().sum())),
                    AggKind::Avg => {
                        if nums.is_empty() {
                            Err(CellError::DivByZero)
                        } else {
                            Ok(Some(nums.iter().sum::<f64>() / (nums.len() as f64)))
                        }
                    }
                    AggKind::Min => {
                        if nums.is_empty() {
                            Ok(Some(0.0))
                        } else {
                            Ok(Some(nums.iter().copied().fold(f64::INFINITY, f64::min)))
                        }
                    }
                    AggKind::Max => {
                        if nums.is_empty() {
                            Ok(Some(0.0))
                        } else {
                            Ok(Some(nums.iter().copied().fold(f64::NEG_INFINITY, f64::max)))
                        }
                    }
                    AggKind::Count => Ok(Some(nums.len() as f64)),
                }
            }
        }
    }
}

fn formula_strategy() -> impl Strategy<Value = RefFormula> {
    let leaf = prop_oneof![
        (0i32..=100).prop_map(RefFormula::Lit),
        (0usize..4, 0usize..4).prop_map(|(c, r)| RefFormula::Cell(c, r)),
        (
            prop_oneof![
                Just(AggKind::Sum),
                Just(AggKind::Avg),
                Just(AggKind::Min),
                Just(AggKind::Max),
                Just(AggKind::Count),
            ],
            0usize..4,
            0usize..4,
            0usize..4,
            0usize..4,
        )
            .prop_map(|(kind, c0, r0, c1, r1)| RefFormula::Agg {
                kind,
                c0,
                r0,
                c1,
                r1,
            }),
    ];

    leaf.prop_recursive(3, 16, 2, |inner| {
        (
            prop_oneof![
                Just(RefOp::Add),
                Just(RefOp::Sub),
                Just(RefOp::Mul),
                Just(RefOp::Div),
            ],
            inner.clone(),
            inner,
        )
            .prop_map(|(op, left, right)| RefFormula::Bin {
                op,
                left: Box::new(left),
                right: Box::new(right),
            })
    })
}

fn commit_cell(
    state: &mut SpreadsheetState,
    clipboard: &mut Clipboard,
    target: CellAddr,
    raw: &str,
) {
    handle_action(state, Action::ClickCell(target), clipboard);
    handle_action(state, Action::FocusFormulaBar, clipboard);
    handle_action(state, Action::SetFormulaBarText(raw.to_string()), clipboard);
    handle_action(state, Action::CommitEdit, clipboard);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// `CellAddr` formatting agrees with the independent bijective base-26 oracle
    /// and round-trips through `FromStr` in both upper and lower case.
    #[test]
    fn cell_addr_a1_roundtrips_and_matches_oracle(
        col in prop_oneof![0u64..1000, 0u64..1_000_000, Just(u64::from(u32::MAX))],
        row in prop_oneof![0u64..1000, 0u64..1_000_000, Just(u64::from(u32::MAX))],
    ) {
        let a = addr(col, row);
        let expected = oracle_a1(col, row);
        let rendered = a.to_string();
        prop_assert_eq!(&rendered, &expected);

        let parsed_upper: CellAddr = rendered.parse().expect("parse canonical A1");
        let parsed_lower: CellAddr = rendered.to_ascii_lowercase().parse().expect("parse lowercase A1");
        prop_assert_eq!(parsed_upper, a);
        prop_assert_eq!(parsed_lower, a);
        prop_assert_eq!(parsed_upper.column().to_u64().unwrap(), col);
        prop_assert_eq!(parsed_upper.row().to_u64().unwrap(), row);
    }

    /// `CellRange` normalizes unordered endpoints, preserves containment, and iterates
    /// every cell in exact row-major order.
    #[test]
    fn cell_range_normalizes_bounds_and_iterates_row_major(
        c1 in 0u64..12,
        r1 in 0u64..12,
        c2 in 0u64..12,
        r2 in 0u64..12,
        probe_c in 0u64..14,
        probe_r in 0u64..14,
    ) {
        let a1 = addr(c1, r1);
        let a2 = addr(c2, r2);
        let range = CellRange::new(a1, a2);

        let min_c = c1.min(c2);
        let max_c = c1.max(c2);
        let min_r = r1.min(r2);
        let max_r = r1.max(r2);

        prop_assert_eq!(range.start(), addr(min_c, min_r));
        prop_assert_eq!(range.end(), addr(max_c, max_r));
        prop_assert_eq!(CellRange::from_ordered(range.start(), range.end()), Some(range));

        let probe = addr(probe_c, probe_r);
        let expected_contains = (min_c..=max_c).contains(&probe_c) && (min_r..=max_r).contains(&probe_r);
        prop_assert_eq!(range.contains(probe), expected_contains);

        let iterated: Vec<CellAddr> = range.into_iter().collect();
        let mut expected_iter = Vec::new();
        for r in min_r..=max_r {
            for c in min_c..=max_c {
                expected_iter.push(addr(c, r));
            }
        }
        prop_assert_eq!(iterated, expected_iter);
    }

    /// `Grid` dynamic growth and reads agree 100% with a sparse `BTreeMap` oracle.
    #[test]
    fn grid_matches_sparse_btreemap_oracle(
        writes in prop::collection::vec((0u64..16, 0u64..16, prop_oneof![Just(None), (-500i32..500).prop_map(Some)]), 1..40),
    ) {
        let mut grid = Grid::new(ColumnCount::try_from(1u64).unwrap(), RowCount::try_from(1u64).unwrap());
        let mut oracle: BTreeMap<(u64, u64), CellValue> = BTreeMap::new();

        for (c, r, val) in writes {
            let cv = match val {
                Some(n) => CellValue::Number(f64::from(n)),
                None => CellValue::Empty,
            };
            grid.set(addr(c, r), cv.clone());
            oracle.insert((c, r), cv);
        }

        for r in 0u64..18 {
            for c in 0u64..18 {
                let expected = oracle.get(&(c, r)).cloned().unwrap_or(CellValue::Empty);
                prop_assert_eq!(grid.get(addr(c, r)), &expected);
            }
        }
    }

    /// Formula parser + evaluator agrees with the independent `BTreeMap<(usize, usize), f64>`
    /// direct reference evaluator across arithmetic, cell refs, and `SUM`/`AVG`/`MIN`/`MAX`/`COUNT`.
    #[test]
    fn formula_evaluation_matches_reference_oracle(
        cell_entries in prop::collection::vec((0usize..4, 0usize..4, -200i32..=200), 0..16),
        formula in formula_strategy(),
    ) {
        let mut grid = Grid::new(ColumnCount::try_from(4u64).unwrap(), RowCount::try_from(4u64).unwrap());
        let mut oracle: BTreeMap<(usize, usize), f64> = BTreeMap::new();

        for (c, r, v) in cell_entries {
            let num = f64::from(v);
            grid.set(addr(c as u64, r as u64), CellValue::Number(num));
            oracle.insert((c, r), num);
        }

        let formula_src = formula.to_formula_string();
        let parsed = parse_formula(&formula_src).expect("valid generated formula must parse");
        let actual = evaluate(&parsed, &grid);
        let expected = formula.eval_oracle(&oracle);

        match (actual, expected) {
            (CellValue::Number(a), Ok(Some(b))) => {
                prop_assert!(
                    approx_eq(a, b),
                    "formula {formula_src:?}: actual={a}, oracle={b}, grid={oracle:?}"
                );
            }
            (CellValue::Empty, Ok(None)) => {}
            (CellValue::Error(a_err), Err(b_err)) => {
                prop_assert_eq!(a_err, b_err, "formula {:?}", formula_src);
            }
            (other_actual, other_expected) => {
                prop_assert!(
                    false,
                    "formula {formula_src:?} mismatch: actual={other_actual:?}, oracle={other_expected:?}"
                );
            }
        }
    }

    /// Multi-stage DAG recalculation in `SpreadsheetState` keeps every formula cell in sync
    /// with the direct oracle after arbitrary updates to base cells.
    #[test]
    fn dependency_recalc_keeps_dag_in_sync_with_oracle(
        initial in prop::collection::vec(-100i32..=100, 4..=4),
        updates in prop::collection::vec((0usize..4, -100i32..=100), 1..15),
    ) {
        let mut state = SpreadsheetState::from_zero_based_u64(6, 6).expect("6x6 sheet");
        let mut clipboard = Clipboard::default();
        let mut oracle: BTreeMap<(usize, usize), f64> = BTreeMap::new();

        // Base inputs in A1..D1
        for (c, &v) in initial.iter().enumerate() {
            commit_cell(&mut state, &mut clipboard, addr(c as u64, 0), &v.to_string());
            oracle.insert((c, 0), f64::from(v));
        }

        // Layer 1 formulas in A2..D2: SUM, AVG, MIN, MAX of A1:D1
        commit_cell(&mut state, &mut clipboard, addr(0, 1), "=SUM(A1:D1)");
        commit_cell(&mut state, &mut clipboard, addr(1, 1), "=AVG(A1:D1)");
        commit_cell(&mut state, &mut clipboard, addr(2, 1), "=MIN(A1:D1)");
        commit_cell(&mut state, &mut clipboard, addr(3, 1), "=MAX(A1:D1)");

        // Layer 2 formula in A3: depends on Layer 1 (diamond DAG!)
        commit_cell(&mut state, &mut clipboard, addr(0, 2), "=A2 + B2 + C2 + D2");

        for (col, new_val) in updates {
            commit_cell(&mut state, &mut clipboard, addr(col as u64, 0), &new_val.to_string());
            oracle.insert((col, 0), f64::from(new_val));

            let nums: Vec<f64> = (0..4).map(|c| oracle[&(c, 0)]).collect();
            let sum: f64 = nums.iter().sum();
            let avg = sum / 4.0;
            let min = nums.iter().copied().fold(f64::INFINITY, f64::min);
            let max = nums.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let total = sum + avg + min + max;

            for (target, expected) in [
                (addr(0, 1), sum),
                (addr(1, 1), avg),
                (addr(2, 1), min),
                (addr(3, 1), max),
                (addr(0, 2), total),
            ] {
                match state.grid.get(target) {
                    CellValue::Formula { cached, .. } => match cached.as_ref() {
                        CellValue::Number(n) => {
                            prop_assert!(approx_eq(*n, expected), "cell {target}: got {n}, expected {expected}");
                        }
                        other => prop_assert!(false, "expected Number at {target}, got {other:?}"),
                    },
                    other => prop_assert!(false, "expected Formula at {target}, got {other:?}"),
                }
            }
        }
    }

    /// Cycle detection rejects arbitrary-length cycles (`1..=12`) without infinite recursion
    /// or stack overflow, and recovers cleanly once the cycle edge is cleared.
    #[test]
    fn cycles_of_any_length_are_rejected_and_recoverable(cycle_len in 1usize..=12) {
        let mut graph = DependencyGraph::new();
        let cells: Vec<CellAddr> = (0..cycle_len).map(|i| addr(i as u64, 0)).collect();

        // Wire C_i -> C_{(i+1) % cycle_len}
        for i in 0..cycle_len {
            let target = cells[(i + 1) % cycle_len];
            let expr = parse_formula(&target.to_string()).expect("cell ref parses");
            graph.update_deps(cells[i], &expr);
        }

        for &cell in &cells {
            let res = graph.get_recalc_order(cell);
            prop_assert_eq!(res, Err(CellError::CycleError));
        }

        // Break the cycle at cell 0; topological recalc order must now succeed!
        graph.clear_deps(cells[0]);
        let order = graph.get_recalc_order(cells[0]).expect("acyclic after breaking edge");
        prop_assert_eq!(order.len(), cycle_len - 1);
    }

    /// Draft commit/cancel isolation on `SpreadsheetState` and pure `SpreadsheetInteraction`:
    /// cancelling an edit never mutates the underlying cell or leaves a pending proposal;
    /// stale domain revisions fail closed without mutating state.
    #[test]
    fn draft_commit_cancel_and_stale_revision_isolation(
        initial_val in -1000i32..=1000,
        draft_chars in prop::collection::vec("[a-zA-Z0-9+\\-*/=]", 1..12),
        cancel in any::<bool>(),
    ) {
        // 1. Legacy SpreadsheetState cancel isolation
        let mut state = SpreadsheetState::from_zero_based_u64(4, 4).expect("4x4");
        let mut clipboard = Clipboard::default();
        let target = addr(1, 1);
        commit_cell(&mut state, &mut clipboard, target, &initial_val.to_string());
        let snapshot_before = state.grid.get(target).clone();

        handle_action(&mut state, Action::EnterEdit(None), &mut clipboard);
        for s in &draft_chars {
            handle_action(
                &mut state,
                Action::TypeChar(s.chars().next().unwrap()),
                &mut clipboard,
            );
        }
        if cancel {
            handle_action(&mut state, Action::CancelEdit, &mut clipboard);
            prop_assert!(!state.edit.editing);
            prop_assert_eq!(state.grid.get(target), &snapshot_before);
        }

        // 2. Pure SpreadsheetInteraction reducer isolation
        let rev = DomainRevision::new(7);
        let interaction = SpreadsheetInteraction::try_new(
            rev,
            ColumnCount::try_from(4u64).unwrap(),
            RowCount::try_from(4u64).unwrap(),
        )
        .expect("valid interaction");

        // Stale revision must fail closed without mutating interaction state.
        let stale = update_interaction(
            &interaction,
            SpreadsheetMessage::new(
                DomainRevision::new(6),
                SpreadsheetMessageKind::StartEdit {
                    initial: "99".to_string(),
                    source: EditSource::Cell,
                },
            ),
        );
        prop_assert_eq!(stale.disposition, SpreadsheetDisposition::Rejected);
        prop_assert_eq!(stale.interaction, interaction.clone());
        prop_assert!(stale.intents.is_empty());
        let is_stale_diag = matches!(
            stale.diagnostics.as_slice(),
            [SpreadsheetDiagnostic::StaleRevision { .. }]
        );
        prop_assert!(is_stale_diag);

        // Start edit, type characters, then either cancel or commit + reject/apply.
        let mut cur = update_interaction(
            &interaction,
            SpreadsheetMessage::new(
                rev,
                SpreadsheetMessageKind::StartEdit {
                    initial: initial_val.to_string(),
                    source: EditSource::Cell,
                },
            ),
        )
        .interaction;

        for s in &draft_chars {
            let ch = s.chars().next().unwrap();
            let tr = update_interaction(
                &cur,
                SpreadsheetMessage::new(rev, SpreadsheetMessageKind::Draft(DraftMessage::Insert(ch))),
            );
            prop_assert_eq!(tr.disposition, SpreadsheetDisposition::Accepted);
            cur = tr.interaction;
        }

        if cancel {
            let tr = update_interaction(
                &cur,
                SpreadsheetMessage::new(rev, SpreadsheetMessageKind::CancelEdit),
            );
            prop_assert_eq!(tr.disposition, SpreadsheetDisposition::Accepted);
            prop_assert!(tr.interaction.edit().is_none());
            prop_assert!(tr.interaction.pending().is_none());
            prop_assert!(tr.intents.is_empty());
        } else {
            let expected_text = cur.edit().expect("active draft").text.clone();
            let tr = update_interaction(
                &cur,
                SpreadsheetMessage::new(rev, SpreadsheetMessageKind::CommitEdit),
            );
            prop_assert_eq!(tr.disposition, SpreadsheetDisposition::Accepted);
            prop_assert!(tr.interaction.pending().is_some());
            prop_assert_eq!(tr.intents.len(), 1);
            let proposal_id = match &tr.intents[0] {
                SpreadsheetIntent::Domain(SpreadsheetDomainProposal::CommitCell {
                    id,
                    input,
                    ..
                }) => {
                    prop_assert_eq!(input, &expected_text);
                    *id
                }
                other => {
                    prop_assert!(false, "expected CommitCell intent, got {other:?}");
                    unreachable!()
                }
            };

            // Domain rejection preserves interaction state atomically (including draft & pending),
            // and CancelPending then releases pending while keeping the draft intact; DomainResult::Applied
            // advances domain_revision and clears both pending and draft.
            let rejected = update_interaction(
                &tr.interaction,
                SpreadsheetMessage::new(
                    rev,
                    SpreadsheetMessageKind::DomainResult {
                        proposal: proposal_id,
                        result: DomainProposalResult::Rejected(DomainRejection::Validation),
                    },
                ),
            );
            prop_assert_eq!(rejected.disposition, SpreadsheetDisposition::Rejected);
            prop_assert_eq!(&rejected.interaction, &tr.interaction);
            prop_assert_eq!(rejected.interaction.domain_revision(), rev);

            let applied = update_interaction(
                &tr.interaction,
                SpreadsheetMessage::new(
                    rev,
                    SpreadsheetMessageKind::DomainResult {
                        proposal: proposal_id,
                        result: DomainProposalResult::Applied {
                            new_revision: DomainRevision::new(rev.get() + 1),
                        },
                    },
                ),
            );
            prop_assert_eq!(applied.disposition, SpreadsheetDisposition::Accepted);
            prop_assert!(applied.interaction.pending().is_none());
            prop_assert!(applied.interaction.edit().is_none());
            prop_assert_eq!(
                applied.interaction.domain_revision(),
                DomainRevision::new(rev.get() + 1)
            );
        }
    }
}

#[test]
fn invalid_a1_addresses_and_hostile_nesting_fail_closed() {
    assert_eq!("".parse::<CellAddr>(), Err(A1ParseError::Empty));
    assert_eq!("123".parse::<CellAddr>(), Err(A1ParseError::MissingColumn));
    assert_eq!("ABC".parse::<CellAddr>(), Err(A1ParseError::MissingRow));
    assert_eq!("A0".parse::<CellAddr>(), Err(A1ParseError::ZeroRow));
    assert_eq!("A000".parse::<CellAddr>(), Err(A1ParseError::ZeroRow));
    assert_eq!(
        "A1B".parse::<CellAddr>(),
        Err(A1ParseError::InvalidCharacter)
    );
    assert_eq!(
        "ZZZZZZZZZZZZZZZZZZZ1".parse::<CellAddr>(),
        Err(A1ParseError::Overflow)
    );

    // Deeply nested parentheses must fail with ParseError, never stack overflow.
    let deep = format!("{}1{}", "(".repeat(200), ")".repeat(200));
    assert_eq!(parse_formula(&deep), Err(CellError::ParseError));

    // Huge cell range in formula must fail cleanly, never OOM or hang.
    let grid = Grid::new(
        ColumnCount::try_from(2u64).unwrap(),
        RowCount::try_from(2u64).unwrap(),
    );
    let huge = parse_formula("SUM(A1:ZZZZ999999)").expect("syntax valid");
    assert_eq!(
        evaluate(&huge, &grid),
        CellValue::Error(CellError::ValueError)
    );
}

#[test]
fn non_finite_text_inputs_stay_text() {
    // Regression 1: typing "NaN" / "inf" / "-inf" in a cell must be treated as plain text
    // (consistent with org_table.rs), not non-finite Number(NaN) / Number(inf).
    let mut state = SpreadsheetState::from_zero_based_u64(4, 4).expect("4x4");
    let mut clipboard = Clipboard::default();
    commit_cell(&mut state, &mut clipboard, addr(0, 0), "NaN");
    commit_cell(&mut state, &mut clipboard, addr(1, 0), "inf");
    commit_cell(&mut state, &mut clipboard, addr(2, 0), "-inf");
    assert_eq!(
        state.grid.get(addr(0, 0)),
        &CellValue::Text("NaN".to_string())
    );
    assert_eq!(
        state.grid.get(addr(1, 0)),
        &CellValue::Text("inf".to_string())
    );
    assert_eq!(
        state.grid.get(addr(2, 0)),
        &CellValue::Text("-inf".to_string())
    );
}

#[test]
fn aggregate_functions_handle_non_finite_values_without_panicking() {
    // Regression 2: AVG/MIN/MAX/SUM over non-finite float values (e.g. inf + -inf -> NaN,
    // or a formula overflow `1e308 * 2` -> inf) must return ValueError cleanly, never panic!
    let mut grid = Grid::new(
        ColumnCount::try_from(3u64).unwrap(),
        RowCount::try_from(1u64).unwrap(),
    );
    grid.set(addr(0, 0), CellValue::Number(f64::INFINITY));
    grid.set(addr(1, 0), CellValue::Number(f64::NEG_INFINITY));
    grid.set(addr(2, 0), CellValue::Number(f64::NAN));

    for expr_str in [
        "AVG(A1:B1)",
        "AVG(A1:C1)",
        "MIN(A1:C1)",
        "MAX(A1:C1)",
        "SUM(A1:C1)",
    ] {
        let parsed = parse_formula(expr_str).expect("valid aggregate");
        let val = evaluate(&parsed, &grid);
        assert_eq!(
            val,
            CellValue::Error(CellError::ValueError),
            "{expr_str} should fail closed with ValueError"
        );
    }
}
