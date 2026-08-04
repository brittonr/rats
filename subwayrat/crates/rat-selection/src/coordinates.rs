//! Nominal selection identities and coordinate units.

macro_rules! coordinate {
    ($(#[$meta:meta])* $name:ident, $backing:ty) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name($backing);

        impl $name {
            /// Creates a value in this nominal coordinate domain.
            #[must_use]
            pub const fn new(value: $backing) -> Self {
                Self(value)
            }

            /// Returns the plain backing value for local checked indexing.
            #[must_use]
            pub const fn get(self) -> $backing {
                self.0
            }
        }
    };
}

coordinate!(
    /// Immutable selection-text source identity.
    SelectionSnapshotId,
    u64
);
coordinate!(
    /// Generation of one immutable selection snapshot.
    SelectionSnapshotGeneration,
    u64
);
coordinate!(
    /// Index of one logical source row.
    LogicalRowIndex,
    u32
);
coordinate!(
    /// Index of one renderer-visible row.
    VisualRowIndex,
    u32
);
coordinate!(
    /// Half-open terminal display-cell boundary.
    DisplayCellBoundary,
    u32
);
coordinate!(
    /// Half-open grapheme boundary within one visual row.
    GraphemeBoundary,
    u32
);
coordinate!(
    /// Validated UTF-8 boundary used only for external byte interop.
    Utf8Boundary,
    u32
);

/// Affinity used when a display-cell point intersects a wide grapheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryAffinity {
    /// Snap to the boundary before the containing grapheme.
    Before,
    /// Snap to the boundary after the containing grapheme.
    After,
}

/// Generation-bound point reported by a renderer adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotCellPoint {
    /// Immutable snapshot identity.
    pub snapshot_id: SelectionSnapshotId,
    /// Snapshot generation visible when the point was measured.
    pub generation: SelectionSnapshotGeneration,
    /// Visible row.
    pub row: VisualRowIndex,
    /// Display-cell boundary in the row.
    pub cell: DisplayCellBoundary,
    /// Wide-cell snapping direction.
    pub affinity: BoundaryAffinity,
}

impl SnapshotCellPoint {
    /// Creates a generation-bound plain cell point.
    #[must_use]
    pub const fn new(
        snapshot_id: SelectionSnapshotId,
        generation: SelectionSnapshotGeneration,
        row: VisualRowIndex,
        cell: DisplayCellBoundary,
        affinity: BoundaryAffinity,
    ) -> Self {
        Self {
            snapshot_id,
            generation,
            row,
            cell,
            affinity,
        }
    }
}

/// Validated grapheme boundary within a visible row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SnapshotTextBoundary {
    /// Immutable snapshot identity.
    pub snapshot_id: SelectionSnapshotId,
    /// Immutable snapshot generation.
    pub generation: SelectionSnapshotGeneration,
    /// Visible row.
    pub row: VisualRowIndex,
    /// Grapheme boundary in that row.
    pub grapheme: GraphemeBoundary,
}
