use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ratcore::headless_components::{
    MountedFamilyArtifactIssueCode, built_in_mounted_family_cells,
    known_mounted_family_iced_receipt_artifacts, known_mounted_family_receipt_artifacts,
    render_mounted_family_cells, validate_mounted_family_cells,
    validate_mounted_family_iced_receipt, validate_mounted_family_pty_receipt,
    validate_mounted_receipt_artifact,
};

fn main() -> ExitCode {
    let root = std::env::args()
        .nth(1)
        .map_or_else(repository_root, PathBuf::from);
    let mut issue_count = 0_usize;

    for artifact in known_mounted_family_receipt_artifacts() {
        let path = root.join(artifact.path);
        match std::fs::read_to_string(&path) {
            Ok(contents) => {
                if let Some(code) = validate_mounted_receipt_artifact(artifact, &contents) {
                    issue_count = issue_count.saturating_add(1);
                    eprintln!(
                        "receipt={} path={} code={}",
                        artifact.receipt,
                        artifact.path,
                        artifact_code(code),
                    );
                }
                if let Some(family) = artifact.pty_family
                    && let Some(code) = validate_mounted_family_pty_receipt(family, &contents)
                {
                    issue_count = issue_count.saturating_add(1);
                    eprintln!(
                        "receipt={} path={} code={code:?}",
                        artifact.receipt, artifact.path,
                    );
                }
            }
            Err(error) => {
                issue_count = issue_count.saturating_add(1);
                eprintln!(
                    "receipt={} path={} code=MissingArtifact error={error}",
                    artifact.receipt, artifact.path,
                );
            }
        }
    }

    for artifact in known_mounted_family_iced_receipt_artifacts() {
        let path = root.join(artifact.path);
        match std::fs::read_to_string(&path) {
            Ok(contents) => {
                if !contents.contains(artifact.marker) {
                    issue_count = issue_count.saturating_add(1);
                    eprintln!(
                        "receipt={} path={} code=MissingMarker",
                        artifact.receipt, artifact.path,
                    );
                }
                if let Some(code) = validate_mounted_family_iced_receipt(artifact.family, &contents)
                {
                    issue_count = issue_count.saturating_add(1);
                    eprintln!(
                        "receipt={} path={} code={code:?}",
                        artifact.receipt, artifact.path,
                    );
                }
            }
            Err(error) => {
                issue_count = issue_count.saturating_add(1);
                eprintln!(
                    "receipt={} path={} code=MissingArtifact error={error}",
                    artifact.receipt, artifact.path,
                );
            }
        }
    }

    let cells = built_in_mounted_family_cells();
    for issue in validate_mounted_family_cells(&cells) {
        issue_count = issue_count.saturating_add(1);
        eprintln!(
            "family={} target={} code={:?} subject={}",
            issue.family.label(),
            issue.target.as_str(),
            issue.code,
            issue.subject,
        );
    }

    print!("{}", render_mounted_family_cells(&cells));

    if issue_count == 0 {
        ExitCode::SUCCESS
    } else {
        eprintln!("headless mounted family rail failed: {issue_count} issue(s)");
        ExitCode::FAILURE
    }
}

fn artifact_code(code: MountedFamilyArtifactIssueCode) -> &'static str {
    match code {
        MountedFamilyArtifactIssueCode::EmptyArtifact => "EmptyArtifact",
        MountedFamilyArtifactIssueCode::MissingMarker => "MissingMarker",
    }
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}
