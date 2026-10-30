use super::*;

/// Why Iced has no knowledge-workflow cell yet, with the action that would change that.
const ICED_KNOWLEDGE_REASON: &str = "no maintained Iced knowledge consumer or adapter; next action: name an application consumer before adapting";
/// Why Iced has no Vault fixture cell yet, with the action that would change that.
const ICED_VAULT_REASON: &str = "semantic-only Vault catalog row with no Iced adapter; next action: add a defining Iced adapter and exact-target evidence";

/// Builds the built-in showcase fixtures used by parity showcase surfaces.
#[must_use]
pub fn built_in_fixtures() -> Vec<ShowcaseFixture> {
    let mut fixtures = vec![
        shared_fixture(SharedFixtureSpec {
            id: FIXTURE_DIALOG_BASIC,
            family: FAMILY_DIALOG,
            title: "Basic dialog",
        }),
        shared_fixture(SharedFixtureSpec {
            id: FIXTURE_CHROME_SHELL,
            family: FAMILY_CHROME,
            title: "Chrome shell",
        }),
        ShowcaseFixture::new(
            FIXTURE_KNOWLEDGE_WORKFLOW,
            FAMILY_KNOWLEDGE,
            "Knowledge workflow",
        )
        .with_state(
            FixtureState::new(KNOWLEDGE_STATE_CAPTURE, KNOWLEDGE_LABEL_CAPTURE_BACKLINKS)
                .with_data(FixtureDatum::new(
                    KNOWLEDGE_DATA_GRAPH,
                    KNOWLEDGE_GRAPH_FACTS,
                ))
                .with_data(FixtureDatum::new(
                    KNOWLEDGE_DATA_AGENDA,
                    KNOWLEDGE_AGENDA_FACTS,
                ))
                .with_data(FixtureDatum::new(
                    KNOWLEDGE_DATA_METADATA,
                    KNOWLEDGE_METADATA_FACTS,
                ))
                .with_data(FixtureDatum::new(
                    KNOWLEDGE_DATA_DIAGNOSTICS,
                    KNOWLEDGE_DIAGNOSTIC_FACTS,
                )),
        )
        .with_control(FixtureControl::new(
            KNOWLEDGE_CONTROL_SEARCH,
            KNOWLEDGE_CONTROL_SEARCH_LABEL,
        ))
        .with_control(FixtureControl::new(
            KNOWLEDGE_CONTROL_CAPTURE,
            KNOWLEDGE_CONTROL_CAPTURE_LABEL,
        ))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Subwayrat))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Meteorite))
        .with_renderer_cell(FixtureRendererCell::unsupported(
            crate::targeting_core::FAMILY_ICED,
            ICED_KNOWLEDGE_REASON,
        )),
        shared_fixture(SharedFixtureSpec {
            id: FIXTURE_THEME_TOKENS,
            family: FAMILY_THEME,
            title: "Theme tokens",
        }),
    ];
    fixtures.extend(built_in_arlan_vault_fixtures());
    fixtures
}

/// Builds the application-supplied workspace snapshot used by the knowledge fixture.
///
/// The snapshot is finite in-memory evidence only. It does not grant Ratcore
/// storage, indexing, identity-generation, or document-mutation authority.
#[must_use]
pub fn built_in_knowledge_workspace() -> crate::adapter_core::KnowledgeWorkspaceInput {
    use crate::adapter_core::KnowledgeAgendaItem;
    use crate::adapter_core::KnowledgeBacklink;
    use crate::adapter_core::KnowledgeCaptureTarget;
    use crate::adapter_core::KnowledgeDocument;
    use crate::adapter_core::KnowledgeGraphEdge;
    use crate::adapter_core::KnowledgeHeading;
    use crate::adapter_core::KnowledgeSearchRecord;
    use crate::adapter_core::KnowledgeTag;
    use crate::adapter_core::KnowledgeWorkspaceInput;

    let review_date = crate::caldate::CalDate::new(2026, 6, 11)
        .expect("built-in knowledge review date must remain valid");
    KnowledgeWorkspaceInput {
        documents: vec![
            KnowledgeDocument::new("doc", "Document", "# Heading\nBody"),
            KnowledgeDocument::new("other", "Other", "Links to Document"),
        ],
        headings: vec![KnowledgeHeading::new("doc", "Heading", 1)],
        tags: vec![KnowledgeTag::new("doc", "#tag")],
        backlinks: vec![KnowledgeBacklink::new("other", "doc")],
        agenda: vec![KnowledgeAgendaItem::new("doc", "Review", review_date)],
        captures: vec![KnowledgeCaptureTarget::new("inbox", "Inbox", true)],
        search: vec![KnowledgeSearchRecord::new("doc", "Document Heading Body")],
        graph: vec![KnowledgeGraphEdge::new("doc", "other")],
    }
}

/// Builds the 39 Vault fixtures for renderer-owned showcase sections.
#[must_use]
pub fn built_in_arlan_vault_fixtures() -> Vec<ShowcaseFixture> {
    crate::vault_core::catalog()
        .iter()
        .map(|port| {
            ShowcaseFixture::new(port.id, "vault", port.slug)
                .with_state(
                    FixtureState::new("normal", "Defining behavior")
                        .with_data(FixtureDatum::new("batch", format!("{:?}", port.batch)))
                        .with_data(FixtureDatum::new("evidence", "semantic-only"))
                        .with_data(FixtureDatum::new("visibility", "visible")),
                )
                .with_state(
                    FixtureState::new("reduced-motion", "Static or snapped state")
                        .with_data(FixtureDatum::new("scheduling", "quiescent"))
                        .with_data(FixtureDatum::new("visibility", "visible")),
                )
                .with_state(
                    FixtureState::new("missing-resource", "Missing resource fallback")
                        .with_data(FixtureDatum::new("diagnostic", "resource-unavailable"))
                        .with_data(FixtureDatum::new("fallback", "static-or-description")),
                )
                .with_state(
                    FixtureState::new("capability-denied", "Capability denied")
                        .with_data(FixtureDatum::new("diagnostic", "capability-denied"))
                        .with_data(FixtureDatum::new("effects", "none")),
                )
                .with_state(
                    FixtureState::new("malformed-oversized", "Malformed or oversized request")
                        .with_data(FixtureDatum::new("diagnostic", "request-rejected"))
                        .with_data(FixtureDatum::new("previous-state", "preserved")),
                )
                .with_state(
                    FixtureState::new("unsupported-renderer", "Visible unsupported renderer")
                        .with_data(FixtureDatum::new("visibility", "visible"))
                        .with_data(FixtureDatum::new(
                            "next-action",
                            "capture-exact-target-receipt",
                        )),
                )
                .with_control(FixtureControl::new(
                    "inspect",
                    "Inspect Vault port contract",
                ))
                .with_control(FixtureControl::new("reduced-motion", "Use reduced motion"))
                .with_control(FixtureControl::new(
                    "capability",
                    "Toggle renderer capability",
                ))
                .with_renderer(RendererSupport::unsupported(
                    ShowcaseRenderer::Subwayrat,
                    "defining adapter or exact terminal evidence is pending",
                ))
                .with_renderer(RendererSupport::unsupported(
                    ShowcaseRenderer::Meteorite,
                    "defining adapter or mounted browser evidence is pending",
                ))
                .with_renderer_cell(FixtureRendererCell::unsupported(
                    crate::targeting_core::FAMILY_ICED,
                    ICED_VAULT_REASON,
                ))
        })
        .collect()
}

/// Builds the visible, non-promoting parity rows for Vault fixtures.
#[must_use]
pub fn built_in_arlan_vault_parity_rows() -> Vec<FixtureParityRow> {
    crate::vault_core::catalog()
        .iter()
        .map(|port| {
            FixtureParityRow::new(
                port.id,
                "vault",
                format!("docs/generated/arlan-vault/{}.md", port.slug),
            )
            .with_renderer(FixtureParityRenderer::unsupported(
                ShowcaseRenderer::Subwayrat,
                "semantic-only catalog row; terminal adapter evidence pending",
            ))
            .with_renderer(FixtureParityRenderer::unsupported(
                ShowcaseRenderer::Meteorite,
                "semantic-only catalog row; browser adapter evidence pending",
            ))
            .with_renderer_cell(FixtureParityCell::unsupported(
                crate::targeting_core::FAMILY_ICED,
                ICED_VAULT_REASON,
            ))
        })
        .collect()
}

/// Builds the built-in fixture parity rows used by showcase surfaces.
#[must_use]
pub fn built_in_fixture_parity_rows() -> Vec<FixtureParityRow> {
    let mut rows = vec![
        shared_parity_row(SharedParitySpec {
            id: FIXTURE_DIALOG_BASIC,
            family: FAMILY_DIALOG,
            documentation_target: DOC_DIALOG_BASIC,
        }),
        shared_parity_row(SharedParitySpec {
            id: FIXTURE_CHROME_SHELL,
            family: FAMILY_CHROME,
            documentation_target: DOC_CHROME_SHELL,
        }),
        FixtureParityRow::new(
            FIXTURE_KNOWLEDGE_WORKFLOW,
            FAMILY_KNOWLEDGE,
            DOC_KNOWLEDGE_WORKFLOW,
        )
        .with_renderer(FixtureParityRenderer::supported(
            ShowcaseRenderer::Subwayrat,
            FixtureParityEvidenceStatus::Complete,
        ))
        .with_renderer(FixtureParityRenderer::supported(
            ShowcaseRenderer::Meteorite,
            FixtureParityEvidenceStatus::Complete,
        ))
        .with_renderer_cell(FixtureParityCell::unsupported(
            crate::targeting_core::FAMILY_ICED,
            ICED_KNOWLEDGE_REASON,
        )),
        shared_parity_row(SharedParitySpec {
            id: FIXTURE_THEME_TOKENS,
            family: FAMILY_THEME,
            documentation_target: DOC_THEME_TOKENS,
        }),
    ];
    rows.extend(built_in_arlan_vault_parity_rows());
    rows
}

struct SharedFixtureSpec {
    id: &'static str,
    family: &'static str,
    title: &'static str,
}

fn shared_fixture(spec: SharedFixtureSpec) -> ShowcaseFixture {
    ShowcaseFixture::new(spec.id, spec.family, spec.title)
        .with_state(FixtureState::new("default", "Default"))
        .with_control(FixtureControl::new("inspect", "Inspect fixture evidence"))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Subwayrat))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Meteorite))
        .with_renderer_cell(FixtureRendererCell::supported(
            crate::targeting_core::FAMILY_ICED,
        ))
}

struct SharedParitySpec {
    id: &'static str,
    family: &'static str,
    documentation_target: &'static str,
}

fn shared_parity_row(spec: SharedParitySpec) -> FixtureParityRow {
    FixtureParityRow::new(spec.id, spec.family, spec.documentation_target)
        .with_renderer(FixtureParityRenderer::supported(
            ShowcaseRenderer::Subwayrat,
            FixtureParityEvidenceStatus::Complete,
        ))
        .with_renderer(FixtureParityRenderer::supported(
            ShowcaseRenderer::Meteorite,
            FixtureParityEvidenceStatus::Complete,
        ))
        .with_renderer_cell(FixtureParityCell::supported(
            crate::targeting_core::FAMILY_ICED,
            FixtureParityEvidenceStatus::Complete,
        ))
}
