//! Package maturity and publication graduation policy.
//!
//! The policy is pure: callers supply inventory rows and evidence facts.
//! `rats-xtask` reads the inventory, documentation, Cargo metadata, and
//! host-portability matrix and passes the facts in.

use crate::hygiene::RuleViolation;

/// Rule identifier for ladder values and ordering.
pub const RULE_GRADUATION_LADDER: &str = "graduation-ladder";
/// Rule identifier for missing promotion evidence.
pub const RULE_GRADUATION_CRITERIA: &str = "graduation-criteria";
/// Rule identifier for a facade exceeding its least mature member.
pub const RULE_FACADE_MINIMUM: &str = "facade-minimum";
/// Rule identifier for a `published` row without an owner publish decision.
pub const RULE_PUBLICATION_DECISION: &str = "publication-decision";

/// Decision value that authorizes publication.
pub const DECISION_PUBLISH: &str = "publish";
/// Decision value that records publication intent without authorization.
pub const DECISION_HOLD: &str = "hold";

/// Inventory role for reusable public libraries.
pub const ROLE_PUBLIC_LIBRARY: &str = "public-library";
/// Inventory role for re-export-only facades.
pub const ROLE_FACADE: &str = "facade";
/// Inventory role for applications and shell packages.
pub const ROLE_APPLICATION: &str = "application";
/// Inventory role for non-publishable evidence fixtures.
pub const ROLE_EVIDENCE_FIXTURE: &str = "evidence-fixture";

/// Maturity ladder in ascending order.
pub const MATURITY_LADDER: &[&str] = &["experimental", "preview", "maintained"];
/// Publication ladder in ascending order.
pub const PUBLICATION_LADDER: &[&str] = &["not-approved", "approved", "published"];

/// Criteria required before a public library or facade claims `maintained`.
pub const MAINTAINED_CRITERIA: &[&str] = &[
    "named-owner",
    "documented-public-api",
    "package-scoped-rails",
    "host-portability-cells",
    "two-consumers",
];

/// Criteria required before a package claims `approved`.
pub const APPROVED_CRITERIA: &[&str] = &[
    "owner-decision",
    "semver-policy",
    "msrv",
    "license-notice-audit",
    "cargo-package",
];

/// One `docs/package-inventory.tsv` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryEntry {
    /// Cargo package name.
    pub package: String,
    /// Inventory role.
    pub role: String,
    /// Maturity ladder value.
    pub maturity: String,
    /// Publication ladder value.
    pub publication: String,
    /// Declared target scope.
    pub target: String,
    /// Documentation entrypoint.
    pub documentation: String,
    /// Named owner.
    pub owner: String,
}

impl InventoryEntry {
    /// Builds an inventory entry.
    #[must_use]
    pub fn new(
        package: &str,
        role: &str,
        maturity: &str,
        publication: &str,
        target: &str,
        documentation: &str,
        owner: &str,
    ) -> Self {
        Self {
            package: package.to_string(),
            role: role.to_string(),
            maturity: maturity.to_string(),
            publication: publication.to_string(),
            target: target.to_string(),
            documentation: documentation.to_string(),
            owner: owner.to_string(),
        }
    }
}

/// Promotion evidence gathered outside the inventory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GraduationFacts {
    /// Cargo package name.
    pub package: String,
    /// Normal dependency package names.
    pub members: Vec<String>,
    /// Workspace packages that normally depend on this package.
    pub consumers: Vec<String>,
    /// Documentation exists and documents the package.
    pub documented_public_api: bool,
    /// A package-scoped check or requirement marker exists.
    pub package_rails: bool,
    /// Every declared-target host-portability cell is supported.
    pub host_cells_supported: bool,
    /// A recorded owner decision exists.
    pub owner_decision: bool,
    /// Decision recorded for this package (`hold` or `publish`).
    pub recorded_decision: Option<String>,
    /// Version recorded with the owner decision.
    pub recorded_version: Option<String>,
    /// Cargo manifest version.
    pub manifest_version: Option<String>,
    /// A written semver policy exists.
    pub semver_policy: bool,
    /// The package declares its MSRV.
    pub msrv: bool,
    /// License and notice audit evidence exists.
    pub license_notice_audit: bool,
    /// A passing `cargo package` receipt exists.
    pub cargo_package: bool,
}

/// One row of the checked publication decision record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicationDecision {
    /// Cargo package name.
    pub package: String,
    /// Owner decision: `hold` or `publish`.
    pub decision: String,
    /// Version the decision covers.
    pub version: String,
    /// Named owner record.
    pub owner: String,
    /// ISO-8601 decision date.
    pub decided_on: String,
}

/// Parses `docs/publication-decisions.tsv`.
///
/// # Errors
///
/// Returns a diagnostic naming the line when the header, a column count, a
/// decision value, or a field is invalid.
pub fn parse_publication_decisions(text: &str) -> Result<Vec<PublicationDecision>, String> {
    const HEADER: &str = "package\tdecision\tversion\towner\tdecided_on";
    let mut decisions = Vec::new();
    let mut saw_header = false;
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if !saw_header {
            if line != HEADER {
                return Err(format!(
                    "docs/publication-decisions.tsv:{line_number}: expected header '{HEADER}'"
                ));
            }
            saw_header = true;
            continue;
        }
        let columns = line.split('\t').collect::<Vec<_>>();
        if columns.len() != 5 {
            return Err(format!(
                "docs/publication-decisions.tsv:{line_number}: expected 5 columns, found {}",
                columns.len()
            ));
        }
        if columns[1] != DECISION_HOLD && columns[1] != DECISION_PUBLISH {
            return Err(format!(
                "docs/publication-decisions.tsv:{line_number}: decision '{}' must be '{DECISION_HOLD}' or '{DECISION_PUBLISH}'",
                columns[1]
            ));
        }
        for (name, value) in [
            ("package", columns[0]),
            ("version", columns[2]),
            ("owner", columns[3]),
            ("decided_on", columns[4]),
        ] {
            if value.trim().is_empty() {
                return Err(format!(
                    "docs/publication-decisions.tsv:{line_number}: field '{name}' is empty"
                ));
            }
        }
        decisions.push(PublicationDecision {
            package: columns[0].to_string(),
            decision: columns[1].to_string(),
            version: columns[2].to_string(),
            owner: columns[3].to_string(),
            decided_on: columns[4].to_string(),
        });
    }
    if !saw_header {
        return Err("docs/publication-decisions.tsv: missing column header".to_string());
    }
    Ok(decisions)
}

impl GraduationFacts {
    /// Builds empty facts for a package.
    #[must_use]
    pub fn new(package: &str) -> Self {
        Self {
            package: package.to_string(),
            ..Self::default()
        }
    }
}

fn criterion_met(entry: &InventoryEntry, facts: Option<&GraduationFacts>, criterion: &str) -> bool {
    match criterion {
        "named-owner" => !entry.owner.is_empty() && entry.owner != "-",
        "documented-public-api" => facts.is_some_and(|facts| facts.documented_public_api),
        "package-scoped-rails" => facts.is_some_and(|facts| facts.package_rails),
        "host-portability-cells" => facts.is_some_and(|facts| facts.host_cells_supported),
        "two-consumers" => facts.is_some_and(|facts| {
            facts.consumers.len() >= 2
                && facts
                    .consumers
                    .iter()
                    .any(|consumer| !consumer.contains("showcase"))
        }),
        "owner-decision" => facts.is_some_and(|facts| facts.owner_decision),
        "semver-policy" => facts.is_some_and(|facts| facts.semver_policy),
        "msrv" => facts.is_some_and(|facts| facts.msrv),
        "license-notice-audit" => facts.is_some_and(|facts| facts.license_notice_audit),
        "cargo-package" => facts.is_some_and(|facts| facts.cargo_package),
        _ => false,
    }
}

fn rank(ladder: &[&str], value: &str) -> Option<usize> {
    ladder.iter().position(|entry| *entry == value)
}

fn ladder_violation(entry: &InventoryEntry, detail: &str) -> RuleViolation {
    RuleViolation {
        package: entry.package.clone(),
        subject: "docs/package-inventory.tsv".to_string(),
        rule: RULE_GRADUATION_LADDER,
        message: format!(
            "package '{}' {detail} (rule {RULE_GRADUATION_LADDER})",
            entry.package
        ),
    }
}

fn criterion_violation(entry: &InventoryEntry, criterion: &str) -> RuleViolation {
    RuleViolation {
        package: entry.package.clone(),
        subject: criterion.to_string(),
        rule: RULE_GRADUATION_CRITERIA,
        message: format!(
            "package '{}' claims '{}' but promotion criterion '{criterion}' is unmet (rule {RULE_GRADUATION_CRITERIA})",
            entry.package, entry.maturity
        ),
    }
}

fn missing_approved_criterion(entry: &InventoryEntry, criterion: &str) -> RuleViolation {
    RuleViolation {
        package: entry.package.clone(),
        subject: criterion.to_string(),
        rule: RULE_GRADUATION_CRITERIA,
        message: format!(
            "package '{}' claims publication '{}' but approval criterion '{criterion}' is unmet (rule {RULE_GRADUATION_CRITERIA})",
            entry.package, entry.publication
        ),
    }
}

/// Validates ladder values, promotion criteria, and facade minimums.
///
/// `entries` are the current inventory rows. `facts` carry evidence gathered
/// by the caller; missing facts are treated as unmet evidence.
#[must_use]
pub fn validate_graduation(
    entries: &[InventoryEntry],
    facts: &[GraduationFacts],
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    let facts_by_package = facts
        .iter()
        .map(|facts| (facts.package.as_str(), facts))
        .collect::<std::collections::BTreeMap<_, _>>();
    let entries_by_package = entries
        .iter()
        .map(|entry| (entry.package.as_str(), entry))
        .collect::<std::collections::BTreeMap<_, _>>();

    for entry in entries {
        let maturity_rank = rank(MATURITY_LADDER, &entry.maturity);
        let evidence_only_maturity =
            entry.maturity == "evidence-only" && entry.role == ROLE_EVIDENCE_FIXTURE;
        if maturity_rank.is_none() && !evidence_only_maturity {
            violations.push(ladder_violation(
                entry,
                &format!(
                    "has unknown maturity '{}' for role '{}'; expected one of {}",
                    entry.maturity,
                    entry.role,
                    MATURITY_LADDER.join(", ")
                ),
            ));
        }
        let publication_rank = rank(PUBLICATION_LADDER, &entry.publication);
        let non_publishable = entry.publication == "non-publishable"
            && matches!(
                entry.role.as_str(),
                ROLE_APPLICATION | ROLE_EVIDENCE_FIXTURE
            );
        if publication_rank.is_none() && !non_publishable {
            violations.push(ladder_violation(
                entry,
                &format!(
                    "has unknown publication '{}' for role '{}'; expected one of {}",
                    entry.publication,
                    entry.role,
                    PUBLICATION_LADDER.join(", ")
                ),
            ));
        }
        if !matches!(
            entry.role.as_str(),
            ROLE_PUBLIC_LIBRARY | ROLE_FACADE | ROLE_APPLICATION | ROLE_EVIDENCE_FIXTURE
        ) {
            violations.push(ladder_violation(
                entry,
                &format!("has unknown inventory role '{}'", entry.role),
            ));
        }
        if matches!(
            entry.role.as_str(),
            ROLE_APPLICATION | ROLE_EVIDENCE_FIXTURE
        ) && entry.publication != "non-publishable"
        {
            violations.push(ladder_violation(
                entry,
                &format!(
                    "has role '{}' but publication '{}'; this role must be non-publishable",
                    entry.role, entry.publication
                ),
            ));
        }
        if entry.publication == "published" && entry.maturity != "maintained" {
            violations.push(ladder_violation(
                entry,
                "claims publication 'published' without maturity 'maintained'",
            ));
        }

        let facts = facts_by_package.get(entry.package.as_str()).copied();
        if matches!(entry.role.as_str(), ROLE_PUBLIC_LIBRARY | ROLE_FACADE)
            && entry.maturity == "maintained"
        {
            for criterion in MAINTAINED_CRITERIA {
                if !criterion_met(entry, facts, criterion) {
                    violations.push(criterion_violation(entry, criterion));
                }
            }
        }
        if entry.publication == "published"
            || (entry.publication == "approved" && entry.maturity == "maintained")
        {
            for criterion in APPROVED_CRITERIA {
                if !criterion_met(entry, facts, criterion) {
                    violations.push(missing_approved_criterion(entry, criterion));
                }
            }
        }
        if entry.publication == "published" {
            violations.extend(publication_decision_violations(entry, facts));
        }
    }

    for entry in entries {
        if entry.role != ROLE_FACADE {
            continue;
        }
        let Some(facts) = facts_by_package.get(entry.package.as_str()).copied() else {
            violations.push(RuleViolation {
                package: entry.package.clone(),
                subject: "members".to_string(),
                rule: RULE_FACADE_MINIMUM,
                message: format!(
                    "facade '{}' has no recorded members (rule {RULE_FACADE_MINIMUM})",
                    entry.package
                ),
            });
            continue;
        };
        if facts.members.is_empty() {
            violations.push(RuleViolation {
                package: entry.package.clone(),
                subject: "members".to_string(),
                rule: RULE_FACADE_MINIMUM,
                message: format!(
                    "facade '{}' has no members; a facade must aggregate public libraries (rule {RULE_FACADE_MINIMUM})",
                    entry.package
                ),
            });
            continue;
        }
        let Some(facade_maturity) = rank(MATURITY_LADDER, &entry.maturity) else {
            continue;
        };
        let Some(facade_publication) = rank(PUBLICATION_LADDER, &entry.publication) else {
            continue;
        };
        let mut member_maturity_min: Option<(usize, &str)> = None;
        let mut member_publication_min: Option<(usize, &str)> = None;
        for member in &facts.members {
            let Some(member_entry) = entries_by_package.get(member.as_str()).copied() else {
                violations.push(RuleViolation {
                    package: entry.package.clone(),
                    subject: member.clone(),
                    rule: RULE_FACADE_MINIMUM,
                    message: format!(
                        "facade '{}' member '{member}' is missing from the inventory (rule {RULE_FACADE_MINIMUM})",
                        entry.package
                    ),
                });
                continue;
            };
            if member_entry.role != ROLE_PUBLIC_LIBRARY {
                violations.push(RuleViolation {
                    package: entry.package.clone(),
                    subject: member.clone(),
                    rule: RULE_FACADE_MINIMUM,
                    message: format!(
                        "facade '{}' member '{}' has role '{}'; facades may only aggregate '{ROLE_PUBLIC_LIBRARY}' packages (rule {RULE_FACADE_MINIMUM})",
                        entry.package, member, member_entry.role
                    ),
                });
            }
            if let Some(rank) = rank(MATURITY_LADDER, &member_entry.maturity) {
                member_maturity_min = Some(match member_maturity_min {
                    Some((current, current_member)) if current <= rank => (current, current_member),
                    _ => (rank, member_entry.package.as_str()),
                });
            }
            if let Some(rank) = rank(PUBLICATION_LADDER, &member_entry.publication) {
                member_publication_min = Some(match member_publication_min {
                    Some((current, current_member)) if current <= rank => (current, current_member),
                    _ => (rank, member_entry.package.as_str()),
                });
            }
        }
        if let Some((minimum, member)) = member_maturity_min {
            if facade_maturity > minimum {
                violations.push(RuleViolation {
                    package: entry.package.clone(),
                    subject: member.to_string(),
                    rule: RULE_FACADE_MINIMUM,
                    message: format!(
                        "facade '{}' claims maturity '{}' above member minimum '{}' ({member}); a facade may not exceed its least mature member (rule {RULE_FACADE_MINIMUM})",
                        entry.package,
                        entry.maturity,
                        MATURITY_LADDER[minimum]
                    ),
                });
            }
        }
        if let Some((minimum, member)) = member_publication_min {
            if facade_publication > minimum {
                violations.push(RuleViolation {
                    package: entry.package.clone(),
                    subject: member.to_string(),
                    rule: RULE_FACADE_MINIMUM,
                    message: format!(
                        "facade '{}' claims publication '{}' above member minimum '{}' ({member}); a facade may not exceed its least approved member (rule {RULE_FACADE_MINIMUM})",
                        entry.package,
                        entry.publication,
                        PUBLICATION_LADDER[minimum]
                    ),
                });
            }
        }
    }

    violations.sort();
    violations.dedup();
    violations
}

fn publication_decision_violations(
    entry: &InventoryEntry,
    facts: Option<&GraduationFacts>,
) -> Vec<RuleViolation> {
    let Some(facts) = facts else {
        return vec![publication_decision_violation(
            entry,
            "no recorded owner decision",
        )];
    };
    let Some(decision) = facts.recorded_decision.as_deref() else {
        return vec![publication_decision_violation(
            entry,
            "no recorded owner decision",
        )];
    };
    if decision == DECISION_HOLD {
        return vec![publication_decision_violation(
            entry,
            "the recorded owner decision is 'hold', not 'publish'",
        )];
    }
    if decision != DECISION_PUBLISH {
        return vec![publication_decision_violation(
            entry,
            &format!("the recorded owner decision '{decision}' is unknown"),
        )];
    }
    let recorded = facts.recorded_version.as_deref().unwrap_or("");
    if recorded.is_empty() {
        return vec![publication_decision_violation(
            entry,
            "the recorded owner decision has no version",
        )];
    }
    let manifest = facts.manifest_version.as_deref().unwrap_or("");
    if recorded != manifest {
        return vec![publication_decision_violation(
            entry,
            &format!(
                "the recorded owner decision covers version '{recorded}' but the Cargo manifest version is '{manifest}'"
            ),
        )];
    }
    Vec::new()
}

fn publication_decision_violation(entry: &InventoryEntry, detail: &str) -> RuleViolation {
    RuleViolation {
        package: entry.package.clone(),
        subject: "publication-decision".to_string(),
        rule: RULE_PUBLICATION_DECISION,
        message: format!(
            "package '{}' claims publication 'published' but {detail}; record the owner decision and version in docs/publication-decisions.tsv (rule {RULE_PUBLICATION_DECISION})",
            entry.package
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        APPROVED_CRITERIA, DECISION_HOLD, DECISION_PUBLISH, GraduationFacts, InventoryEntry,
        MAINTAINED_CRITERIA, RULE_FACADE_MINIMUM, RULE_GRADUATION_CRITERIA, RULE_GRADUATION_LADDER,
        RULE_PUBLICATION_DECISION, parse_publication_decisions, validate_graduation,
    };

    fn entry(package: &str, role: &str, maturity: &str, publication: &str) -> InventoryEntry {
        InventoryEntry::new(
            package,
            role,
            maturity,
            publication,
            "linux-terminal",
            "./docs/package-inventory.md",
            "subwayrat-maintainers",
        )
    }

    fn subwayrat_facade(maturity: &str, publication: &str) -> InventoryEntry {
        entry("subwayrat", "facade", maturity, publication)
    }

    #[test]
    fn under_evidenced_promotion_lists_every_unmet_maintained_criterion() {
        let entries = vec![
            entry("rat-table", "public-library", "maintained", "not-approved"),
            subwayrat_facade("preview", "not-approved"),
        ];
        let facts = vec![
            GraduationFacts {
                package: "rat-table".to_string(),
                consumers: vec!["rat-showcase".to_string()],
                ..GraduationFacts::default()
            },
            GraduationFacts {
                package: "subwayrat".to_string(),
                members: vec!["rat-table".to_string()],
                ..GraduationFacts::default()
            },
        ];
        let violations = validate_graduation(&entries, &facts);
        let subjects = violations
            .iter()
            .filter(|violation| {
                violation.package == "rat-table" && violation.rule == RULE_GRADUATION_CRITERIA
            })
            .map(|violation| violation.subject.as_str())
            .collect::<Vec<_>>();
        for criterion in [
            "documented-public-api",
            "package-scoped-rails",
            "host-portability-cells",
            "two-consumers",
        ] {
            assert!(
                subjects.contains(&criterion),
                "missing criterion {criterion}: {violations:#?}"
            );
        }
        assert!(
            violations
                .iter()
                .all(|violation| violation.message.contains(violation.subject.as_str())),
            "every criterion diagnostic must name its criterion: {violations:#?}"
        );
        assert!(
            !subjects.contains(&"named-owner"),
            "named owner is present: {violations:#?}"
        );
        let _ = MAINTAINED_CRITERIA;
    }

    #[test]
    fn facade_cannot_exceed_its_least_mature_member() {
        let entries = vec![
            entry("rat-table", "public-library", "preview", "not-approved"),
            subwayrat_facade("maintained", "not-approved"),
        ];
        let facts = vec![
            GraduationFacts {
                package: "rat-table".to_string(),
                consumers: vec!["rat-showcase".to_string(), "rat-workbench".to_string()],
                ..GraduationFacts::default()
            },
            GraduationFacts {
                package: "subwayrat".to_string(),
                members: vec!["rat-table".to_string()],
                consumers: vec!["rat-showcase".to_string(), "rat-workbench".to_string()],
                documented_public_api: true,
                package_rails: true,
                host_cells_supported: true,
                ..GraduationFacts::default()
            },
        ];
        let violations = validate_graduation(&entries, &facts);
        assert!(
            violations.iter().any(|violation| {
                violation.package == "subwayrat"
                    && violation.rule == RULE_FACADE_MINIMUM
                    && violation.subject == "rat-table"
                    && violation.message.contains("above member minimum 'preview'")
            }),
            "{violations:#?}"
        );
    }

    #[test]
    fn approved_publication_requires_each_approval_criterion() {
        let entries = vec![
            entry("rat-table", "public-library", "maintained", "approved"),
            subwayrat_facade("preview", "not-approved"),
        ];
        let facts = vec![
            GraduationFacts {
                package: "rat-table".to_string(),
                consumers: vec!["rat-showcase".to_string(), "rat-workbench".to_string()],
                documented_public_api: true,
                package_rails: true,
                host_cells_supported: true,
                ..GraduationFacts::default()
            },
            GraduationFacts {
                package: "subwayrat".to_string(),
                members: vec!["rat-table".to_string()],
                ..GraduationFacts::default()
            },
        ];
        let violations = validate_graduation(&entries, &facts);
        for criterion in APPROVED_CRITERIA {
            assert!(
                violations.iter().any(|violation| {
                    violation.package == "rat-table"
                        && violation.rule == RULE_GRADUATION_CRITERIA
                        && violation.subject == *criterion
                }),
                "missing approval criterion {criterion}: {violations:#?}"
            );
        }
    }

    #[test]
    fn ladder_rejects_unknown_values_and_published_without_maintained() {
        let entries = vec![
            InventoryEntry::new(
                "rat-odd",
                "public-library",
                "stable",
                "approved",
                "portable",
                "./docs/package-inventory.md",
                "subwayrat-maintainers",
            ),
            entry("rat-published", "public-library", "preview", "published"),
        ];
        let violations = validate_graduation(&entries, &[]);
        assert!(
            violations.iter().any(|violation| {
                violation.package == "rat-odd" && violation.rule == RULE_GRADUATION_LADDER
            }),
            "{violations:#?}"
        );
        assert!(
            violations.iter().any(|violation| {
                violation.package == "rat-published"
                    && violation.message.contains("without maturity 'maintained'")
            }),
            "{violations:#?}"
        );
    }

    #[test]
    fn facade_members_must_be_listed_public_libraries() {
        let entries = vec![
            entry(
                "rat-showcase",
                "application",
                "maintained",
                "non-publishable",
            ),
            subwayrat_facade("preview", "not-approved"),
        ];
        let facts = vec![GraduationFacts {
            package: "subwayrat".to_string(),
            members: vec!["rat-showcase".to_string()],
            ..GraduationFacts::default()
        }];
        let violations = validate_graduation(&entries, &facts);
        assert!(
            violations.iter().any(|violation| {
                violation.package == "subwayrat"
                    && violation.subject == "rat-showcase"
                    && violation.message.contains("role 'application'")
            }),
            "{violations:#?}"
        );
    }

    fn published_ratcore(decision: Option<&str>, version: Option<&str>) -> GraduationFacts {
        GraduationFacts {
            package: "ratcore".to_string(),
            consumers: vec!["rat-showcase".to_string(), "rat-workbench".to_string()],
            documented_public_api: true,
            package_rails: true,
            host_cells_supported: true,
            owner_decision: decision.is_some(),
            recorded_decision: decision.map(str::to_string),
            recorded_version: version.map(str::to_string),
            manifest_version: Some("0.1.0".to_string()),
            semver_policy: true,
            msrv: true,
            license_notice_audit: true,
            cargo_package: true,
            ..GraduationFacts::default()
        }
    }

    fn published_entries() -> Vec<InventoryEntry> {
        vec![entry(
            "ratcore",
            "public-library",
            "maintained",
            "published",
        )]
    }

    #[test]
    fn published_row_without_owner_decision_fails_naming_the_package() {
        let violations =
            validate_graduation(&published_entries(), &[published_ratcore(None, None)]);
        assert!(
            violations.iter().any(|violation| {
                violation.package == "ratcore"
                    && violation.rule == RULE_PUBLICATION_DECISION
                    && violation.message.contains("no recorded owner decision")
            }),
            "{violations:#?}"
        );
    }

    #[test]
    fn published_row_with_hold_decision_fails_readiness_alone_does_not_publish() {
        let violations = validate_graduation(
            &published_entries(),
            &[published_ratcore(Some(DECISION_HOLD), Some("0.1.0"))],
        );
        assert!(
            violations.iter().any(|violation| {
                violation.package == "ratcore"
                    && violation.rule == RULE_PUBLICATION_DECISION
                    && violation.message.contains("'hold'")
            }),
            "{violations:#?}"
        );
    }

    #[test]
    fn published_row_accepts_publish_decision_at_the_manifest_version() {
        let violations = validate_graduation(
            &published_entries(),
            &[published_ratcore(Some(DECISION_PUBLISH), Some("0.1.0"))],
        );
        assert!(
            violations
                .iter()
                .all(|violation| violation.rule != RULE_PUBLICATION_DECISION),
            "{violations:#?}"
        );
    }

    #[test]
    fn published_row_rejects_a_decision_for_another_version() {
        let violations = validate_graduation(
            &published_entries(),
            &[published_ratcore(Some(DECISION_PUBLISH), Some("0.2.0"))],
        );
        assert!(
            violations.iter().any(|violation| {
                violation.rule == RULE_PUBLICATION_DECISION
                    && violation.message.contains("'0.2.0'")
                    && violation.message.contains("'0.1.0'")
            }),
            "{violations:#?}"
        );
    }

    #[test]
    fn publication_decision_record_parses_hold_and_rejects_unknown_values() {
        let text = "package\tdecision\tversion\towner\tdecided_on\n\
                    ratcore\thold\t0.1.0\tratcore-maintainers\t2026-12-07\n";
        let decisions = parse_publication_decisions(text).expect("valid record");
        assert_eq!(decisions.len(), 1);
        assert_eq!(decisions[0].decision, DECISION_HOLD);
        assert_eq!(decisions[0].version, "0.1.0");

        let unknown = "package\tdecision\tversion\towner\tdecided_on\n\
                       ratcore\tmaybe\t0.1.0\tratcore-maintainers\t2026-12-07\n";
        let error = parse_publication_decisions(unknown).expect_err("unknown decision");
        assert!(error.contains("must be 'hold' or 'publish'"), "{error}");
    }
}
