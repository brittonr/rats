//! Iced-owned measurement and materialization for virtualized tables.
//!
//! The adapter owns the collection generation, the renderer-measured row
//! height, the viewport extent, and the scroll offset. Ratcore's
//! [`ratcore::viewport`] owns identity validation, offset arithmetic,
//! materialization bounds, and semantic evidence. Iced only measures, scrolls,
//! and draws the materialized window.

use ratcore::viewport::{
    CollectionDiagnostic, CollectionGeneration, CollectionSnapshot, LogicalExtent,
    MaterializationPlan, MaterializationRequest, ScrollAlignment,
};

/// Row count of the checked `iced-showcase` virtualized table fixture.
pub const ICED_VIRTUALIZED_ROW_COUNT: usize = 100_000;
/// Iced-measured row height of the checked fixture, in logical pixels.
pub const ICED_VIRTUALIZED_ROW_HEIGHT: f32 = 18.0;
/// Iced-measured viewport extent of the checked fixture, in logical pixels.
pub const ICED_VIRTUALIZED_VIEWPORT_EXTENT: f32 = 180.0;
/// Collection generation consumed by the checked fixture.
pub const ICED_VIRTUALIZED_COLLECTION_GENERATION: u64 = 5;
/// Iced measurement generation consumed by the checked fixture.
pub const ICED_VIRTUALIZED_MEASUREMENT_GENERATION: u64 = 7;

/// Stable identity of one Iced table row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IcedTableRowId(u64);

impl IcedTableRowId {
    /// Creates a stable row identity.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the domain value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for IcedTableRowId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

/// One row in the materialized Iced window.
#[derive(Debug, Clone, PartialEq)]
pub struct IcedTableWindowRow {
    /// Stable identity preserved across scrolls and collection changes.
    pub id: IcedTableRowId,
    /// Current presentation index.
    pub index: usize,
    /// Logical offset from collection start.
    pub offset: f64,
    /// Measured row extent.
    pub extent: f64,
    /// Whether the row intersects the non-overscanned viewport.
    pub visible: bool,
}

/// Iced adapter state for one virtualized table fixture.
#[derive(Debug, Clone, PartialEq)]
pub struct IcedVirtualizedTable {
    snapshot: CollectionSnapshot<IcedTableRowId>,
    measurement_generation: u64,
    row_height: LogicalExtent,
    viewport_extent: LogicalExtent,
    viewport_start: f64,
    overscan: f64,
}

impl IcedVirtualizedTable {
    /// Builds a table from stable row ids and Iced-measured geometry.
    ///
    /// # Errors
    ///
    /// Returns the shared collection diagnostic for an invalid generation,
    /// duplicate row id, invalid height/extent, or negative overscan.
    pub fn new(
        row_ids: Vec<IcedTableRowId>,
        collection_generation: u64,
        measurement_generation: u64,
        row_height: f32,
        viewport_extent: f32,
        overscan: f64,
    ) -> Result<Self, CollectionDiagnostic> {
        let generation = CollectionGeneration::new(collection_generation)?;
        let snapshot = CollectionSnapshot::new(generation, row_ids)?;
        let row_height = LogicalExtent::new(f64::from(row_height))?;
        let viewport_extent = LogicalExtent::new(f64::from(viewport_extent))?;
        if !overscan.is_finite() || overscan < 0.0 {
            return Err(CollectionDiagnostic::new(
                ratcore::viewport::CollectionDiagnosticCode::InvalidOverscan,
                "overscan",
            ));
        }
        Ok(Self {
            snapshot,
            measurement_generation,
            row_height,
            viewport_extent,
            viewport_start: 0.0,
            overscan,
        })
    }

    /// Returns the immutable collection snapshot.
    #[must_use]
    pub const fn snapshot(&self) -> &CollectionSnapshot<IcedTableRowId> {
        &self.snapshot
    }

    /// Returns the Iced-measured row height.
    #[must_use]
    pub const fn row_height(&self) -> LogicalExtent {
        self.row_height
    }

    /// Returns the Iced-measured viewport extent.
    #[must_use]
    pub const fn viewport_extent(&self) -> LogicalExtent {
        self.viewport_extent
    }

    /// Returns the current logical viewport start.
    #[must_use]
    pub const fn viewport_start(&self) -> f64 {
        self.viewport_start
    }

    /// Returns the current materialization plan.
    ///
    /// # Errors
    ///
    /// Returns the shared collection diagnostic for an invalid request or
    /// arithmetic overflow.
    pub fn materialize(&self) -> Result<MaterializationPlan<IcedTableRowId>, CollectionDiagnostic> {
        self.request(None)
            .and_then(|request| ratcore::viewport::materialize_collection(&self.snapshot, &request))
    }

    /// Materializes the window at one explicit scroll offset.
    ///
    /// # Errors
    ///
    /// Returns the shared collection diagnostic for an invalid offset.
    pub fn materialize_at(
        &self,
        offset: f64,
    ) -> Result<MaterializationPlan<IcedTableRowId>, CollectionDiagnostic> {
        if !offset.is_finite() {
            return Err(CollectionDiagnostic::new(
                ratcore::viewport::CollectionDiagnosticCode::InvalidExtent,
                "offset",
            ));
        }
        let mut candidate = self.clone();
        candidate.scroll_to_offset(offset)?;
        candidate.materialize()
    }

    /// Scrolls to one clamped logical offset.
    ///
    /// # Errors
    ///
    /// Returns the shared collection diagnostic when the offset is not finite.
    pub fn scroll_to_offset(&mut self, offset: f64) -> Result<(), CollectionDiagnostic> {
        let plan = self.request(None).and_then(|request| {
            ratcore::viewport::materialize_collection(&self.snapshot, &request)
        })?;
        self.viewport_start = clamp_offset(offset, plan.total_extent, self.viewport_extent.get());
        Ok(())
    }

    /// Scrolls by whole measured pages, clamped to the collection.
    ///
    /// # Errors
    ///
    /// Returns the shared collection diagnostic for arithmetic overflow.
    pub fn scroll_by_pages(&mut self, pages: i64) -> Result<(), CollectionDiagnostic> {
        let plan = self.request(None).and_then(|request| {
            ratcore::viewport::materialize_collection(&self.snapshot, &request)
        })?;
        let page = self.viewport_extent.get();
        let delta = page * pages as f64;
        if !delta.is_finite() {
            return Err(CollectionDiagnostic::new(
                ratcore::viewport::CollectionDiagnosticCode::InvalidExtent,
                "page-delta",
            ));
        }
        self.viewport_start = clamp_offset(self.viewport_start + delta, plan.total_extent, page);
        Ok(())
    }

    /// Scrolls to one row identity and returns the shared scroll request.
    ///
    /// # Errors
    ///
    /// Returns the shared collection diagnostic when the row is absent.
    pub fn scroll_to_row(
        &mut self,
        id: IcedTableRowId,
        alignment: ScrollAlignment,
    ) -> Result<MaterializationPlan<IcedTableRowId>, CollectionDiagnostic> {
        let request = self.request(Some((id, alignment)))?;
        let plan = ratcore::viewport::materialize_collection(&self.snapshot, &request)?;
        if let Some(scroll) = &plan.scroll_request {
            self.viewport_start = clamp_offset(
                scroll.viewport_start,
                plan.total_extent,
                self.viewport_extent.get(),
            );
        }
        self.materialize()
    }

    /// Returns the number of measured pages in the collection.
    ///
    /// # Errors
    ///
    /// Returns the shared collection diagnostic when the total extent overflows.
    pub fn page_count(&self) -> Result<u64, CollectionDiagnostic> {
        let plan = self.materialize()?;
        let pages = plan.total_extent / self.viewport_extent.get();
        Ok(pages.ceil().max(1.0) as u64)
    }

    /// Materializes only the rows the Iced view should build.
    ///
    /// # Errors
    ///
    /// Returns the shared collection diagnostic for an invalid request.
    pub fn window_rows(&self) -> Result<Vec<IcedTableWindowRow>, CollectionDiagnostic> {
        let plan = self.materialize()?;
        Ok(plan
            .materialized
            .iter()
            .map(|item| IcedTableWindowRow {
                id: item.id,
                index: item.index,
                offset: item.offset,
                extent: item.extent,
                visible: item.visible,
            })
            .collect())
    }

    fn request(
        &self,
        scroll_to: Option<(IcedTableRowId, ScrollAlignment)>,
    ) -> Result<MaterializationRequest<IcedTableRowId>, CollectionDiagnostic> {
        Ok(MaterializationRequest {
            collection_generation: self.snapshot.generation,
            measurement_generation: self.measurement_generation,
            viewport_start: self.viewport_start,
            viewport_extent: self.viewport_extent,
            uniform_extent: Some(self.row_height),
            measurements: Vec::new(),
            estimated_extent: self.row_height,
            overscan: self.overscan,
            anchor: None,
            scroll_to,
        })
    }
}

fn clamp_offset(offset: f64, total_extent: f64, viewport_extent: f64) -> f64 {
    let maximum = (total_extent - viewport_extent).max(0.0);
    offset.clamp(0.0, maximum)
}

/// One deterministic scroll checkpoint for the iced-showcase table fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedTableCheckpoint {
    /// Stable checkpoint label.
    pub label: &'static str,
    /// Viewport start in thousandths of a logical pixel.
    pub viewport_start_milli: i64,
    /// First visible row id.
    pub first_visible: String,
    /// Last visible row id.
    pub last_visible: String,
    /// Number of visible rows.
    pub visible_count: usize,
    /// Number of materialized rows.
    pub materialized_count: usize,
}

/// Deterministic Iced scroll receipt for the 100,000-row fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedTableScrollReceipt {
    /// Collection generation consumed.
    pub collection_generation: u64,
    /// Iced measurement generation consumed.
    pub measurement_generation: u64,
    /// Total fixture row count.
    pub row_count: usize,
    /// Iced-measured row height in thousandths of a logical pixel.
    pub row_height_milli: i64,
    /// Iced-measured viewport extent in thousandths of a logical pixel.
    pub viewport_extent_milli: i64,
    /// Ordered checkpoints from start to end and back.
    pub checkpoints: Vec<IcedTableCheckpoint>,
    /// BLAKE3 hash of the canonical receipt body.
    pub body_hash: String,
}

impl IcedTableScrollReceipt {
    /// Renders stable line-oriented evidence without paths, timestamps, or pixels.
    #[must_use]
    pub fn render(&self) -> String {
        format!("{}body_hash={}\n", self.canonical_body(), self.body_hash)
    }

    fn canonical_body(&self) -> String {
        let checkpoints = self
            .checkpoints
            .iter()
            .map(|checkpoint| {
                format!(
                    "{}:{}:{}:{}:{}:{}",
                    checkpoint.label,
                    checkpoint.viewport_start_milli,
                    checkpoint.first_visible,
                    checkpoint.last_visible,
                    checkpoint.visible_count,
                    checkpoint.materialized_count
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "schema=rats.iced-virtualized-table.v1\ncollection_generation={}\nmeasurement_generation={}\nrow_count={}\nrow_height_milli={}\nviewport_extent_milli={}\ncheckpoints={}\n",
            self.collection_generation,
            self.measurement_generation,
            self.row_count,
            self.row_height_milli,
            self.viewport_extent_milli,
            checkpoints,
        )
    }
}

/// Builds the 100,000-row fixture scroll receipt.
///
/// The fixture scrolls by measured pages to the end and back. Every checkpoint
/// materializes only the measured window and records the stable first and last
/// row ids plus both consumed generations.
///
/// # Errors
///
/// Returns the shared collection diagnostic if fixture construction or
/// materialization fails.
pub fn iced_virtualized_table_receipt() -> Result<IcedTableScrollReceipt, CollectionDiagnostic> {
    let table = iced_virtualized_fixture_table()?;
    let page_count = table.page_count()?;
    let checkpoint_offsets = [
        ("start", 0_u64),
        ("quarter", page_count / 4),
        ("half", page_count / 2),
        ("three-quarters", page_count.saturating_mul(3) / 4),
        ("end", page_count.saturating_sub(1)),
        ("back", 0),
    ];
    let mut checkpoints = Vec::with_capacity(checkpoint_offsets.len());
    for (label, page) in checkpoint_offsets {
        let offset = page as f64 * f64::from(ICED_VIRTUALIZED_VIEWPORT_EXTENT);
        let plan = table.materialize_at(offset)?;
        checkpoints.push(checkpoint(label, &plan));
    }
    let mut receipt = IcedTableScrollReceipt {
        collection_generation: table.snapshot().generation.get(),
        measurement_generation: ICED_VIRTUALIZED_MEASUREMENT_GENERATION,
        row_count: ICED_VIRTUALIZED_ROW_COUNT,
        row_height_milli: milli(f64::from(ICED_VIRTUALIZED_ROW_HEIGHT)),
        viewport_extent_milli: milli(f64::from(ICED_VIRTUALIZED_VIEWPORT_EXTENT)),
        checkpoints,
        body_hash: String::new(),
    };
    receipt.body_hash = ratcore::hash::blake3_hex(receipt.canonical_body().as_bytes());
    Ok(receipt)
}

/// Builds the checked 100,000-row `iced-showcase` fixture table.
///
/// # Errors
///
/// Returns the shared collection diagnostic if fixture construction fails.
pub fn iced_virtualized_fixture_table() -> Result<IcedVirtualizedTable, CollectionDiagnostic> {
    let row_ids = (0..ICED_VIRTUALIZED_ROW_COUNT as u64)
        .map(IcedTableRowId::new)
        .collect::<Vec<_>>();
    IcedVirtualizedTable::new(
        row_ids,
        ICED_VIRTUALIZED_COLLECTION_GENERATION,
        ICED_VIRTUALIZED_MEASUREMENT_GENERATION,
        ICED_VIRTUALIZED_ROW_HEIGHT,
        ICED_VIRTUALIZED_VIEWPORT_EXTENT,
        0.0,
    )
}

fn checkpoint(
    label: &'static str,
    plan: &MaterializationPlan<IcedTableRowId>,
) -> IcedTableCheckpoint {
    let first = plan
        .visible
        .first()
        .map_or_else(|| "-".to_string(), ToString::to_string);
    let last = plan
        .visible
        .last()
        .map_or_else(|| "-".to_string(), ToString::to_string);
    IcedTableCheckpoint {
        label,
        viewport_start_milli: milli(plan.materialized.first().map_or(0.0, |item| item.offset)),
        first_visible: first,
        last_visible: last,
        visible_count: plan.visible.len(),
        materialized_count: plan.materialized.len(),
    }
}

fn milli(value: f64) -> i64 {
    (value * 1_000.0).round() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::viewport::CollectionCoordinateFamily;

    #[test]
    fn hundred_thousand_row_scroll_builds_only_the_window_and_preserves_ids() {
        let receipt = iced_virtualized_table_receipt().expect("fixture receipt");
        assert_eq!(receipt.row_count, 100_000);
        assert_eq!(receipt.collection_generation, 5);
        assert_eq!(receipt.measurement_generation, 7);
        assert!(receipt.checkpoints.len() >= 6);
        for checkpoint in &receipt.checkpoints {
            assert!(
                checkpoint.materialized_count <= 11,
                "{} built {} rows",
                checkpoint.label,
                checkpoint.materialized_count
            );
            assert_eq!(checkpoint.visible_count, checkpoint.materialized_count);
            assert_ne!(checkpoint.first_visible, "-");
            assert_ne!(checkpoint.last_visible, "-");
            assert!(
                checkpoint.first_visible.parse::<u64>().unwrap()
                    <= checkpoint.last_visible.parse::<u64>().unwrap()
            );
        }
        assert_eq!(receipt.checkpoints[0].first_visible, "0");
        assert!(
            receipt
                .render()
                .contains("schema=rats.iced-virtualized-table.v1")
        );
        assert!(receipt.render().contains("collection_generation=5"));
        assert!(receipt.render().contains("measurement_generation=7"));
        assert!(receipt.body_hash.len() == 64);
        assert!(!receipt.render().contains("/home/"));
    }

    #[test]
    fn scrolling_back_reaches_the_first_window_with_the_same_ids() {
        let receipt = iced_virtualized_table_receipt().expect("fixture receipt");
        let start = receipt
            .checkpoints
            .iter()
            .find(|checkpoint| checkpoint.label == "start")
            .expect("start checkpoint");
        let back = receipt
            .checkpoints
            .iter()
            .find(|checkpoint| checkpoint.label == "back")
            .expect("back checkpoint");
        assert_eq!(start.viewport_start_milli, back.viewport_start_milli);
        assert_eq!(start.first_visible, back.first_visible);
        assert_eq!(start.last_visible, back.last_visible);
        assert_eq!(start.visible_count, back.visible_count);
        assert_eq!(start.materialized_count, back.materialized_count);
    }

    #[test]
    fn materialization_evidence_is_classified_as_native_logical_pixels() {
        let row_ids = vec![IcedTableRowId::new(1), IcedTableRowId::new(2)];
        let table = IcedVirtualizedTable::new(row_ids, 1, 1, 18.0, 18.0, 0.0).expect("table");
        let plan = table.materialize().expect("plan");
        let state = ratcore::viewport::CollectionIdentityState {
            active: Some(IcedTableRowId::new(1)),
            selected: std::collections::BTreeSet::from([IcedTableRowId::new(1)]),
            anchor: None,
        };
        let evidence = ratcore::viewport::collection_projection_evidence(
            &plan,
            &state,
            CollectionCoordinateFamily::NativeLogical,
        );
        assert_eq!(evidence.visible_ids, vec!["1"]);
        assert_eq!(evidence.collection_generation, 1);
        assert_eq!(evidence.measurement_generation, 1);
    }

    #[test]
    fn duplicate_row_ids_and_stale_generations_fail_closed() {
        let duplicate = IcedVirtualizedTable::new(
            vec![IcedTableRowId::new(1), IcedTableRowId::new(1)],
            1,
            1,
            18.0,
            18.0,
            0.0,
        );
        assert_eq!(
            duplicate.expect_err("duplicate row").code,
            ratcore::viewport::CollectionDiagnosticCode::DuplicateIdentity
        );
        let zero_generation =
            IcedVirtualizedTable::new(vec![IcedTableRowId::new(1)], 0, 1, 18.0, 18.0, 0.0);
        assert_eq!(
            zero_generation.expect_err("zero generation").code,
            ratcore::viewport::CollectionDiagnosticCode::InvalidGeneration
        );
    }

    #[test]
    fn page_scrolling_clamps_at_both_ends() {
        let row_ids = (0..100).map(IcedTableRowId::new).collect::<Vec<_>>();
        let mut table = IcedVirtualizedTable::new(row_ids, 1, 1, 10.0, 50.0, 0.0).expect("table");
        table.scroll_by_pages(-1).expect("scroll up");
        assert_eq!(table.viewport_start(), 0.0);
        table.scroll_by_pages(100).expect("scroll down");
        assert!(table.viewport_start() > 0.0);
        table.scroll_by_pages(100).expect("scroll past end");
        let plan = table.materialize().expect("plan");
        assert_eq!(plan.visible.last().map(|id| id.get()), Some(99));
        table.scroll_by_pages(-100).expect("scroll back");
        assert_eq!(table.viewport_start(), 0.0);
    }
}
