//! Owner-relative downstream application-authority contract checks.
//!
//! The retired downstream-authority shell rail validated a pinned Tile
//! inventory, a generic single-writer matrix, nominal identity examples, source
//! and manifest scans, and a content-addressed contract receipt. These helpers
//! keep the pure parsing and scanning rules testable; process execution and
//! filesystem access stay in `rats-xtask`.

/// Pinned downstream Tile revision named by the inventory and compatibility block.
pub const PINNED_TILE_REVISION: &str = "62df72ca1ebbb33d96ca3c2714efed15054afe99";

/// Exact inventory header.
pub const INVENTORY_HEADER: &str = "fact\towner\tevidence\tclassification";

/// Exact authority-matrix header.
pub const MATRIX_HEADER: &str = "domain\tdeployment\tcanonical_writer\tfinal_validator_effect_owner\tallowed_inbound\tallowed_outbound\tfrontend_local_scope\tforbidden_dual_authority";

/// One source or manifest finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AuthorityFinding {
    /// Repository-relative path.
    pub path: String,
    /// One-based line number.
    pub line: usize,
    /// Matched downstream type or source token.
    pub detail: String,
}

impl AuthorityFinding {
    fn new(path: &str, line: usize, detail: impl Into<String>) -> Self {
        Self {
            path: path.to_string(),
            line,
            detail: detail.into(),
        }
    }
}

/// Validates the pinned Tile consumer inventory.
///
/// # Errors
///
/// Returns a diagnostic naming the header, row shape, row count, or duplicated
/// required fact.
pub fn validate_inventory(text: &str) -> Result<usize, String> {
    let mut lines = text.lines();
    match lines.next() {
        Some(header) if header == INVENTORY_HEADER => {}
        Some(header) => return Err(format!("inventory header mismatch: {header}")),
        None => return Err("inventory is empty".to_string()),
    }
    let mut rows = 0_usize;
    let mut facts = std::collections::BTreeMap::<&str, usize>::new();
    for (index, line) in lines.enumerate() {
        if line.is_empty() {
            continue;
        }
        let columns = line.split('\t').collect::<Vec<_>>();
        if columns.len() != 4 || columns.iter().any(|column| column.is_empty()) {
            return Err(format!(
                "inventory row {} is not four non-empty columns",
                index + 2
            ));
        }
        rows += 1;
        *facts.entry(columns[0]).or_default() += 1;
    }
    if rows < 20 {
        return Err(format!(
            "inventory has {rows} rows; at least 20 are required"
        ));
    }
    for fact in [
        "source-revision",
        "direct-rats-dependency.rat-chrome",
        "direct-rats-dependency.rat-keymap",
        "direct-rats-dependency.rat-leaderkey",
        "direct-rats-dependency.rat-scrolltile",
        "direct-rats-dependency.rat-widgets",
    ] {
        match facts.get(fact) {
            Some(1) => {}
            Some(count) => {
                return Err(format!(
                    "inventory fact '{fact}' appears {count} times; exactly one is required"
                ));
            }
            None => return Err(format!("inventory is missing required fact '{fact}'")),
        }
    }
    Ok(rows)
}

/// Validates the generic downstream authority matrix.
///
/// # Errors
///
/// Returns a diagnostic naming the header, row shape, duplicate domain,
/// canonical owner, externally-authoritative deployment, or row count.
pub fn validate_matrix(text: &str) -> Result<usize, String> {
    let mut lines = text.lines();
    match lines.next() {
        Some(header) if header == MATRIX_HEADER => {}
        Some(header) => return Err(format!("authority matrix header mismatch: {header}")),
        None => return Err("authority matrix is empty".to_string()),
    }
    let mut rows = 0_usize;
    let mut domains = std::collections::BTreeSet::new();
    for (index, line) in lines.enumerate() {
        if line.is_empty() {
            continue;
        }
        let columns = line.split('\t').collect::<Vec<_>>();
        if columns.len() != 8 {
            return Err(format!(
                "authority matrix row {} has {} columns; 8 are required",
                index + 2,
                columns.len()
            ));
        }
        if columns[0].is_empty() || !domains.insert(columns[0]) {
            return Err(format!(
                "authority matrix row {} has an empty or duplicate domain",
                index + 2
            ));
        }
        if !matches!(
            columns[2],
            "ratcore" | "renderer-adapter" | "application-shell" | "external-service"
        ) {
            return Err(format!(
                "authority matrix domain '{}' names unsupported canonical writer '{}'",
                columns[0], columns[2]
            ));
        }
        if !matches!(
            columns[3],
            "renderer-adapter" | "application-shell" | "external-service"
        ) {
            return Err(format!(
                "authority matrix domain '{}' names unsupported final validator '{}'",
                columns[0], columns[3]
            ));
        }
        if columns[4..].iter().any(|column| column.is_empty()) {
            return Err(format!(
                "authority matrix domain '{}' has an empty boundary column",
                columns[0]
            ));
        }
        if columns[1] == "externally-authoritative" && columns[2] != "external-service" {
            return Err(format!(
                "authority matrix domain '{}' is externally authoritative but names writer '{}'",
                columns[0], columns[2]
            ));
        }
        rows += 1;
    }
    if rows < 14 {
        return Err(format!(
            "authority matrix has {rows} rows; at least 14 are required"
        ));
    }
    Ok(rows)
}

/// Scans one source or manifest for forbidden Tile dependencies or source paths.
#[must_use]
pub fn scan_forbidden_source(path: &str, contents: &str) -> Vec<AuthorityFinding> {
    const CRATE_NAMES: &[&str] = &["tile-core", "tile-protocol", "tile-daemon", "tile-tui"];
    const SIMPLE_TOKENS: &[&str] = &["../tile", "TILE_SOURCE"];
    let mut findings = Vec::new();
    for (index, line) in contents.lines().enumerate() {
        let line_number = index + 1;
        let crate_hit = CRATE_NAMES
            .iter()
            .find(|token| contains_bounded(line, token));
        if let Some(token) = crate_hit {
            findings.push(AuthorityFinding::new(path, line_number, *token));
        }
        if SIMPLE_TOKENS.iter().any(|token| line.contains(token)) {
            findings.push(AuthorityFinding::new(
                path,
                line_number,
                "forbidden tile source path",
            ));
        }
        if ["tile_core", "tile_protocol", "tile_daemon"]
            .iter()
            .any(|token| contains_bounded(line, token))
            && (line.trim_start().starts_with("use ")
                || line.trim_start().starts_with("extern crate "))
        {
            findings.push(AuthorityFinding::new(
                path,
                line_number,
                "forbidden tile source import",
            ));
        }
    }
    findings
}

/// Scans one source or manifest for downstream Folio authority.
#[must_use]
pub fn scan_folio_authority(path: &str, contents: &str) -> Vec<AuthorityFinding> {
    const TOKENS: &[&str] = &[
        "folio_engine",
        "folio_reader",
        "folio-engine",
        "folio-reader",
    ];
    let mut findings = Vec::new();
    for (index, line) in contents.lines().enumerate() {
        let Some(token) = TOKENS.iter().find(|token| contains_bounded(line, token)) else {
            continue;
        };
        let prefix = match *token {
            "folio_engine" => "folio_engine::",
            "folio_reader" => "folio_reader::",
            _ => "",
        };
        let detail = if prefix.is_empty() {
            (*token).to_string()
        } else if let Some(start) = line.find(prefix) {
            let tail = &line[start..];
            let end = tail
                .find(|character: char| {
                    !(character.is_ascii_alphanumeric() || character == '_' || character == ':')
                })
                .unwrap_or(tail.len());
            tail[..end].to_string()
        } else {
            (*token).to_string()
        };
        findings.push(AuthorityFinding::new(path, index + 1, detail));
    }
    findings
}

/// Renders the content-addressed downstream contract receipt.
#[must_use]
pub fn render_contract_receipt(
    inventory_sha256: &str,
    matrix_sha256: &str,
    examples_sha256: &str,
) -> String {
    format!(
        "schema=downstream-application-authority-v1\n\
         tile_revision={PINNED_TILE_REVISION}\n\
         inventory_sha256={inventory_sha256}\n\
         matrix_sha256={matrix_sha256}\n\
         examples_sha256={examples_sha256}\n\
         identity_namespace_negative=pass\n\
         ambiguous_owner_negative=pass\n\
         forbidden_dependency_seeds=pass\n\
         folio_authority_negative=pass\n\
         normal_metadata_without_downstream=pass\n\
         claim=owner-relative-contract-only\n"
    )
}

fn contains_bounded(line: &str, token: &str) -> bool {
    let mut offset = 0;
    while let Some(found) = line[offset..].find(token) {
        let start = offset + found;
        let end = start + token.len();
        let before = line[..start].chars().next_back();
        let after = line[end..].chars().next();
        let bounded = |neighbor: Option<char>| {
            neighbor.is_none_or(|character| !(character.is_alphanumeric() || character == '_'))
        };
        if bounded(before) && bounded(after) {
            return true;
        }
        offset = end;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{
        MATRIX_HEADER, PINNED_TILE_REVISION, render_contract_receipt, scan_folio_authority,
        scan_forbidden_source, validate_inventory, validate_matrix,
    };

    const INVENTORY: &str = "fact\towner\tevidence\tclassification\n\
source-revision\tpinned\tcommit\tchecked\n\
direct-rats-dependency.rat-chrome\tTile\tmetadata\tchecked\n\
direct-rats-dependency.rat-keymap\tTile\tmetadata\tchecked\n\
direct-rats-dependency.rat-leaderkey\tTile\tmetadata\tchecked\n\
direct-rats-dependency.rat-scrolltile\tTile\tmetadata\tchecked\n\
direct-rats-dependency.rat-widgets\tTile\tmetadata\tchecked\n";

    fn inventory_fixture() -> String {
        let mut text = INVENTORY.to_string();
        for index in 0..14 {
            text.push_str(&format!("extra-{index}\towner\tevidence\tchecked\n"));
        }
        text
    }

    fn matrix_fixture() -> String {
        let mut text = format!("{MATRIX_HEADER}\n");
        for index in 0..14 {
            text.push_str(&format!(
                "domain-{index}\tsingle-owner\tapplication-shell\trenderer-adapter\tnone\tsnapshot\tlocal\tone writer\n"
            ));
        }
        text
    }

    #[test]
    fn inventory_accepts_the_checked_shape() {
        assert_eq!(validate_inventory(&inventory_fixture()).expect("valid"), 20);
    }

    #[test]
    fn inventory_rejects_missing_required_fact() {
        let text = inventory_fixture().replace("direct-rats-dependency.rat-keymap", "other-fact");
        let error = validate_inventory(&text).expect_err("missing fact");
        assert!(
            error.contains("direct-rats-dependency.rat-keymap"),
            "{error}"
        );
    }

    #[test]
    fn matrix_accepts_the_checked_shape() {
        assert_eq!(validate_matrix(&matrix_fixture()).expect("valid"), 14);
    }

    #[test]
    fn matrix_rejects_externally_authoritative_ratcore_writer() {
        let text = matrix_fixture().replace(
            "domain-0\tsingle-owner\tapplication-shell",
            "domain-0\texternally-authoritative\tapplication-shell",
        );
        let error = validate_matrix(&text).expect_err("invalid writer");
        assert!(error.contains("externally authoritative"), "{error}");
    }

    #[test]
    fn forbidden_source_scan_names_the_rejected_import() {
        let findings = scan_forbidden_source(
            "ratcore/src/lib.rs",
            "use tile_core::ViewId;\nconst SOURCE: &str = env!(\"TILE_SOURCE\");\n",
        );
        assert_eq!(findings.len(), 2, "{findings:?}");
    }

    #[test]
    fn folio_scan_reports_the_downstream_type() {
        let findings = scan_folio_authority(
            "ratcore/src/lib.rs",
            "fn open(_: folio_reader::FolioReader) {}\n",
        );
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].detail, "folio_reader::FolioReader");
    }

    #[test]
    fn contract_receipt_names_the_pinned_revision_and_claim() {
        let receipt = render_contract_receipt("inventory", "matrix", "examples");
        assert!(receipt.contains(&format!("tile_revision={PINNED_TILE_REVISION}")));
        assert!(receipt.ends_with("claim=owner-relative-contract-only\n"));
        assert!(receipt.contains("identity_namespace_negative=pass"));
    }
}
