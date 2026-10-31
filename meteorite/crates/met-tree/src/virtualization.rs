//! Flattened DOM tree adapter for shared virtualization and semantics.

use std::collections::BTreeSet;

use crate::model::VisibleRow;

/// Shared visual and semantic projection for a DOM tree.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeVirtualizationProjection {
    /// Pure visual materialization plan in normalized CSS units.
    pub plan: ratcore::viewport::MaterializationPlan<String>,
    /// Full semantic collection metadata, independent of mounted rows.
    pub semantics: Vec<ratcore::viewport::CollectionSemanticProjection<String>>,
    /// Explicit DOM semantic exposure policy for this existing all-row pilot.
    pub offscreen_policy: ratcore::viewport::OffscreenSemanticPolicy,
}

/// Reconciles controlled DOM-tree active/selection identity after flattening changes.
pub fn reconcile_tree_state(
    previous_rows: &[VisibleRow],
    candidate_rows: &[VisibleRow],
    state: &ratcore::viewport::CollectionIdentityState<String>,
    disabled: &BTreeSet<String>,
) -> Result<ratcore::viewport::IdentityReconciliation<String>, ratcore::viewport::CollectionDiagnostic> {
    let first = ratcore::viewport::CollectionGeneration::new(1)?;
    let second = ratcore::viewport::CollectionGeneration::new(2)?;
    let previous =
        ratcore::viewport::CollectionSnapshot::new(first, previous_rows.iter().map(|row| row.id.clone()).collect())?;
    let candidate =
        ratcore::viewport::CollectionSnapshot::new(second, candidate_rows.iter().map(|row| row.id.clone()).collect())?;
    // A collapse hides the active row's subtree: repair to the heading that hid it.
    let rows_by_depth: Vec<(String, usize)> = previous_rows.iter().map(|row| (row.id.clone(), row.depth)).collect();
    let candidate_ids: Vec<String> = candidate_rows.iter().map(|row| row.id.clone()).collect();
    let ancestor = state.active.as_ref().and_then(|active| {
        ratcore::viewport::nearest_surviving_ancestor(&rows_by_depth, &candidate_ids, active, disabled)
    });
    ratcore::viewport::reconcile_collection_state_preferring(
        &previous,
        &candidate,
        state,
        disabled,
        ancestor.as_ref(),
        ratcore::viewport::IdentityRepairPolicy::NearestSurvivor,
    )
}

/// Projects an existing flattened tree order without reading DOM measurements.
pub fn project_tree_rows(
    generation: ratcore::viewport::CollectionGeneration,
    measurement_generation: u64,
    rows: &[VisibleRow],
    viewport_start: f64,
    viewport_extent: ratcore::viewport::LogicalExtent,
    estimated_row_extent: ratcore::viewport::LogicalExtent,
    measurements: Vec<ratcore::viewport::ItemMeasurement<String>>,
    selected: &BTreeSet<String>,
    disabled: &BTreeSet<String>,
) -> Result<TreeVirtualizationProjection, ratcore::viewport::CollectionDiagnostic> {
    let snapshot =
        ratcore::viewport::CollectionSnapshot::new(generation, rows.iter().map(|row| row.id.clone()).collect())?;
    let request = ratcore::viewport::MaterializationRequest {
        collection_generation: generation,
        measurement_generation,
        viewport_start,
        viewport_extent,
        uniform_extent: None,
        measurements,
        estimated_extent: estimated_row_extent,
        overscan: estimated_row_extent.get(),
        anchor: None,
        scroll_to: None,
    };
    let plan = ratcore::viewport::materialize_collection(&snapshot, &request)?;
    let semantic_inputs = rows
        .iter()
        .map(|row| ratcore::viewport::CollectionSemanticInput {
            id: row.id.clone(),
            level: u64::try_from(row.depth.saturating_add(1)).unwrap_or(u64::MAX),
            position: u64::try_from(row.position).unwrap_or(u64::MAX),
            set_size: u64::try_from(row.set_size).unwrap_or(u64::MAX),
            selected: selected.contains(&row.id),
            expanded: row.has_children.then_some(row.is_expanded),
            disabled: disabled.contains(&row.id),
        })
        .collect::<Vec<_>>();
    let offscreen_policy = ratcore::viewport::OffscreenSemanticPolicy::FullCollection;
    let semantics =
        ratcore::viewport::project_collection_semantics(&semantic_inputs, &plan.materialized, &offscreen_policy)?;
    Ok(TreeVirtualizationProjection {
        plan,
        semantics,
        offscreen_policy,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::TreeItem;
    use crate::model::compute_visible_rows;

    #[test]
    fn expansion_order_keeps_full_semantics_separate_from_css_window() {
        let items = vec![
            TreeItem::new("root", "Root"),
            TreeItem::new("child", "Child").parent("root"),
        ];
        let rows = compute_visible_rows(&items, &BTreeSet::from(["root".to_string()]));
        let projection = project_tree_rows(
            ratcore::viewport::CollectionGeneration::new(1).unwrap(),
            1,
            &rows,
            0.0,
            ratcore::viewport::LogicalExtent::new(20.0).unwrap(),
            ratcore::viewport::LogicalExtent::new(20.0).unwrap(),
            vec![ratcore::viewport::ItemMeasurement {
                id: "root".to_string(),
                extent: ratcore::viewport::LogicalExtent::new(50.0).unwrap(),
            }],
            &BTreeSet::from(["child".to_string()]),
            &BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(projection.plan.visible, vec!["root"]);
        assert_eq!(projection.semantics.len(), 2);
        assert_eq!(projection.semantics[1].level, 2);
        assert!(!projection.semantics[1].materialized);

        let collapsed = compute_visible_rows(&items, &BTreeSet::new());
        let state = ratcore::viewport::CollectionIdentityState {
            active: Some("child".to_string()),
            selected: BTreeSet::from(["child".to_string()]),
            anchor: Some("child".to_string()),
        };
        let repaired = reconcile_tree_state(&rows, &collapsed, &state, &BTreeSet::new()).unwrap();
        assert_eq!(repaired.state.active.as_deref(), Some("root"));
        assert!(repaired.state.selected.is_empty());
        assert_eq!(repaired.state.anchor.as_deref(), Some("root"));
    }
}
