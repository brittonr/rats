const ANIMATION_ID: &str = "meteorite.animation.fade";
const TARGET_SCOPE: &str = "met-showcase.animation-card";
const EFFECT_FADE: &str = "fade";
const DURATION_MS: u32 = 500;
const ELAPSED_MS: u32 = 250;
const REDUCED_ELAPSED_MS: u32 = 250;
const REDUCED_STRATEGY: &str = "snap";
const FIXTURE_ID: &str = "animation.parity.fade";
const SUBWAYRAT_ARTIFACT: &str = "docs/generated/animation/fade.subwayrat.txt";
const METEORITE_ARTIFACT: &str = "docs/generated/animation/fade.meteorite.html";
const DIVERGENCE_REASON: &str = "Meteorite uses CSS transitions while Subwayrat may use terminal-cell effects.";
const CSS_PROGRESS_VARIABLE: &str = "--met-animation-progress";
const STYLE_SEPARATOR: &str = ":";
const DEFAULT_PROGRESS: u32 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Projection {
    pub(super) rows: Vec<Row>,
    pub(super) evidence_rows: Vec<EvidenceRow>,
    pub(super) reduced_motion: Row,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) animation_id: String,
    pub(super) renderer: String,
    pub(super) implementation: String,
    pub(super) target_scope: String,
    pub(super) progress: u32,
    pub(super) style: String,
    pub(super) diagnostics: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct EvidenceRow {
    pub(super) fixture_id: String,
    pub(super) renderer: String,
    pub(super) shared_hash: String,
    pub(super) artifact_hash: String,
    pub(super) artifact_path: String,
    pub(super) divergence_reason: String,
}

pub(super) fn projection() -> Projection {
    let intent =
        ratcore::animation_parity::AnimationIntent::new_ms(ANIMATION_ID, EFFECT_FADE, TARGET_SCOPE, DURATION_MS)
            .expect("showcase animation duration is positive");
    let progress = ratcore::animation_parity::advance_animation_ms(&intent, ELAPSED_MS, false);
    let subwayrat = ratcore::animation_parity::project_animation(
        &progress,
        ratcore::animation_parity::AnimationRendererAdapter::SubwayratTachyonFx,
    );
    let meteorite = ratcore::animation_parity::project_animation(
        &progress,
        ratcore::animation_parity::AnimationRendererAdapter::MeteoriteCss,
    );
    let reduced_motion = reduced_motion_row();
    Projection {
        rows: vec![row_from_projection(&subwayrat), row_from_projection(&meteorite)],
        evidence_rows: vec![
            evidence_from_projection(&subwayrat, SUBWAYRAT_ARTIFACT),
            evidence_from_projection(&meteorite, METEORITE_ARTIFACT),
        ],
        reduced_motion,
    }
}

fn reduced_motion_row() -> Row {
    let intent =
        ratcore::animation_parity::AnimationIntent::new_ms(ANIMATION_ID, EFFECT_FADE, TARGET_SCOPE, DURATION_MS)
            .expect("showcase animation duration is positive")
            .with_reduced_motion(REDUCED_STRATEGY);
    let progress = ratcore::animation_parity::advance_animation_ms(&intent, REDUCED_ELAPSED_MS, true);
    let projection = ratcore::animation_parity::project_animation(
        &progress,
        ratcore::animation_parity::AnimationRendererAdapter::MeteoriteCss,
    );
    row_from_projection(&projection)
}

fn row_from_projection(projection: &ratcore::animation_parity::RendererAnimationProjection) -> Row {
    let request = projection.requests.first();
    Row {
        animation_id: request.map_or(ANIMATION_ID, |request| request.animation_id.as_str()).to_string(),
        renderer: projection.renderer.clone(),
        implementation: request.map_or("diagnostic", |request| request.implementation.as_str()).to_string(),
        target_scope: request.map_or(TARGET_SCOPE, |request| request.target_scope.as_str()).to_string(),
        progress: request.map_or(DEFAULT_PROGRESS, |request| request.progress.get()),
        style: request.map_or_else(String::new, |request| css_style(request.progress.get())),
        diagnostics: projection
            .diagnostics
            .iter()
            .map(|diagnostic| format!("{:?}:{}", diagnostic.code, diagnostic.subject))
            .collect::<Vec<_>>()
            .join(","),
    }
}

fn evidence_from_projection(
    projection: &ratcore::animation_parity::RendererAnimationProjection,
    artifact_path: &str,
) -> EvidenceRow {
    let evidence = ratcore::animation_parity::animation_projection_evidence(
        FIXTURE_ID,
        projection,
        artifact_path,
        DIVERGENCE_REASON,
    );
    EvidenceRow {
        fixture_id: evidence.fixture_id,
        renderer: evidence.renderer,
        shared_hash: evidence.shared_state_hash,
        artifact_hash: evidence.artifact_hash,
        artifact_path: evidence.artifact_path,
        divergence_reason: evidence.divergence_reason,
    }
}

fn css_style(progress: u32) -> String {
    format!("{CSS_PROGRESS_VARIABLE}{STYLE_SEPARATOR}{progress}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED_ROW_COUNT: usize = 2;
    const EXPECTED_PROGRESS: u32 = 5_000;
    const FULL_PROGRESS: u32 = 10_000;
    const CSS_HINT: &str = "css";
    const TACHYONFX_HINT: &str = "tachyonfx";

    #[test]
    fn projection_names_both_renderer_adapters() {
        let projection = projection();

        assert_eq!(projection.rows.len(), EXPECTED_ROW_COUNT);
        assert!(projection.rows.iter().any(|row| row.implementation.contains(CSS_HINT)));
        assert!(projection.rows.iter().any(|row| row.implementation.contains(TACHYONFX_HINT)));
        assert!(projection.rows.iter().all(|row| row.progress == EXPECTED_PROGRESS));
    }

    #[test]
    fn projection_records_css_variables_and_hash_evidence() {
        let projection = projection();
        let css = projection.rows.iter().find(|row| row.implementation.contains(CSS_HINT)).expect("meteorite css row");

        assert!(css.style.contains(CSS_PROGRESS_VARIABLE));
        assert!(
            projection
                .evidence_rows
                .iter()
                .all(|row| !row.shared_hash.is_empty() && !row.artifact_hash.is_empty())
        );
    }

    #[test]
    fn reduced_motion_snaps_meteorite_projection() {
        let projection = projection();

        assert_eq!(projection.reduced_motion.progress, FULL_PROGRESS);
        assert!(projection.reduced_motion.implementation.contains(CSS_HINT));
    }
}
