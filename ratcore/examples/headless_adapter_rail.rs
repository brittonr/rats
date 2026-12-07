use std::path::Path;
use std::process::ExitCode;

use ratcore::headless_components::{
    AdapterRailIssue, built_in_adapter_expectations, validate_adapter_source,
};

fn main() -> ExitCode {
    let root = std::env::args()
        .nth(1)
        .map_or_else(repository_root, std::path::PathBuf::from);
    let expectations = built_in_adapter_expectations();
    let mut issue_count = 0_usize;
    for expectation in expectations {
        let path = root.join(expectation.source_path);
        match std::fs::read_to_string(&path) {
            Ok(source) => {
                let issues = validate_adapter_source(expectation, expectation.source_path, &source);
                issue_count = issue_count.saturating_add(issues.len());
                for issue in issues {
                    report(&issue);
                }
            }
            Err(error) => {
                issue_count = issue_count.saturating_add(1);
                eprintln!(
                    "adapter={} stack={} family={} behavior=adapter source code=MissingAdapterSource error={error}",
                    expectation.source_path,
                    expectation.stack.as_str(),
                    expectation.family.label(),
                );
            }
        }
    }
    if issue_count == 0 {
        println!(
            "headless adapter rail passed: {} reviewed adapters",
            expectations.len()
        );
        ExitCode::SUCCESS
    } else {
        eprintln!("headless adapter rail failed: {issue_count} issue(s)");
        ExitCode::FAILURE
    }
}

fn repository_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| std::path::PathBuf::from("."), Path::to_path_buf)
}

fn report(issue: &AdapterRailIssue) {
    eprintln!("{}", issue.render());
}
