use super::*;

/// Validates fixtures and computes renderer coverage.
#[must_use]
pub fn validate_showcase_fixtures(fixtures: &[ShowcaseFixture]) -> FixtureSetReport {
    let issues = fixture_issues(fixtures);
    let mut coverage = fixtures.iter().map(coverage_entry).collect::<Vec<_>>();
    coverage.sort_by(|left, right| left.fixture_id.cmp(&right.fixture_id));
    FixtureSetReport { issues, coverage }
}

/// Returns fixtures supported by a renderer without silently omitting validation.
#[must_use]
pub fn fixtures_for_renderer(
    fixtures: &[ShowcaseFixture],
    renderer: ShowcaseRenderer,
) -> (Vec<ShowcaseFixture>, Vec<FixtureIssue>) {
    let outcome = validate_showcase_fixtures(fixtures);
    let matching_fixtures = fixtures
        .iter()
        .filter(|fixture| {
            fixture
                .renderers
                .iter()
                .any(|entry| entry.renderer == renderer && entry.supported)
        })
        .cloned()
        .collect();
    (matching_fixtures, outcome.issues)
}

fn fixture_issues(fixtures: &[ShowcaseFixture]) -> Vec<FixtureIssue> {
    let mut issues = Vec::with_capacity(fixtures.len());
    let mut ids = std::collections::BTreeSet::new();
    for fixture in fixtures {
        if !ids.insert(fixture.id.clone()) {
            issues.push(FixtureIssue::new(
                FixtureIssueCode::DuplicateFixtureId,
                fixture.id.clone(),
                "duplicate fixture ID",
            ));
        }
        issues.extend(single_fixture_issues(fixture));
    }
    issues
}

fn single_fixture_issues(fixture: &ShowcaseFixture) -> Vec<FixtureIssue> {
    let issue_bound = fixture
        .states
        .len()
        .saturating_add(fixture.renderers.len())
        .saturating_add(1);
    let mut issues = Vec::with_capacity(issue_bound);
    debug_assert!(issues.capacity() >= issue_bound);
    debug_assert!(fixture.id.trim().len() <= fixture.id.len());
    if fixture.id.trim().is_empty() || fixture.title.trim().is_empty() {
        issues.push(FixtureIssue::new(
            FixtureIssueCode::MalformedFixture,
            fixture.id.clone(),
            "fixture ID and title are required",
        ));
    }
    if !SUPPORTED_FAMILIES.contains(&fixture.family.as_str()) {
        issues.push(FixtureIssue::new(
            FixtureIssueCode::UnsupportedFamily,
            fixture.id.clone(),
            format!("unsupported family `{}`", fixture.family),
        ));
    }
    if fixture.states.is_empty() {
        issues.push(FixtureIssue::new(
            FixtureIssueCode::MissingState,
            fixture.id.clone(),
            "at least one fixture state is required",
        ));
    }
    for state in &fixture.states {
        if state.id.trim().is_empty()
            || state.label.trim().is_empty()
            || state.data.iter().any(|datum| datum.key.trim().is_empty())
        {
            issues.push(FixtureIssue::new(
                FixtureIssueCode::InvalidStateData,
                fixture.id.clone(),
                "state IDs, labels, and data keys must be present",
            ));
        }
    }
    issues.extend(renderer_issues(fixture));
    issues
}

fn renderer_issues(fixture: &ShowcaseFixture) -> Vec<FixtureIssue> {
    let issue_bound = fixture.renderers.len().saturating_add(1);
    let mut issues = Vec::with_capacity(issue_bound);
    debug_assert!(issues.capacity() >= issue_bound);
    debug_assert!(fixture.renderers.len() <= issue_bound);
    if fixture.renderers.is_empty() {
        issues.push(FixtureIssue::new(
            FixtureIssueCode::UnsupportedRenderer,
            fixture.id.clone(),
            "fixture must declare renderer support",
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for support in &fixture.renderers {
        if !seen.insert(support.renderer) {
            issues.push(FixtureIssue::new(
                FixtureIssueCode::UnsupportedRenderer,
                fixture.id.clone(),
                format!("duplicate renderer `{}`", support.renderer.label()),
            ));
        }
        if !support.supported
            && support
                .reason
                .as_deref()
                .unwrap_or_default()
                .trim()
                .is_empty()
        {
            issues.push(FixtureIssue::new(
                FixtureIssueCode::UnsupportedRenderer,
                fixture.id.clone(),
                "unsupported renderer declarations require a reason",
            ));
        }
    }
    issues
}

fn coverage_entry(fixture: &ShowcaseFixture) -> FixtureCoverageEntry {
    let renderer_entries = fixture
        .renderers
        .iter()
        .map(|entry| (entry.renderer, entry))
        .collect::<std::collections::BTreeMap<_, _>>();
    let has_tui_renderer = renderer_entries
        .get(&ShowcaseRenderer::Subwayrat)
        .is_some_and(|entry| entry.supported);
    let has_meteorite_renderer = renderer_entries
        .get(&ShowcaseRenderer::Meteorite)
        .is_some_and(|entry| entry.supported);
    let kind = match (has_tui_renderer, has_meteorite_renderer) {
        (true, true) => FixtureCoverageKind::Shared,
        (true, false) => FixtureCoverageKind::TuiOnly,
        (false, true) => FixtureCoverageKind::MeteoriteOnly,
        (false, false) => FixtureCoverageKind::Unsupported,
    };
    debug_assert!(renderer_entries.len() <= fixture.renderers.len());
    debug_assert!(fixture.id.trim().len() <= fixture.id.len());
    FixtureCoverageEntry {
        fixture_id: fixture.id.clone(),
        kind,
        gaps: coverage_gaps(&renderer_entries),
    }
}

fn coverage_gaps(
    support: &std::collections::BTreeMap<ShowcaseRenderer, &RendererSupport>,
) -> Vec<String> {
    [ShowcaseRenderer::Subwayrat, ShowcaseRenderer::Meteorite]
        .into_iter()
        .filter_map(|renderer| match support.get(&renderer) {
            Some(entry) if entry.supported => None,
            Some(entry) => Some(format!(
                "{}: {}",
                renderer.label(),
                entry
                    .reason
                    .clone()
                    .unwrap_or_else(|| "unsupported".to_string())
            )),
            None => Some(format!("{}: missing", renderer.label())),
        })
        .collect()
}
