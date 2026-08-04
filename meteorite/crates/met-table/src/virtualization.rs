//! DOM table normalization into shared collection materialization.

/// Stable row identity owned by a Meteorite table domain.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableRowKey(String);

impl TableRowKey {
    /// Creates a non-empty table row key.
    pub fn new(value: impl Into<String>) -> Result<Self, &'static str> {
        let value = value.into();
        (!value.trim().is_empty()).then_some(Self(value)).ok_or("table row key must not be empty")
    }

    /// Returns its domain value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for TableRowKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Builds an immutable DOM table order without DOM row objects.
pub fn table_row_snapshot(
    generation: ratcore::viewport::CollectionGeneration,
    row_ids: Vec<TableRowKey>,
) -> Result<ratcore::viewport::CollectionSnapshot<TableRowKey>, ratcore::viewport::CollectionDiagnostic> {
    ratcore::viewport::CollectionSnapshot::new(generation, row_ids)
}

/// Delegates checked CSS-unit row materialization to Ratcore.
pub fn project_table_rows(
    snapshot: &ratcore::viewport::CollectionSnapshot<TableRowKey>,
    request: &ratcore::viewport::MaterializationRequest<TableRowKey>,
) -> Result<ratcore::viewport::MaterializationPlan<TableRowKey>, ratcore::viewport::CollectionDiagnostic> {
    ratcore::viewport::materialize_collection(snapshot, request)
}

/// Delegates DOM-table identity repair to the shared core.
pub fn reconcile_table_state(
    previous: &ratcore::viewport::CollectionSnapshot<TableRowKey>,
    candidate: &ratcore::viewport::CollectionSnapshot<TableRowKey>,
    state: &ratcore::viewport::CollectionIdentityState<TableRowKey>,
    disabled: &std::collections::BTreeSet<TableRowKey>,
) -> Result<ratcore::viewport::IdentityReconciliation<TableRowKey>, ratcore::viewport::CollectionDiagnostic> {
    ratcore::viewport::reconcile_collection_state(
        previous,
        candidate,
        state,
        disabled,
        ratcore::viewport::IdentityRepairPolicy::NearestSurvivor,
    )
}

/// Builds semantic table evidence explicitly classified as CSS pixels.
#[must_use]
pub fn table_projection_evidence(
    plan: &ratcore::viewport::MaterializationPlan<TableRowKey>,
    state: &ratcore::viewport::CollectionIdentityState<TableRowKey>,
) -> ratcore::viewport::CollectionProjectionEvidence {
    ratcore::viewport::collection_projection_evidence(
        plan,
        state,
        ratcore::viewport::CollectionCoordinateFamily::CssPixels,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_measurements_change_window_without_changing_domain_identity() {
        let first = ratcore::viewport::CollectionGeneration::new(1).unwrap();
        let second = ratcore::viewport::CollectionGeneration::new(2).unwrap();
        let alpha = TableRowKey::new("row-7").unwrap();
        let beta = TableRowKey::new("row-9").unwrap();
        let snapshot = table_row_snapshot(first, vec![alpha.clone(), beta.clone()]).unwrap();
        let reordered = snapshot
            .apply(
                first,
                second,
                ratcore::viewport::SnapshotChange::Move {
                    id: beta.clone(),
                    to: 0,
                },
            )
            .unwrap();
        let request = ratcore::viewport::MaterializationRequest {
            collection_generation: second,
            measurement_generation: 3,
            viewport_start: 0.0,
            viewport_extent: ratcore::viewport::LogicalExtent::new(40.0).unwrap(),
            uniform_extent: None,
            measurements: vec![ratcore::viewport::ItemMeasurement {
                id: beta.clone(),
                extent: ratcore::viewport::LogicalExtent::new(30.0).unwrap(),
            }],
            estimated_extent: ratcore::viewport::LogicalExtent::new(20.0).unwrap(),
            overscan: 20.0,
            anchor: None,
            scroll_to: Some((alpha.clone(), ratcore::viewport::ScrollAlignment::Nearest)),
        };
        let plan = project_table_rows(&reordered, &request).unwrap();
        assert_eq!(plan.visible, vec![beta.clone(), alpha.clone()]);
        assert_eq!(plan.scroll_request.as_ref().unwrap().id, alpha);
        let state = ratcore::viewport::CollectionIdentityState {
            active: Some(alpha.clone()),
            selected: std::collections::BTreeSet::from([alpha.clone()]),
            anchor: Some(beta.clone()),
        };
        let reconciled =
            reconcile_table_state(&snapshot, &reordered, &state, &std::collections::BTreeSet::from([alpha])).unwrap();
        assert_eq!(reconciled.state.active, Some(beta));
        assert_eq!(reconciled.state.selected, state.selected);
        let evidence = table_projection_evidence(&plan, &reconciled.state);
        assert_eq!(evidence.requested_ids, vec!["row-9", "row-7"]);
    }
}
