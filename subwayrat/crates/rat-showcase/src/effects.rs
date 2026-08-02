use tachyonfx::{Duration as TachyonDuration, EffectTimer, Interpolation};

const ANIMATION_EFFECT_ID: &str = "showcase.effect.fade";
#[cfg(test)]
const UNSUPPORTED_EFFECT_ID: &str = "showcase.effect.slide";
const TARGET_SCOPE: &str = "misc.effects.preview";
const EFFECT_FADE: &str = "fade";
#[cfg(test)]
const EFFECT_SLIDE: &str = "slide";
const FEATURE_STD: &str = "std";
#[cfg(test)]
const FEATURE_DSL: &str = "dsl";
const FEATURE_POLICY: &str = "default-features=false";
const FEATURE_SEPARATOR: &str = ",";
const DEMO_DURATION_MS: u32 = 500;
const DEMO_ELAPSED_MS: u32 = 250;
const ALPHA_DECIMALS: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TerminalEffectFrame {
    pub(crate) animation_id: String,
    pub(crate) renderer: String,
    pub(crate) implementation: String,
    pub(crate) target_scope: String,
    pub(crate) progress: u32,
    pub(crate) tachyonfx_alpha: String,
    pub(crate) feature_policy: String,
    pub(crate) diagnostics: Vec<String>,
}

pub(crate) fn terminal_effect_demo_frames() -> Vec<TerminalEffectFrame> {
    let intent = ratcore::animation_parity::AnimationIntent::new_ms(
        ANIMATION_EFFECT_ID,
        EFFECT_FADE,
        TARGET_SCOPE,
        DEMO_DURATION_MS,
    )
    .expect("showcase animation duration is positive");
    let progress = ratcore::animation_parity::advance_animation_ms(&intent, DEMO_ELAPSED_MS, false);
    let projection = ratcore::animation_parity::project_animation(
        &progress,
        ratcore::animation_parity::AnimationRendererAdapter::SubwayratTachyonFx,
    );
    projection
        .requests
        .iter()
        .map(|request| TerminalEffectFrame {
            animation_id: request.animation_id.clone(),
            renderer: request.renderer.clone(),
            implementation: request.implementation.clone(),
            target_scope: request.target_scope.clone(),
            progress: request.progress.get(),
            tachyonfx_alpha: tachyonfx_alpha_label(DEMO_DURATION_MS, DEMO_ELAPSED_MS),
            feature_policy: selected_tachyonfx_features(),
            diagnostics: projection
                .diagnostics
                .iter()
                .map(|diagnostic| format!("{:?}:{}", diagnostic.code, diagnostic.subject))
                .collect(),
        })
        .collect()
}

#[cfg(test)]
pub(crate) fn unsupported_terminal_effect_diagnostics() -> Vec<String> {
    let intent = ratcore::animation_parity::AnimationIntent::new_ms(
        UNSUPPORTED_EFFECT_ID,
        EFFECT_SLIDE,
        TARGET_SCOPE,
        DEMO_DURATION_MS,
    )
    .expect("showcase animation duration is positive");
    let progress = ratcore::animation_parity::advance_animation_ms(&intent, DEMO_ELAPSED_MS, false);
    let projection = ratcore::animation_parity::project_animation(
        &progress,
        ratcore::animation_parity::AnimationRendererAdapter::SubwayratTachyonFx,
    );
    projection
        .diagnostics
        .iter()
        .map(|diagnostic| format!("{:?}:{}", diagnostic.code, diagnostic.subject))
        .collect()
}

pub(crate) fn selected_tachyonfx_features() -> String {
    [FEATURE_POLICY, FEATURE_STD].join(FEATURE_SEPARATOR)
}

pub(crate) fn tachyonfx_alpha_label(duration_ms: u32, elapsed_ms: u32) -> String {
    let mut timer = EffectTimer::from_ms(duration_ms, Interpolation::Linear);
    let _overflow = timer.process(TachyonDuration::from_millis(elapsed_ms));
    let alpha = timer.alpha();
    format!("{alpha:.precision$}", precision = ALPHA_DECIMALS)
}

#[cfg(test)]
pub(crate) fn tachyonfx_dsl_policy_label() -> &'static str {
    FEATURE_DSL
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED_ALPHA: &str = "0.50";
    const EXPECTED_PROGRESS: u32 = 5_000;
    const TACHYONFX_HINT: &str = "tachyonfx";
    const CSS_HINT: &str = "css";
    const MISSING_ADAPTER_DIAGNOSTIC: &str = "MissingAdapterSupport";

    #[test]
    fn terminal_effect_demo_uses_tachyonfx_timer_and_shared_progress() {
        let frames = terminal_effect_demo_frames();

        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].animation_id, ANIMATION_EFFECT_ID);
        assert_eq!(frames[0].progress, EXPECTED_PROGRESS);
        assert_eq!(frames[0].tachyonfx_alpha, EXPECTED_ALPHA);
        assert!(frames[0].implementation.contains(TACHYONFX_HINT));
        assert!(frames[0].diagnostics.is_empty());
    }

    #[test]
    fn terminal_effect_demo_keeps_dsl_feature_disabled_by_policy() {
        let features = selected_tachyonfx_features();

        assert!(features.contains(FEATURE_POLICY));
        assert!(features.contains(FEATURE_STD));
        assert!(!features.contains(tachyonfx_dsl_policy_label()));
    }

    #[test]
    fn terminal_effect_demo_reports_unsupported_effects() {
        let diagnostics = unsupported_terminal_effect_diagnostics();

        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.contains(MISSING_ADAPTER_DIAGNOSTIC))
        );
    }

    #[test]
    fn meteorite_projection_is_not_implemented_by_tachyonfx() {
        let intent = ratcore::animation_parity::AnimationIntent::new_ms(
            ANIMATION_EFFECT_ID,
            EFFECT_FADE,
            TARGET_SCOPE,
            DEMO_DURATION_MS,
        )
        .expect("showcase animation duration is positive");
        let progress =
            ratcore::animation_parity::advance_animation_ms(&intent, DEMO_ELAPSED_MS, false);
        let projection = ratcore::animation_parity::project_animation(
            &progress,
            ratcore::animation_parity::AnimationRendererAdapter::MeteoriteCss,
        );

        assert!(projection.requests[0].implementation.contains(CSS_HINT));
        assert!(
            !projection.requests[0]
                .implementation
                .contains(TACHYONFX_HINT)
        );
    }
}
