use super::*;

const FIXTURE_ID: &str = "dialog.basic";

#[test]
fn valid_shared_fixture_reports_shared_coverage() {
    let fixtures = vec![valid_fixture()];

    let outcome = validate_showcase_fixtures(&fixtures);

    assert!(outcome.is_valid());
    assert_eq!(outcome.coverage[0].kind, FixtureCoverageKind::Shared);
    assert!(outcome.coverage[0].gaps.is_empty());
}

#[test]
fn renderer_projection_returns_supported_fixtures_and_issues() {
    let fixtures = vec![valid_fixture()];

    let (supported, issues) = fixtures_for_renderer(&fixtures, ShowcaseRenderer::Subwayrat);

    assert_eq!(supported.len(), 1);
    assert!(issues.is_empty());
}

#[test]
fn invalid_fixture_reports_duplicate_malformed_and_unsupported() {
    let fixtures = vec![
        valid_fixture(),
        ShowcaseFixture::new(FIXTURE_ID, "unknown", "")
            .with_state(FixtureState::new("", "bad"))
            .with_renderer(RendererSupport::unsupported(
                ShowcaseRenderer::Meteorite,
                "",
            )),
    ];

    let outcome = validate_showcase_fixtures(&fixtures);

    assert_issue(&outcome, FixtureIssueCode::DuplicateFixtureId);
    assert_issue(&outcome, FixtureIssueCode::MalformedFixture);
    assert_issue(&outcome, FixtureIssueCode::UnsupportedFamily);
    assert_issue(&outcome, FixtureIssueCode::InvalidStateData);
    assert_issue(&outcome, FixtureIssueCode::UnsupportedRenderer);
}

#[test]
fn unsupported_fixture_is_reported_in_coverage() {
    let fixture = ShowcaseFixture::new("web.only", "chrome", "Web only")
        .with_state(FixtureState::new("default", "Default"))
        .with_renderer(RendererSupport::unsupported(
            ShowcaseRenderer::Subwayrat,
            "requires browser layout",
        ))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Meteorite));

    let outcome = validate_showcase_fixtures(&[fixture]);

    assert_eq!(outcome.coverage[0].kind, FixtureCoverageKind::MeteoriteOnly);
    assert_eq!(outcome.coverage[0].gaps.len(), 1);
}

fn valid_fixture() -> ShowcaseFixture {
    ShowcaseFixture::new(FIXTURE_ID, "dialog", "Basic dialog")
        .with_state(
            FixtureState::new("default", "Default")
                .with_data(FixtureDatum::new("message", "Hello")),
        )
        .with_control(FixtureControl::new("toggle", "Toggle"))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Subwayrat))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Meteorite))
}

fn assert_issue(report: &FixtureSetReport, code: FixtureIssueCode) {
    assert!(report.issues.iter().any(|issue| issue.code == code));
}
