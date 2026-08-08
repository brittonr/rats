use std::collections::BTreeSet;

use crate::FactId;

const MAX_LINES: usize = 128;
const MAX_LINE_BYTES: usize = 240;
const MAX_DIFF_LINES: usize = 16;

/// Evidence roles remain distinct and do not promote one another.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnapshotRole {
    State,
    Semantic,
    RatatuiCells,
    MeteoriteProjection,
    MountedRuntime,
}

/// Deterministic projection snapshot. Mounted runtime receipts are external.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Snapshot {
    pub id: FactId,
    pub role: SnapshotRole,
    pub hash: String,
    lines: Vec<String>,
}

impl Snapshot {
    /// Build a bounded pure projection snapshot.
    pub fn try_new(
        id: impl Into<String>,
        role: SnapshotRole,
        lines: Vec<String>,
    ) -> Result<Self, SnapshotError> {
        if role == SnapshotRole::MountedRuntime {
            return Err(SnapshotError::MountedRuntimeRequiresExternalReceipt);
        }
        if lines.len() > MAX_LINES
            || lines
                .iter()
                .any(|line| line.len() > MAX_LINE_BYTES || line.chars().any(char::is_control))
        {
            return Err(SnapshotError::ProjectionUnbounded);
        }
        let id = FactId::try_new(id).map_err(|_| SnapshotError::InvalidId)?;
        let canonical = lines.join("\n");
        let hash = blake3::hash(canonical.as_bytes()).to_hex().to_string();
        Ok(Self {
            id,
            role,
            hash,
            lines,
        })
    }

    /// Return immutable normalized lines.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }
}

/// A bounded set of renderer-owned adapters with unique identities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapshotSet {
    snapshots: Vec<Snapshot>,
}

impl SnapshotSet {
    /// Construct a set and reject duplicate adapter identities.
    pub fn try_new(snapshots: Vec<Snapshot>) -> Result<Self, SnapshotError> {
        let mut identities = BTreeSet::new();
        if snapshots.len() > 16
            || snapshots
                .iter()
                .any(|snapshot| !identities.insert(snapshot.id.clone()))
        {
            return Err(SnapshotError::DuplicateOrExcessiveAdapter);
        }
        Ok(Self { snapshots })
    }

    /// Require one exact role and identity; roles never substitute for one another.
    pub fn require(&self, role: SnapshotRole, id: &FactId) -> Result<&Snapshot, SnapshotError> {
        self.snapshots
            .iter()
            .find(|snapshot| snapshot.role == role && &snapshot.id == id)
            .ok_or(SnapshotError::MissingAdapter)
    }
}

/// Stable snapshot construction failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnapshotError {
    InvalidId,
    ProjectionUnbounded,
    MountedRuntimeRequiresExternalReceipt,
    DuplicateOrExcessiveAdapter,
    MissingAdapter,
}

/// Produce a deterministic bounded line diff without rewriting either input.
#[must_use]
pub fn diff_snapshot_lines(expected: &Snapshot, observed: &Snapshot) -> Vec<String> {
    if expected.role != observed.role {
        return vec![format!(
            "role: expected {:?}, observed {:?}",
            expected.role, observed.role
        )];
    }
    let length = expected.lines.len().max(observed.lines.len());
    let mut diff = Vec::new();
    for index in 0..length {
        let expected_line = expected
            .lines
            .get(index)
            .map_or("<missing>", String::as_str);
        let observed_line = observed
            .lines
            .get(index)
            .map_or("<missing>", String::as_str);
        if expected_line != observed_line {
            diff.push(format!(
                "line {}: -{} +{}",
                index.saturating_add(1),
                expected_line,
                observed_line
            ));
        }
        if diff.len() == MAX_DIFF_LINES {
            break;
        }
    }
    diff
}
