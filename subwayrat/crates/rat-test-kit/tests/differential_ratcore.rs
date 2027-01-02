//! Differential and stateful model-based property tests for `ratcore` pure cores:
//! 1. `ratcore::caldate` vs `chrono::NaiveDate` (years 0001..=9999)
//! 2. `ratcore::action_registry` + binding catalog conflict fail-closed invariants
//! 3. `ratcore::viewport` collection snapshots, reconciliation, and bounds (`rc-inv-013`)
//! 4. `ratcore::focus` semantic tree atomic rejection & delta convergence (`rc-inv-007`)
//! 5. `ratcore::headless_components` (`TabsState` / `reduce_tabs` / `project_tabs`, `rc-inv-015`)
//! 6. `ratcore::docking` (`DockLayout` / `apply_intent` tree & focus invariants)

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Datelike, NaiveDate, TimeDelta};
use proptest::prelude::*;
use ratcore::action_registry::{
    ActionDescriptor, ActionEnablement, ActionId, ActionSource, BindingCatalogBuilder,
    accept_binding_catalog, build_registry,
};
use ratcore::caldate::{CalDate, CalendarDateError};
use ratcore::docking::{
    DockAxis, DockIntent, DockLayout, DockOperation, DockRect, DockRenderer, FloatingPanel,
    PanelId, SplitRatio, apply_intent,
};
use ratcore::focus::{
    FocusGraph, FocusNode, FocusRole, FocusScope, SemanticGeneration, SemanticNode, SemanticNodeId,
    SemanticRole, SemanticSnapshot, SemanticSurface, SemanticTree, SemanticUpdate,
    SemanticUpdateOperation,
};
use ratcore::headless_components::{
    TabDescriptor, TabId, TabPanelDescriptor, TabPanelId, TabSlotId, TabsActivationPolicy,
    TabsCatalog, TabsIntent, TabsMessage, TabsOrientation, TabsState, TabsTransitionKind,
    project_tabs, reduce_tabs,
};
use ratcore::viewport::{
    CollectionGeneration, CollectionIdentityState, CollectionSnapshot, IdentityRepairPolicy,
    Movement, SnapshotChange, ViewportState, reconcile_collection_state,
};

// ============================================================================
// 1. `ratcore::caldate` vs `chrono::NaiveDate`
// ============================================================================

fn chrono_min_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(1, 1, 1).expect("0001-01-01")
}

fn chrono_max_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(9999, 12, 31).expect("9999-12-31")
}

fn chrono_days_in_month(year: i32, month: u32) -> u32 {
    let first = NaiveDate::from_ymd_opt(year, month, 1).expect("first of month");
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).expect("next year Jan 1")
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).expect("next month")
    };
    u32::try_from((next - first).num_days()).expect("days in month fits u32")
}

fn year_strategy() -> impl Strategy<Value = i32> {
    prop_oneof![
        1..=9999i32,
        Just(1),
        Just(4),
        Just(100),
        Just(400),
        Just(1900),
        Just(1999),
        Just(2000),
        Just(2024),
        Just(2100),
        Just(2400),
        Just(9999),
    ]
}

fn valid_caldate_strategy() -> impl Strategy<Value = (i32, u32, u32)> {
    (year_strategy(), 1u32..=12, 1u32..=31).prop_map(|(y, m, d)| {
        let max_d = chrono_days_in_month(y, m);
        (y, m, d.min(max_d))
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// `CalDate::new` agrees 100% with `chrono::NaiveDate::from_ymd_opt` across valid
    /// and invalid year/month/day combinations in and around `0001..=9999`.
    #[test]
    fn caldate_construction_and_rejection_agrees_with_chrono(
        year in prop_oneof![-100..=10_100i32, year_strategy()],
        month in 0u32..=15,
        day in 0u32..=35,
    ) {
        let actual = CalDate::new(year, month, day);
        let in_supported_years = (1..=9999).contains(&year);
        let chrono_date = if in_supported_years {
            NaiveDate::from_ymd_opt(year, month, day)
        } else {
            None
        };

        match (actual, chrono_date) {
            (Ok(cal), Some(nd)) => {
                prop_assert_eq!(cal.year(), nd.year());
                prop_assert_eq!(cal.month(), nd.month());
                prop_assert_eq!(cal.day(), nd.day());
                prop_assert_eq!(cal.weekday(), nd.weekday().num_days_from_monday());
                prop_assert_eq!(cal.days_in_month(), chrono_days_in_month(year, month));
                prop_assert_eq!(cal.format(), nd.format("%Y-%m-%d").to_string());
                prop_assert_eq!(CalDate::parse(&cal.format()), Ok(cal));
            }
            (Err(err), None) => {
                if !in_supported_years {
                    prop_assert_eq!(err, CalendarDateError::InvalidYear);
                } else if !(1..=12).contains(&month) {
                    prop_assert_eq!(err, CalendarDateError::InvalidMonth);
                } else {
                    prop_assert_eq!(err, CalendarDateError::InvalidDay);
                }
            }
            (actual, expected) => {
                prop_assert!(
                    false,
                    "disagreement for ({year}, {month}, {day}): CalDate={actual:?}, chrono={expected:?}"
                );
            }
        }
    }

    /// `add_days`, `next_day`, `prev_day`, `week_start`, `next_month`, and `prev_month`
    /// agree 100% with `chrono::NaiveDate` (clamped to `0001-01-01..=9999-12-31`).
    #[test]
    fn caldate_arithmetic_agrees_with_chrono(
        (y, m, d) in valid_caldate_strategy(),
        delta in prop_oneof![-2000i32..=2000, -4_000_000i32..=4_000_000, Just(i32::MIN), Just(i32::MAX)],
    ) {
        let cal = CalDate::new(y, m, d).expect("valid caldate");
        let nd = NaiveDate::from_ymd_opt(y, m, d).expect("valid chrono date");
        let min_nd = chrono_min_date();
        let max_nd = chrono_max_date();

        // add_days (clamped to 0001-01-01..=9999-12-31)
        let cal_added = cal.add_days(delta);
        let expected_added = nd
            .checked_add_signed(TimeDelta::days(i64::from(delta)))
            .map_or_else(
                || if delta < 0 { min_nd } else { max_nd },
                |res| res.clamp(min_nd, max_nd),
            );
        prop_assert_eq!(
            (cal_added.year(), cal_added.month(), cal_added.day()),
            (expected_added.year(), expected_added.month(), expected_added.day()),
            "add_days({}) mismatch from {}",
            delta,
            cal
        );

        // next_day
        let cal_next = cal.next_day();
        let expected_next = nd.succ_opt().map_or(max_nd, |res| res.min(max_nd));
        prop_assert_eq!(
            (cal_next.year(), cal_next.month(), cal_next.day()),
            (expected_next.year(), expected_next.month(), expected_next.day())
        );

        // prev_day
        let cal_prev = cal.prev_day();
        let expected_prev = nd.pred_opt().map_or(min_nd, |res| res.max(min_nd));
        prop_assert_eq!(
            (cal_prev.year(), cal_prev.month(), cal_prev.day()),
            (expected_prev.year(), expected_prev.month(), expected_prev.day())
        );

        // week_start
        let cal_ws = cal.week_start();
        let offset = i64::from(nd.weekday().num_days_from_monday());
        let expected_ws = nd
            .checked_sub_signed(TimeDelta::days(offset))
            .map_or(min_nd, |res| res.max(min_nd));
        prop_assert_eq!(
            (cal_ws.year(), cal_ws.month(), cal_ws.day()),
            (expected_ws.year(), expected_ws.month(), expected_ws.day())
        );
        if cal_ws != CalDate::new(1, 1, 1).unwrap() {
            prop_assert_eq!(cal_ws.weekday(), 0);
        }

        // Ordering matches chrono ordinal ordering.
        prop_assert_eq!(cal.cmp(&cal_added), nd.cmp(&expected_added));
    }
}

#[test]
fn caldate_century_leap_and_year_boundaries_match_chrono() {
    let boundary_cases = [
        (1, 1, 1),
        (1, 1, 2),
        (1900, 2, 28),
        (1900, 2, 29), // not leap
        (2000, 2, 28),
        (2000, 2, 29), // leap
        (2000, 12, 31),
        (2001, 1, 1),
        (2100, 2, 28),
        (2100, 2, 29), // not leap
        (2400, 2, 29), // leap
        (9999, 12, 30),
        (9999, 12, 31),
    ];

    for (y, m, d) in boundary_cases {
        let cal = CalDate::new(y, m, d);
        let nd = NaiveDate::from_ymd_opt(y, m, d);
        assert_eq!(cal.is_ok(), nd.is_some(), "boundary ({y}, {m}, {d})");
        if let (Ok(c), Some(n)) = (cal, nd) {
            assert_eq!(c.weekday(), n.weekday().num_days_from_monday());
            assert_eq!(c.days_in_month(), chrono_days_in_month(y, m));
            let c_plus = c.add_days(1);
            let n_plus = n
                .succ_opt()
                .unwrap_or_else(chrono_max_date)
                .min(chrono_max_date());
            assert_eq!(
                (c_plus.year(), c_plus.month(), c_plus.day()),
                (n_plus.year(), n_plus.month(), n_plus.day())
            );
        }
    }
}

// ============================================================================
// 2. `ratcore::action_registry`
// ============================================================================

fn raw_id_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just("   ".to_string()),
        Just(" file.save".to_string()),
        Just("file.save ".to_string()),
        Just("file.save".to_string()),
        Just("file.open".to_string()),
        Just("edit.copy".to_string()),
        Just("edit.paste".to_string()),
        Just("view.zoom".to_string()),
        "[a-z]{1,4}\\.[a-z]{1,4}",
    ]
}

fn descriptor_strategy() -> impl Strategy<Value = ActionDescriptor> {
    (
        raw_id_strategy(),
        prop_oneof![
            Just(String::new()),
            Just("  ".to_string()),
            "[A-Za-z ]{1,12}"
        ],
        prop_oneof![
            Just(String::new()),
            Just("general".to_string()),
            Just("file".to_string()),
            Just("edit".to_string())
        ],
        prop_oneof![
            Just(String::new()),
            Just("builtin".to_string()),
            Just("plugin".to_string())
        ],
        any::<bool>(),
    )
        .prop_map(|(id, label, cat, src, enabled)| {
            let mut desc =
                ActionDescriptor::new(id, label, ActionSource::new(src)).with_category(cat);
            if !enabled {
                desc = desc.with_enablement(ActionEnablement::Disabled {
                    reason: "disabled".to_string(),
                });
            }
            desc
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// `build_registry` is deterministic across input permutations, sorts valid descriptors
    /// by `(category, label, id)`, omits duplicates & malformed descriptors fail-closed,
    /// and maintains strict diagnostic consistency.
    #[test]
    fn action_registry_is_deterministic_sorted_and_fail_closed(
        descriptors in prop::collection::vec(descriptor_strategy(), 0..24),
    ) {
        let mut reversed = descriptors.clone();
        reversed.reverse();

        let build_fwd = build_registry(descriptors.clone());
        let build_rev = build_registry(reversed);

        // Permutation invariance: identical snapshot & diagnostics!
        prop_assert_eq!(&build_fwd.snapshot, &build_rev.snapshot);
        prop_assert_eq!(&build_fwd.issues, &build_rev.issues);
        prop_assert_eq!(build_fwd.is_valid(), build_fwd.issues.is_empty());

        // Valid descriptors are strictly sorted by (category, label, id) with unique IDs.
        let actions = build_fwd.snapshot.actions();
        let mut seen_ids = BTreeSet::new();
        for a in actions {
            prop_assert!(!a.id.as_str().trim().is_empty());
            prop_assert_eq!(a.id.as_str().trim(), a.id.as_str());
            prop_assert!(!a.label.trim().is_empty());
            prop_assert!(!a.category.trim().is_empty());
            prop_assert!(!a.source.name.trim().is_empty());
            prop_assert!(seen_ids.insert(a.id.clone()), "duplicate ID leaked into snapshot");
        }
        for pair in actions.windows(2) {
            let left = (&pair[0].category, &pair[0].label, &pair[0].id);
            let right = (&pair[1].category, &pair[1].label, &pair[1].id);
            prop_assert!(left <= right, "actions not sorted: {left:?} > {right:?}");
        }

        // Every duplicate non-empty ID must be excluded from snapshot and reported in issues.
        let mut id_counts: BTreeMap<String, usize> = BTreeMap::new();
        for d in &descriptors {
            if !d.id.as_str().trim().is_empty() {
                *id_counts.entry(d.id.as_str().to_string()).or_insert(0) += 1;
            }
        }
        for (id, count) in id_counts {
            if count > 1 {
                prop_assert!(build_fwd.snapshot.action_by_raw_id(&id).is_none());
                prop_assert!(
                    build_fwd
                        .issues
                        .iter()
                        .any(|i| i.action_ids.iter().any(|aid| aid.as_str() == id)),
                    "duplicate id {id:?} missing from diagnostics"
                );
            }
        }
    }

    /// Shortcut conflicts in the same binding layer fail closed atomically and preserve
    /// any previously accepted catalog snapshot.
    #[test]
    fn action_registry_shortcut_conflicts_fail_closed(
        key_a in prop_oneof![Just("Ctrl+S"), Just("Ctrl+O"), Just("Ctrl+K"), Just("Alt+X")],
        key_b in prop_oneof![Just("Ctrl+S"), Just("Ctrl+O"), Just("Ctrl+K"), Just("Alt+X")],
    ) {
        let reg = build_registry(vec![
            ActionDescriptor::new("act.one", "One", ActionSource::new("builtin")),
            ActionDescriptor::new("act.two", "Two", ActionSource::new("builtin")),
        ]);
        prop_assert!(reg.is_valid());

        // Establish a known-good previous snapshot at generation 1.
        let good_cand = BindingCatalogBuilder::application_defaults(1)
            .bind(
                ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID,
                ActionId::new("act.one"),
                "Ctrl+Q",
            )
            .expect("valid stroke")
            .candidate();
        let prev = accept_binding_catalog(good_cand, &reg.snapshot, None);
        prop_assert!(prev.candidate_accepted);
        let prev_snap = prev.snapshot.expect("accepted previous snapshot");

        // Build generation 2 binding act.one -> key_a and act.two -> key_b on the same layer.
        let cand = BindingCatalogBuilder::application_defaults(2)
            .bind(
                ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID,
                ActionId::new("act.one"),
                key_a,
            )
            .expect("valid stroke a")
            .bind(
                ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID,
                ActionId::new("act.two"),
                key_b,
            )
            .expect("valid stroke b")
            .candidate();

        let next = accept_binding_catalog(cand, &reg.snapshot, Some(&prev_snap));
        if key_a == key_b {
            prop_assert!(!next.candidate_accepted, "conflict on {key_a} must fail closed");
            prop_assert!(!next.diagnostics.is_empty());
            prop_assert_eq!(next.snapshot.as_ref(), Some(&prev_snap));
        } else {
            prop_assert!(next.candidate_accepted, "disjoint {key_a}/{key_b} should accept");
            prop_assert!(next.diagnostics.is_empty());
            prop_assert_eq!(next.snapshot.expect("accepted").bindings().len(), 2);
        }
    }
}

// ============================================================================
// 3. `ratcore::viewport` (`rc-inv-013`)
// ============================================================================

#[derive(Debug, Clone)]
enum CollectionOp {
    Insert { index: usize, id: u32 },
    Remove { id: u32 },
    Move { id: u32, to: usize },
    Reset(Vec<u32>),
}

fn collection_op_strategy() -> impl Strategy<Value = CollectionOp> {
    prop_oneof![
        (0usize..16, 0u32..24).prop_map(|(index, id)| CollectionOp::Insert { index, id }),
        (0u32..24).prop_map(|id| CollectionOp::Remove { id }),
        (0u32..24, 0usize..16).prop_map(|(id, to)| CollectionOp::Move { id, to }),
        prop::collection::vec(0u32..24, 0..12).prop_map(CollectionOp::Reset),
    ]
}

fn movement_strategy() -> impl Strategy<Value = Movement> {
    prop_oneof![
        Just(Movement::First),
        Just(Movement::Last),
        Just(Movement::Previous),
        Just(Movement::Next),
        Just(Movement::PageUp),
        Just(Movement::PageDown),
        (-50i32..=50).prop_map(Movement::Delta),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// `rc-inv-013`: Incremental `CollectionSnapshot::apply` deltas converge identically with
    /// full-snapshot reconstruction, invalid deltas fail closed, and `reconcile_collection_state`
    /// preserves every surviving active/selected/anchor identity.
    #[test]
    fn viewport_collection_deltas_converge_and_preserve_surviving_ids(
        initial_raw in prop::collection::vec(0u32..20, 0..12),
        ops in prop::collection::vec(collection_op_strategy(), 1..25),
        disabled_ids in prop::collection::btree_set(0u32..20, 0..4),
        policy in prop_oneof![Just(IdentityRepairPolicy::NearestSurvivor), Just(IdentityRepairPolicy::Clear)],
    ) {
        // Deduplicate initial items for a valid starting snapshot.
        let mut seen = BTreeSet::new();
        let mut oracle_items: Vec<u32> = initial_raw
            .into_iter()
            .filter(|id| seen.insert(*id))
            .collect();

        let mut gen_num = 1u64;
        let mut snapshot = CollectionSnapshot::new(
            CollectionGeneration::new(gen_num).unwrap(),
            oracle_items.clone(),
        )
        .expect("unique initial snapshot");

        let mut id_state = CollectionIdentityState {
            active: oracle_items.first().copied(),
            selected: oracle_items.iter().step_by(2).copied().collect(),
            anchor: oracle_items.last().copied(),
        };

        for op in ops {
            let next_gen = CollectionGeneration::new(gen_num + 1).unwrap();
            let change = match &op {
                CollectionOp::Insert { index, id } => SnapshotChange::Insert { index: *index, id: *id },
                CollectionOp::Remove { id } => SnapshotChange::Remove { id: *id },
                CollectionOp::Move { id, to } => SnapshotChange::Move { id: *id, to: *to },
                CollectionOp::Reset(items) => SnapshotChange::Reset(items.clone()),
            };

            // Compute expected result on our oracle Vec.
            let oracle_next: Option<Vec<u32>> = match &op {
                CollectionOp::Insert { index, id } => {
                    if *index <= oracle_items.len() && !oracle_items.contains(id) {
                        let mut v = oracle_items.clone();
                        v.insert(*index, *id);
                        Some(v)
                    } else {
                        None
                    }
                }
                CollectionOp::Remove { id } => oracle_items.iter().position(|x| x == id).map(|pos| {
                    let mut v = oracle_items.clone();
                    v.remove(pos);
                    v
                }),
                CollectionOp::Move { id, to } => {
                    oracle_items.iter().position(|x| x == id).and_then(|from| {
                        if *to < oracle_items.len() {
                            let mut v = oracle_items.clone();
                            let moved = v.remove(from);
                            v.insert(*to, moved);
                            Some(v)
                        } else {
                            None
                        }
                    })
                }
                CollectionOp::Reset(items) => {
                    let unique: BTreeSet<u32> = items.iter().copied().collect();
                    (unique.len() == items.len()).then(|| items.clone())
                }
            };

            let applied = snapshot.apply(snapshot.generation, next_gen, change);
            match (applied, oracle_next) {
                (Ok(next_snap), Some(expected_items)) => {
                    // Convergence with full-snapshot reconstruction (`rc-inv-013`).
                    let reconstructed = CollectionSnapshot::new(next_gen, expected_items.clone())
                        .expect("reconstructed snapshot");
                    prop_assert_eq!(&next_snap, &reconstructed);

                    // Reconcile active/selected/anchor identities.
                    let reconciled = reconcile_collection_state(
                        &snapshot,
                        &next_snap,
                        &id_state,
                        &disabled_ids,
                        policy,
                    )
                    .expect("reconcile valid next generation");

                    let next_set: BTreeSet<u32> = next_snap.items.iter().copied().collect();
                    // Surviving selected IDs must equal intersection with next_set.
                    let expected_selected: BTreeSet<u32> = id_state
                        .selected
                        .iter()
                        .copied()
                        .filter(|id| next_set.contains(id))
                        .collect();
                    prop_assert_eq!(&reconciled.state.selected, &expected_selected);

                    // If previous active survived and is not disabled, it MUST persist!
                    if let Some(prev_active) = id_state.active
                        && next_set.contains(&prev_active)
                        && !disabled_ids.contains(&prev_active)
                    {
                        prop_assert_eq!(reconciled.state.active, Some(prev_active));
                    }
                    // Active, if present, must exist in next_set and not be disabled.
                    if let Some(active) = reconciled.state.active {
                        prop_assert!(next_set.contains(&active));
                        prop_assert!(!disabled_ids.contains(&active));
                    }
                    if let Some(anchor) = reconciled.state.anchor {
                        prop_assert!(next_set.contains(&anchor));
                    }

                    snapshot = next_snap;
                    oracle_items = expected_items;
                    id_state = reconciled.state;
                    gen_num += 1;
                }
                (Err(_), None) => {}
                (actual, expected) => {
                    prop_assert!(
                        false,
                        "delta mismatch for {op:?}: actual={actual:?}, expected={expected:?}"
                    );
                }
            }
        }
    }

    /// `ViewportState` never overflows or breaks cursor/scroll/visible-range/selection invariants
    /// across randomized movements, selection extensions, and item-count resizes.
    #[test]
    fn viewport_state_bounds_never_overflow(
        initial_items in 0u32..50,
        extent in 1u32..20,
        steps in prop::collection::vec(
            prop_oneof![
                movement_strategy().prop_map(|m| (0u8, Some(m), 0u32)),
                Just((1u8, None, 0u32)), // begin_selection
                movement_strategy().prop_map(|m| (2u8, Some(m), 0u32)), // extend_selection
                Just((3u8, None, 0u32)), // clear_selection
                (0u32..60).prop_map(|n| (4u8, None, n)), // clamp_to_item_count
            ],
            1..50,
        ),
    ) {
        let mut state = ViewportState::new(initial_items, extent).expect("non-zero extent");
        for (kind, mov, new_count) in steps {
            state = match kind {
                0 => state.move_cursor(mov.unwrap()),
                1 => state.begin_selection(),
                2 => state.extend_selection(mov.unwrap()),
                3 => state.clear_selection(),
                _ => state.clamp_to_item_count(new_count),
            };

            let items = state.item_count();
            let vis = state.visible_range();
            prop_assert!(vis.start <= vis.end);
            prop_assert!(vis.end <= items);
            prop_assert!(vis.end - vis.start <= state.viewport_extent());
            if items == 0 {
                prop_assert_eq!(state.cursor(), 0);
                prop_assert_eq!(state.scroll_offset(), 0);
                prop_assert!(state.selection().is_none());
                prop_assert!(vis.is_empty());
            } else {
                prop_assert!(state.cursor() < items);
                prop_assert!(vis.contains(state.cursor()));
                if let Some(sel) = state.selection() {
                    prop_assert!(sel.anchor < items);
                    prop_assert!(sel.focus < items);
                }
            }
        }
    }
}

// ============================================================================
// 4. `ratcore::focus` semantic tree (`rc-inv-007`) & `FocusGraph`
// ============================================================================

#[derive(Debug, Clone)]
enum SemDeltaOp {
    Add {
        id_idx: u8,
        order: u64,
        valid_parent: bool,
        empty_name: bool,
    },
    Remove {
        id_idx: u8,
    },
    ReplaceName {
        id_idx: u8,
        empty_name: bool,
    },
    StaleGen,
    BadReplacementCycle,
}

fn sem_delta_strategy() -> impl Strategy<Value = SemDeltaOp> {
    prop_oneof![
        (1u8..12, 1u64..20, any::<bool>(), any::<bool>()).prop_map(
            |(id_idx, order, valid_parent, empty_name)| SemDeltaOp::Add {
                id_idx,
                order,
                valid_parent,
                empty_name,
            }
        ),
        (1u8..12).prop_map(|id_idx| SemDeltaOp::Remove { id_idx }),
        (1u8..12, any::<bool>())
            .prop_map(|(id_idx, empty_name)| SemDeltaOp::ReplaceName { id_idx, empty_name }),
        Just(SemDeltaOp::StaleGen),
        Just(SemDeltaOp::BadReplacementCycle),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// `rc-inv-007`: Invalid semantic tree deltas/replacements preserve accepted state
    /// bit-for-bit, and every accepted delta converges identically with full-snapshot reconstruction.
    #[test]
    fn semantic_tree_atomic_rejection_and_delta_convergence(
        ops in prop::collection::vec(sem_delta_strategy(), 1..30),
    ) {
        let surface_id = "main";
        let root_id = SemanticNodeId::new("root");
        let root_node = SemanticNode::new(root_id.clone(), surface_id, SemanticRole::Application, "App");
        let initial = SemanticSnapshot::new(
            SemanticGeneration::new(1),
            vec![SemanticSurface::new(surface_id, root_id.clone())],
            vec![root_node.clone()],
        );
        let mut tree = SemanticTree::new(initial, None).expect("valid initial semantic tree");
        let mut oracle_children: BTreeMap<u8, (u64, String)> = BTreeMap::new();
        let mut current_gen = 1u64;

        for op in ops {
            let before_snap = tree.snapshot().clone();
            match op {
                SemDeltaOp::Add {
                    id_idx,
                    order,
                    valid_parent,
                    empty_name,
                } => {
                    let node_id = SemanticNodeId::new(format!("btn-{id_idx}"));
                    let parent = if valid_parent {
                        root_id.clone()
                    } else {
                        SemanticNodeId::new("nonexistent-parent")
                    };
                    let name = if empty_name {
                        String::new()
                    } else {
                        format!("Button {id_idx}")
                    };
                    let node = SemanticNode::new(node_id, surface_id, SemanticRole::Button, name.clone())
                        .child_of(parent, order);
                    let update = SemanticUpdate {
                        base_generation: SemanticGeneration::new(current_gen),
                        generation: SemanticGeneration::new(current_gen + 1),
                        operations: vec![SemanticUpdateOperation::Add(node)],
                    };
                    let change = tree.apply(&update, None);

                    let order_taken = oracle_children.values().any(|(o, _)| *o == order);
                    let should_accept = valid_parent
                        && !empty_name
                        && !oracle_children.contains_key(&id_idx)
                        && !order_taken;

                    prop_assert_eq!(change.accepted, should_accept);
                    if should_accept {
                        current_gen += 1;
                        oracle_children.insert(id_idx, (order, name));
                        prop_assert!(change.issues.is_empty());
                        prop_assert_eq!(change.generation, SemanticGeneration::new(current_gen));
                    } else {
                        prop_assert!(!change.issues.is_empty());
                        prop_assert_eq!(tree.snapshot(), &before_snap);
                        prop_assert_eq!(change.generation, before_snap.generation);
                    }
                }
                SemDeltaOp::Remove { id_idx } => {
                    let node_id = SemanticNodeId::new(format!("btn-{id_idx}"));
                    let update = SemanticUpdate {
                        base_generation: SemanticGeneration::new(current_gen),
                        generation: SemanticGeneration::new(current_gen + 1),
                        operations: vec![SemanticUpdateOperation::Remove(node_id)],
                    };
                    let change = tree.apply(&update, None);
                    let should_accept = oracle_children.contains_key(&id_idx);
                    prop_assert_eq!(change.accepted, should_accept);
                    if should_accept {
                        current_gen += 1;
                        oracle_children.remove(&id_idx);
                    } else {
                        prop_assert_eq!(tree.snapshot(), &before_snap);
                    }
                }
                SemDeltaOp::ReplaceName { id_idx, empty_name } => {
                    let node_id = SemanticNodeId::new(format!("btn-{id_idx}"));
                    let order = oracle_children.get(&id_idx).map_or(99, |(o, _)| *o);
                    let name = if empty_name {
                        String::new()
                    } else {
                        format!("Renamed {id_idx} g{current_gen}")
                    };
                    let node = SemanticNode::new(node_id, surface_id, SemanticRole::Button, name.clone())
                        .child_of(root_id.clone(), order);
                    let update = SemanticUpdate {
                        base_generation: SemanticGeneration::new(current_gen),
                        generation: SemanticGeneration::new(current_gen + 1),
                        operations: vec![SemanticUpdateOperation::Replace(node)],
                    };
                    let change = tree.apply(&update, None);
                    let should_accept = oracle_children.contains_key(&id_idx) && !empty_name;
                    prop_assert_eq!(change.accepted, should_accept);
                    if should_accept {
                        current_gen += 1;
                        oracle_children.insert(id_idx, (order, name));
                    } else {
                        prop_assert_eq!(tree.snapshot(), &before_snap);
                    }
                }
                SemDeltaOp::StaleGen => {
                    let update = SemanticUpdate {
                        base_generation: SemanticGeneration::new(current_gen.saturating_sub(1)),
                        generation: SemanticGeneration::new(current_gen + 1),
                        operations: vec![],
                    };
                    let change = tree.apply(&update, None);
                    if current_gen > 0 {
                        prop_assert!(!change.accepted);
                        prop_assert_eq!(tree.snapshot(), &before_snap);
                    }
                }
                SemDeltaOp::BadReplacementCycle => {
                    // Two nodes pointing to each other as parents -> must be atomically rejected.
                    let n1 = SemanticNode::new("c1", surface_id, SemanticRole::Group, "C1")
                        .child_of("c2", 1);
                    let n2 = SemanticNode::new("c2", surface_id, SemanticRole::Group, "C2")
                        .child_of("c1", 2);
                    let bad = SemanticSnapshot::new(
                        SemanticGeneration::new(current_gen + 1),
                        vec![SemanticSurface::new(surface_id, root_id.clone())],
                        vec![root_node.clone(), n1, n2],
                    );
                    let change = tree.replace(bad, None);
                    prop_assert!(!change.accepted);
                    prop_assert!(!change.issues.is_empty());
                    prop_assert_eq!(tree.snapshot(), &before_snap);
                }
            }

            // Convergence check (`rc-inv-007`): full-snapshot reconstruction matches incremental tree!
            let mut full_nodes = vec![root_node.clone()];
            for (&id_idx, (order, name)) in &oracle_children {
                full_nodes.push(
                    SemanticNode::new(format!("btn-{id_idx}"), surface_id, SemanticRole::Button, name.clone())
                        .child_of(root_id.clone(), *order),
                );
            }
            let reconstructed = SemanticTree::new(
                SemanticSnapshot::new(
                    SemanticGeneration::new(current_gen),
                    vec![SemanticSurface::new(surface_id, root_id.clone())],
                    full_nodes,
                ),
                None,
            )
            .expect("oracle reconstructed snapshot must be valid");

            // Node sets and metadata must match identically (comparing as maps by id).
            let tree_map: BTreeMap<_, _> = tree
                .snapshot()
                .nodes
                .iter()
                .map(|n| (n.id.clone(), n.clone()))
                .collect();
            let full_map: BTreeMap<_, _> = reconstructed
                .snapshot()
                .nodes
                .iter()
                .map(|n| (n.id.clone(), n.clone()))
                .collect();
            prop_assert_eq!(tree_map, full_map);
            prop_assert_eq!(tree.snapshot().generation, reconstructed.snapshot().generation);
        }
    }

    /// `FocusGraph` traversal never activates disabled or hidden nodes.
    #[test]
    fn focus_graph_never_activates_disabled_or_hidden_nodes(
        flags in prop::collection::vec((any::<bool>(), any::<bool>()), 1..10),
        steps in 1usize..20,
    ) {
        let mut graph = FocusGraph::new().with_scope(FocusScope::root("root", "Root"));
        let mut eligible_ids = BTreeSet::new();

        for (i, (disabled, hidden)) in flags.into_iter().enumerate() {
            let id = format!("node-{i}");
            let mut node = FocusNode::new(id.clone(), "root", FocusRole::Button, format!("Node {i}"));
            if disabled {
                node = node.disabled();
            }
            if hidden {
                node = node.hidden();
            }
            if !disabled && !hidden {
                eligible_ids.insert(id);
            }
            graph = graph.with_node(node);
        }

        if eligible_ids.is_empty() {
            prop_assert!(graph.activate_first().is_err());
        } else {
            let mut g = graph.activate_first().expect("at least one eligible");
            for step in 0..steps {
                let active = g.active_id().expect("active node").as_str().to_string();
                prop_assert!(eligible_ids.contains(&active));
                let next = if step % 2 == 0 {
                    g.clone().move_next()
                } else {
                    g.clone().move_previous()
                };
                if let Ok((next_graph, _)) = next {
                    g = next_graph;
                }
            }
        }
    }
}

// ============================================================================
// 5. `ratcore::headless_components` (`TabsState` / `reduce_tabs`, `rc-inv-015`)
// ============================================================================

fn build_tabs_catalog(specs: &[(u8, bool, bool)]) -> TabsCatalog {
    let mut seen = BTreeSet::new();
    let mut tabs = Vec::new();
    let mut panels = Vec::new();
    for &(id_num, is_disabled, is_hidden) in specs {
        if !seen.insert(id_num) {
            continue;
        }
        let tab_id = TabId::new(format!("tab-{id_num}"));
        let panel_id = TabPanelId::new(format!("panel-{id_num}"));
        let slot_id = TabSlotId::new(format!("slot-{id_num}"));
        tabs.push(TabDescriptor {
            id: tab_id,
            panel_id: panel_id.clone(),
            label: format!("Tab {id_num}"),
            is_disabled,
            is_hidden,
        });
        panels.push(TabPanelDescriptor {
            id: panel_id,
            slot_id,
        });
    }
    TabsCatalog { tabs, panels }
}

#[derive(Debug, Clone)]
enum TabOp {
    MoveNext,
    MovePrevious,
    MoveFirst,
    MoveLast,
    Focus(u8),
    ActivateFocused,
    PointerActivate(u8),
    Commit(u8),
    TogglePolicy(bool),
    ToggleOrientation(bool),
    ReplaceCatalog(Vec<(u8, bool, bool)>),
}

fn tab_op_strategy() -> impl Strategy<Value = TabOp> {
    prop_oneof![
        3 => Just(TabOp::MoveNext),
        3 => Just(TabOp::MovePrevious),
        1 => Just(TabOp::MoveFirst),
        1 => Just(TabOp::MoveLast),
        2 => (0u8..8).prop_map(TabOp::Focus),
        2 => Just(TabOp::ActivateFocused),
        2 => (0u8..8).prop_map(TabOp::PointerActivate),
        2 => (0u8..8).prop_map(TabOp::Commit),
        1 => any::<bool>().prop_map(TabOp::TogglePolicy),
        1 => any::<bool>().prop_map(TabOp::ToggleOrientation),
        2 => prop::collection::vec((0u8..8, any::<bool>(), any::<bool>()), 1..8)
            .prop_map(TabOp::ReplaceCatalog),
    ]
}

fn assert_tabs_invariants(state: &TabsState) {
    let selected = state
        .catalog()
        .tab(state.selected())
        .expect("selected tab must exist in catalog");
    assert!(
        !selected.is_disabled && !selected.is_hidden,
        "selected tab {:?} must never be disabled or hidden",
        selected.id
    );

    let focused = state
        .catalog()
        .tab(state.focused())
        .expect("focused tab must exist in catalog");
    assert!(
        !focused.is_disabled && !focused.is_hidden,
        "focused tab {:?} must never be disabled or hidden",
        focused.id
    );

    // Projection consistency (`rc-inv-015`).
    let proj = project_tabs(state);
    assert!(
        proj.semantic_issues.is_empty(),
        "projection emitted semantic issues: {:?}",
        proj.semantic_issues
    );
    assert_eq!(proj.generation, state.generation());
    assert_eq!(proj.list.orientation, state.orientation());
    assert_eq!(proj.list.activation, state.activation());

    let selected_parts: Vec<_> = proj.tabs.iter().filter(|t| t.is_selected()).collect();
    assert_eq!(selected_parts.len(), 1);
    assert_eq!(&selected_parts[0].id, state.selected());
    assert!(!selected_parts[0].is_disabled());
    assert!(!selected_parts[0].is_hidden());

    let focused_parts: Vec<_> = proj.tabs.iter().filter(|t| t.is_focused()).collect();
    assert_eq!(focused_parts.len(), 1);
    assert_eq!(&focused_parts[0].id, state.focused());
    assert!(!focused_parts[0].is_disabled());
    assert!(!focused_parts[0].is_hidden());

    let active_panels: Vec<_> = proj.panels.iter().filter(|p| p.is_active).collect();
    assert_eq!(active_panels.len(), 1);
    assert_eq!(active_panels[0].id, selected.panel_id);
    assert!(!active_panels[0].is_hidden);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// `rc-inv-015`: Under arbitrary select/next/prev/hide/disable/replace sequences,
    /// `TabsState` never selects or focuses a hidden/disabled tab, preserves valid state on
    /// rejected catalog replacements, and keeps `project_tabs` 100% consistent with state.
    #[test]
    fn tabs_reducer_preserves_eligibility_and_projection_invariants(
        ops in prop::collection::vec(tab_op_strategy(), 1..40),
    ) {
        let initial_catalog = build_tabs_catalog(&[
            (0, false, false),
            (1, false, false),
            (2, true, false),
            (3, false, true),
            (4, false, false),
        ]);
        let mut state = TabsState::new(
            initial_catalog,
            TabId::new("tab-0"),
            TabId::new("tab-0"),
            TabsOrientation::Horizontal,
            TabsActivationPolicy::Automatic,
        )
        .expect("valid initial tabs");

        assert_tabs_invariants(&state);

        for op in ops {
            let before = state.clone();
            let msg = match op {
                TabOp::MoveNext => TabsMessage::MoveNext,
                TabOp::MovePrevious => TabsMessage::MovePrevious,
                TabOp::MoveFirst => TabsMessage::MoveFirst,
                TabOp::MoveLast => TabsMessage::MoveLast,
                TabOp::Focus(id) => TabsMessage::FocusTab(TabId::new(format!("tab-{id}"))),
                TabOp::ActivateFocused => TabsMessage::ActivateFocused,
                TabOp::PointerActivate(id) => {
                    TabsMessage::PointerActivate(TabId::new(format!("tab-{id}")))
                }
                TabOp::Commit(id) => TabsMessage::CommitSelection(TabId::new(format!("tab-{id}"))),
                TabOp::TogglePolicy(auto) => TabsMessage::SetActivationPolicy(if auto {
                    TabsActivationPolicy::Automatic
                } else {
                    TabsActivationPolicy::Manual
                }),
                TabOp::ToggleOrientation(horiz) => TabsMessage::SetOrientation(if horiz {
                    TabsOrientation::Horizontal
                } else {
                    TabsOrientation::Vertical
                }),
                TabOp::ReplaceCatalog(specs) => {
                    TabsMessage::ReplaceCatalog(build_tabs_catalog(&specs))
                }
            };

            let tr = reduce_tabs(&mut state, msg);
            if tr.kind == TabsTransitionKind::Rejected {
                prop_assert_eq!(&state, &before, "rejected tabs transition mutated state");
                prop_assert!(!tr.diagnostics.is_empty());
            } else {
                // Follow any SelectionProposed intents just like a host adapter.
                for intent in tr.intents {
                    let TabsIntent::SelectionProposed { tab_id, .. } = intent;
                    let commit_tr = reduce_tabs(&mut state, TabsMessage::CommitSelection(tab_id));
                    prop_assert_ne!(commit_tr.kind, TabsTransitionKind::Rejected);
                }
            }
            assert_tabs_invariants(&state);
        }
    }
}

// ============================================================================
// 6. `ratcore::docking` (`DockLayout` / `apply_intent`)
// ============================================================================

#[derive(Debug, Clone)]
enum DockOp {
    Split {
        panel_num: u8,
        horiz: bool,
        num: u16,
        den: u16,
    },
    Tab {
        panel_num: u8,
    },
    Focus {
        panel_num: u8,
    },
    Float {
        panel_num: u8,
    },
    ResizeRoot {
        num: u16,
        den: u16,
    },
    TryInvalidEmptyPanel,
}

fn dock_op_strategy() -> impl Strategy<Value = DockOp> {
    prop_oneof![
        3 => (0u8..12, any::<bool>(), 1u16..5, 2u16..8).prop_map(|(panel_num, horiz, num, den)| {
            let num = num.min(den - 1).max(1);
            DockOp::Split { panel_num, horiz, num, den }
        }),
        2 => (0u8..12).prop_map(|panel_num| DockOp::Tab { panel_num }),
        3 => (0u8..12).prop_map(|panel_num| DockOp::Focus { panel_num }),
        2 => (0u8..12).prop_map(|panel_num| DockOp::Float { panel_num }),
        1 => (1u16..5, 2u16..8).prop_map(|(num, den)| {
            let num = num.min(den - 1).max(1);
            DockOp::ResizeRoot { num, den }
        }),
        1 => Just(DockOp::TryInvalidEmptyPanel),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// `DockLayout` preserves tree validity, unique panel IDs, valid focus, lossless snapshot
    /// round-tripping, and complete region projection across randomized docking sequences.
    #[test]
    fn docking_layout_preserves_tree_focus_and_projection_invariants(
        ops in prop::collection::vec(dock_op_strategy(), 1..30),
    ) {
        let mut layout = DockLayout::new("panel-0");
        let viewport = DockRect::new(0, 0, 200, 80);

        for op in ops {
            let before = layout.clone();
            let intent = match op {
                DockOp::Split { panel_num, horiz, num, den } => DockIntent::new(
                    DockRenderer::Tui,
                    DockOperation::SplitFocused {
                        panel: PanelId::new(format!("panel-{panel_num}")),
                        axis: if horiz { DockAxis::Horizontal } else { DockAxis::Vertical },
                        ratio: SplitRatio::new(num, den).expect("valid ratio"),
                    },
                ),
                DockOp::Tab { panel_num } => DockIntent::new(
                    DockRenderer::Web,
                    DockOperation::TabFocused {
                        panel: PanelId::new(format!("panel-{panel_num}")),
                    },
                ),
                DockOp::Focus { panel_num } => DockIntent::new(
                    DockRenderer::Tui,
                    DockOperation::Focus(PanelId::new(format!("panel-{panel_num}"))),
                ),
                DockOp::Float { panel_num } => DockIntent::new(
                    DockRenderer::Web,
                    DockOperation::Float(FloatingPanel::new(format!("panel-{panel_num}"))),
                ),
                DockOp::ResizeRoot { num, den } => DockIntent::new(
                    DockRenderer::Tui,
                    DockOperation::ResizeRoot(SplitRatio::new(num, den).expect("valid ratio")),
                ),
                DockOp::TryInvalidEmptyPanel => DockIntent::new(
                    DockRenderer::Tui,
                    DockOperation::TabFocused {
                        panel: PanelId::new(""),
                    },
                ),
            };

            match apply_intent(layout.clone(), intent) {
                Ok(next) => {
                    layout = next;
                }
                Err(_) => {
                    // Failed operations never corrupt `before`.
                    layout = before;
                }
            }

            // Tree & focus invariants
            prop_assert!(layout.validate().is_ok());
            let ids = layout.panel_ids();
            prop_assert!(!ids.is_empty());
            let unique: BTreeSet<_> = ids.iter().cloned().collect();
            prop_assert_eq!(unique.len(), ids.len(), "duplicate panel IDs in docking tree");
            let focus = layout.focus.as_ref().expect("non-empty layout must have focus");
            prop_assert!(unique.contains(focus), "dangling focus {:?}", focus);

            // Lossless snapshot -> restore round-trip
            let restored = DockLayout::restore(layout.snapshot()).expect("valid snapshot restores");
            prop_assert_eq!(&restored, &layout);

            // Region projection includes the focused panel and every floating panel,
            // contains no unknown panel IDs, and keeps docked rects inside the viewport.
            let regions = layout.project_regions(viewport);
            prop_assert!(!regions.is_empty());
            prop_assert!(regions.len() <= ids.len());
            prop_assert!(regions.contains_key(focus), "focused panel {:?} missing from regions", focus);
            let floating_ids: BTreeSet<_> = layout.floating.iter().map(|f| &f.panel).collect();
            for (panel_id, rect) in &regions {
                prop_assert!(unique.contains(panel_id));
                if !floating_ids.contains(panel_id) {
                    prop_assert!(u32::from(rect.x) + u32::from(rect.width) <= u32::from(viewport.width));
                    prop_assert!(u32::from(rect.y) + u32::from(rect.height) <= u32::from(viewport.height));
                }
            }
            for f in &layout.floating {
                prop_assert_eq!(regions.get(&f.panel), Some(&f.rect));
            }
        }
    }
}
