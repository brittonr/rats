//! Cross-surface conformance for the Workbench replay fixture.
//!
//! One `rats-sim` replay fixture is checked in under `docs/generated`. Every
//! surface replays it through its own dispatch and painted-row projection; a
//! shell-local filter fails while naming the surface and the first differing
//! step.

#![deny(missing_docs)]

use rats_sim::harness::SubjectIdentity;
use rats_sim::replay::ReplayFixture;
use rats_workbench::model::AppModel;
use rats_workbench::{TRACE_SUBJECT, TRACE_VERSION};

/// Checked cross-surface replay fixture.
pub const FIXTURE_TEXT: &str =
    include_str!("../../../docs/generated/workbench/cross-surface.rats-sim");

/// One surface trace: initial observation plus one observation per step.
pub type SurfaceTrace = (String, Vec<String>);

/// Returns the Workbench replay subject identity.
///
/// # Panics
///
/// Panics only when the checked subject constants are empty or contain
/// whitespace, which is a source defect.
#[must_use]
pub fn subject() -> SubjectIdentity {
    SubjectIdentity::new(TRACE_SUBJECT, TRACE_VERSION).expect("checked Workbench subject identity")
}

/// Builds the fixture from the canonical model reference trace.
#[must_use]
pub fn reference_fixture() -> ReplayFixture {
    let (initial, steps) = rats_workbench::reference_trace();
    ReplayFixture::from_observations(
        subject(),
        rats_workbench::encoded_fixture_inputs(),
        &initial,
        &steps,
    )
    .expect("canonical trace is a valid replay fixture")
}

/// Replays the canonical inputs through every surface adapter.
#[must_use]
pub fn surface_traces() -> Vec<(&'static str, SurfaceTrace)> {
    vec![
        ("rat-workbench", rat_workbench::surface::surface_trace()),
        ("iced-workbench", iced_workbench::surface::surface_trace()),
        ("met-workbench-dom", met_workbench::surface::surface_trace()),
        ("met-workbench-portal", portal_trace()),
    ]
}

/// Replays the canonical inputs through the portal host.
#[must_use]
pub fn portal_trace() -> SurfaceTrace {
    let mut host = met_workbench::PortalHost::new();
    for input in rats_workbench::fixture_inputs() {
        let _ = host.dispatch(input);
    }
    host.trace().expect("portal log replays")
}

/// Returns the rows painted by an Iced shell that filters locally.
///
/// This is a deliberate defect probe: it keeps only the selected row after a
/// selection exists instead of painting the model's visible window.
#[must_use]
pub fn filtered_iced_rows(model: &AppModel) -> String {
    let view = model.view();
    view.table
        .rows
        .iter()
        .filter(|row| !view.query.active || row.selected)
        .map(|row| row.id.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_fixture_matches_the_canonical_reference() {
        assert_eq!(reference_fixture().render(), FIXTURE_TEXT);
    }

    #[test]
    #[ignore = "regenerates the checked cross-surface replay fixture"]
    fn write_checked_fixture() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/generated/workbench/cross-surface.rats-sim"
        );
        std::fs::write(path, reference_fixture().render()).expect("write checked fixture");
    }

    #[test]
    fn four_surfaces_produce_one_receipt() {
        let fixture = ReplayFixture::parse(FIXTURE_TEXT).expect("checked fixture parses");
        let traces = surface_traces();
        assert_eq!(traces.len(), 4);
        let mut reports = Vec::new();
        for (surface, (initial, steps)) in traces {
            let report = fixture
                .verify(&subject(), &initial, &steps)
                .unwrap_or_else(|error| panic!("surface={surface} {error}"));
            reports.push((surface, report));
        }
        let (first_surface, first) = &reports[0];
        for (surface, report) in &reports[1..] {
            assert_eq!(
                report.trace_hash(),
                first.trace_hash(),
                "surface={surface} differs from surface={first_surface}"
            );
            assert_eq!(
                report.step_hashes(),
                first.step_hashes(),
                "surface={surface}"
            );
        }
    }

    #[test]
    fn shell_local_row_filter_is_named_with_its_first_step() {
        let fixture = ReplayFixture::parse(FIXTURE_TEXT).expect("checked fixture parses");
        let (initial, steps) =
            rats_workbench::run_trace(iced_workbench::surface::dispatch, filtered_iced_rows);
        assert_ne!(steps, rats_workbench::reference_trace().1);
        let error = fixture
            .verify(&subject(), &initial, &steps)
            .expect_err("a local row filter must fail the cross-surface fixture");
        assert!(
            matches!(
                error,
                rats_sim::replay::ReplayFixtureError::StepMismatch { .. }
            ),
            "{error:?}"
        );
        let diagnostic = format!("surface=iced-workbench {error}");
        assert!(
            diagnostic.contains("surface=iced-workbench"),
            "{diagnostic}"
        );
        assert!(diagnostic.contains("step="), "{diagnostic}");
    }
}
