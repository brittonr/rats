//! Iced-owned projection of shared Ratcore semantic snapshots.
//!
//! Iced maintainers own this projection and the Iced keyboard path. The
//! projection validates a shared snapshot first, emits no nodes for an invalid
//! one, and carries every node by its stable identity with the role, name,
//! state, relations, and actions exactly as the shared summary computed them.
//! It recomputes none of that: it asks Ratcore to project the snapshot for the
//! `IcedNative` target and wraps the result with an explicit limitation.
//!
//! The pinned Iced release exposes no accessibility API, so no node reaches a
//! platform accessibility tree and no screen reader consumes this output. It is
//! shared data for Iced's keyboard path and for tests. Native platform
//! accessibility is unsupported, and nothing here claims otherwise.

use ratcore::focus::{
    SemanticEvidenceKind, SemanticGeneration, SemanticIssue, SemanticNodeId,
    SemanticProjectionNode, SemanticRendererTarget, SemanticSnapshot, project_semantic_summary,
};

/// Platform accessibility status of the pinned Iced release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeAccessibility {
    /// The pinned release exposes no accessibility API, so no output reaches a platform tree.
    Unsupported,
}

/// Native platform accessibility is unsupported while the pinned release exposes no API for it.
pub const NATIVE_ACCESSIBILITY: NativeAccessibility = NativeAccessibility::Unsupported;

/// The explicit limitation every projection carries.
pub const LIMITATION: &str = "the pinned Iced release exposes no accessibility API, so this projection is shared semantic data for the Iced keyboard path and tests, not a native accessibility tree or screen-reader runtime receipt";

/// The condition under which native accessibility support is reconsidered.
pub const REVISIT_TRIGGER: &str =
    "an Iced release that exposes an accessibility API, adopted by a separate Cairn";

/// Checked Iced semantic projection of one shared snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedSemanticProjection {
    /// Generation of the snapshot that was projected.
    pub generation: SemanticGeneration,
    /// Shared node summaries in snapshot order; empty when validation rejects the snapshot.
    pub nodes: Vec<SemanticProjectionNode>,
    /// Shared validation diagnostics; empty for an accepted snapshot.
    pub issues: Vec<SemanticIssue>,
    /// Explicit limitation of this output, carried whether or not the snapshot was valid.
    pub limitation: &'static str,
}

impl IcedSemanticProjection {
    /// Returns the node with the given stable shared identity.
    #[must_use]
    pub fn node(&self, id: &SemanticNodeId) -> Option<&SemanticProjectionNode> {
        self.nodes.iter().find(|node| &node.id == id)
    }

    /// Returns the only evidence classification this output can have.
    ///
    /// Iced output is shared semantic data, never browser, native, terminal, or
    /// screen-reader runtime evidence.
    #[must_use]
    pub const fn evidence_kind(&self) -> SemanticEvidenceKind {
        SemanticEvidenceKind::SemanticProjection
    }
}

/// Projects a shared snapshot into the Iced-owned semantic output.
///
/// The snapshot is validated first. An invalid snapshot yields no nodes and
/// its shared diagnostics.
#[must_use]
pub fn project_iced_semantics(snapshot: &SemanticSnapshot) -> IcedSemanticProjection {
    let summary = project_semantic_summary(snapshot, SemanticRendererTarget::IcedNative);
    IcedSemanticProjection {
        generation: summary.generation,
        nodes: summary.nodes,
        issues: summary.issues,
        limitation: LIMITATION,
    }
}

#[cfg(test)]
mod tests {
    use ratcore::focus::{
        SemanticEvidence, SemanticIssueCode, SemanticSupportLevel, menu_dialog_semantic_fixture,
        semantic_snapshot_hash, tree_semantic_fixture, validate_semantic_evidence,
        validate_semantic_snapshot,
    };

    use super::*;

    fn fixtures() -> [(&'static str, SemanticSnapshot); 2] {
        [
            ("accessibility.menu-dialog", menu_dialog_semantic_fixture()),
            ("accessibility.tree", tree_semantic_fixture()),
        ]
    }

    fn malformed() -> Vec<(&'static str, SemanticSnapshot, SemanticIssueCode)> {
        let mut missing_parent = tree_semantic_fixture();
        missing_parent.nodes[1].parent = Some("semantic.missing".into());
        let mut duplicate = tree_semantic_fixture();
        let copy = duplicate.nodes[1].clone();
        duplicate.nodes.push(copy);
        let mut collection = tree_semantic_fixture();
        collection.nodes[1].collection = Some(ratcore::focus::SemanticCollection {
            level: 0,
            position: 3,
            set_size: 2,
        });
        vec![
            (
                "missing parent",
                missing_parent,
                SemanticIssueCode::MissingParent,
            ),
            (
                "duplicate node",
                duplicate,
                SemanticIssueCode::DuplicateNode,
            ),
            (
                "invalid collection",
                collection,
                SemanticIssueCode::InvalidCollection,
            ),
        ]
    }

    #[test]
    fn a_valid_snapshot_projects_every_node_by_its_shared_identity_and_meaning() {
        for (label, snapshot) in fixtures() {
            let projection = project_iced_semantics(&snapshot);
            assert!(
                projection.issues.is_empty(),
                "{label}: {:?}",
                projection.issues
            );
            assert_eq!(projection.generation, snapshot.generation, "{label}");
            assert_eq!(projection.nodes.len(), snapshot.nodes.len(), "{label}");
            for (shared, projected) in snapshot.nodes.iter().zip(&projection.nodes) {
                assert_eq!(projected.id, shared.id, "{label}: identity and order");
                assert_eq!(projected.role, shared.role.name(), "{label}: {}", shared.id);
                assert_eq!(projected.name, shared.name, "{label}: {}", shared.id);
                assert_eq!(projected.description, shared.description, "{label}");
                assert_eq!(projected.relations, shared.relations, "{label}");
                assert_eq!(
                    projected.actions,
                    shared.actions.keys().copied().collect::<Vec<_>>(),
                    "{label}: {}",
                    shared.id
                );
            }
        }
    }

    #[test]
    fn the_projection_is_exactly_the_shared_summary_for_the_iced_target() {
        for (label, snapshot) in fixtures() {
            let shared = project_semantic_summary(&snapshot, SemanticRendererTarget::IcedNative);
            let projection = project_iced_semantics(&snapshot);
            assert_eq!(
                projection.nodes, shared.nodes,
                "{label}: nothing is recomputed"
            );
            assert_eq!(projection.issues, shared.issues, "{label}");
            assert_eq!(projection.generation, shared.generation, "{label}");
        }
    }

    #[test]
    fn nodes_are_found_by_identity_only() {
        let snapshot = tree_semantic_fixture();
        let projection = project_iced_semantics(&snapshot);
        let source = SemanticNodeId::new("semantic.tree-source");
        assert_eq!(
            projection.node(&source).map(|node| node.name.as_str()),
            Some("Source")
        );
        assert!(
            projection
                .node(&SemanticNodeId::new("semantic.unknown"))
                .is_none()
        );
    }

    #[test]
    fn an_invalid_snapshot_projects_no_nodes_and_reports_the_shared_issues() {
        for (label, snapshot, code) in malformed() {
            let shared = validate_semantic_snapshot(&snapshot, None);
            assert!(!shared.is_valid(), "{label}: the fixture is really invalid");
            let projection = project_iced_semantics(&snapshot);
            assert!(
                projection.nodes.is_empty(),
                "{label}: no partial projection"
            );
            assert_eq!(projection.issues, shared.issues, "{label}");
            assert!(
                projection.issues.iter().any(|issue| issue.code == code),
                "{label}: {:?}",
                projection.issues
            );
        }
    }

    #[test]
    fn every_output_carries_the_limitation_and_native_accessibility_stays_unsupported() {
        let mut outputs = fixtures()
            .into_iter()
            .map(|(_, snapshot)| project_iced_semantics(&snapshot))
            .collect::<Vec<_>>();
        outputs.extend(
            malformed()
                .into_iter()
                .map(|(_, snapshot, _)| project_iced_semantics(&snapshot)),
        );
        for output in &outputs {
            assert_eq!(output.limitation, LIMITATION);
        }
        assert!(LIMITATION.contains("exposes no accessibility API"));
        assert!(LIMITATION.contains("not a native accessibility tree"));
        assert!(LIMITATION.contains("screen-reader runtime receipt"));
        assert_eq!(NATIVE_ACCESSIBILITY, NativeAccessibility::Unsupported);
        assert!(REVISIT_TRIGGER.contains("an Iced release that exposes an accessibility API"));
        assert!(REVISIT_TRIGGER.contains("separate Cairn"));
    }

    #[test]
    fn no_output_can_be_classified_as_native_accessibility_or_screen_reader_evidence() {
        let snapshot = tree_semantic_fixture();
        let projection = project_iced_semantics(&snapshot);
        assert_eq!(
            projection.evidence_kind(),
            SemanticEvidenceKind::SemanticProjection
        );

        // No support row maps a feature directly onto an accessibility mechanism.
        let rows = projection
            .nodes
            .iter()
            .flat_map(|node| &node.support)
            .collect::<Vec<_>>();
        assert!(!rows.is_empty());
        for row in &rows {
            assert_eq!(row.target, SemanticRendererTarget::IcedNative);
            assert_ne!(row.level, SemanticSupportLevel::Direct, "{:?}", row.feature);
        }

        // Evidence built from the output validates as a semantic projection and as nothing else,
        // whatever receipt is attached.
        let mut evidence = SemanticEvidence {
            fixture_id: "accessibility.tree".to_string(),
            generation: snapshot.generation,
            snapshot_hash: semantic_snapshot_hash(&snapshot),
            kind: projection.evidence_kind(),
            runtime_receipt: None,
            support: rows.into_iter().cloned().collect(),
        };
        assert_eq!(validate_semantic_evidence(&evidence, &snapshot), []);
        evidence.runtime_receipt = Some("screen-reader-session.json".to_string());
        for kind in [
            SemanticEvidenceKind::NativeRuntime,
            SemanticEvidenceKind::BrowserRuntime,
            SemanticEvidenceKind::TerminalSummary,
        ] {
            evidence.kind = kind;
            let issues = validate_semantic_evidence(&evidence, &snapshot);
            assert!(
                issues
                    .iter()
                    .any(|issue| issue.code == SemanticIssueCode::MisclassifiedEvidence),
                "{kind:?}: {issues:?}"
            );
        }
    }
}
