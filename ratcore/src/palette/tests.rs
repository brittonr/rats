use super::*;

#[test]
fn generated_presets_validate() {
    let outcome = validate_generated_themes();

    assert!(outcome.is_valid());
    assert!(
        semantic_role_names(&crate::generated_theme_tokens::GENERATED_THEME_PRESETS[0])
            .contains(&"primary")
    );
}

#[test]
fn css_export_preserves_semantic_roles() {
    let css = export_css(&crate::generated_theme_tokens::GENERATED_THEME_PRESETS[0]);

    assert!(css.contains("--rats-primary"));
    assert!(css.contains("--rats-warning"));
}

#[test]
fn invalid_theme_reports_missing_bad_color_duplicate_and_stale() {
    let bad_colors = &[crate::generated_theme_tokens::GeneratedColorToken {
        role: "primary",
        hex: "blue",
    }];
    let presets = &[
        crate::generated_theme_tokens::GeneratedThemePreset {
            name: "bad",
            variant: "dark",
            colors: bad_colors,
            css: "stale",
        },
        crate::generated_theme_tokens::GeneratedThemePreset {
            name: "duplicate",
            variant: "dark",
            colors: crate::generated_theme_tokens::RATS_LIGHT_COLORS,
            css: crate::generated_theme_tokens::RATS_LIGHT_CSS,
        },
    ];

    let outcome = validate_theme_presets(presets);

    assert!(!outcome.is_valid());
    assert!(!outcome.issues.is_empty());
    assert_issue(&outcome, ThemeIssueCode::MissingToken);
    assert_issue(&outcome, ThemeIssueCode::InvalidColor);
    assert_issue(&outcome, ThemeIssueCode::DuplicateVariant);
    assert_issue(&outcome, ThemeIssueCode::StaleGeneratedOutput);
}

#[test]
fn empty_renderer_projection_is_rejected() {
    let presets = &[crate::generated_theme_tokens::GeneratedThemePreset {
        name: "empty",
        variant: "empty",
        colors: &[],
        css: ":root[data-rats-theme=\"empty\"] {\n}\n",
    }];

    let outcome = validate_theme_presets(presets);

    assert_issue(&outcome, ThemeIssueCode::UnsupportedRendererMapping);
}

#[test]
fn fresh_theme_artifacts_validate_against_source_identity() {
    let source = theme_source();
    let artifacts = expected_theme_artifacts(
        &source,
        crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
    );

    let outcome = validate_theme_artifact_freshness(
        &source,
        &artifacts,
        crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
    );

    assert!(outcome.is_valid());
    assert_eq!(
        artifacts.len(),
        crate::generated_theme_tokens::GENERATED_THEME_PRESETS
            .len()
            .saturating_mul(RENDERER_ARTIFACTS_PER_PRESET)
    );
}

#[test]
fn theme_artifact_guard_rejects_missing_stale_and_unsupported_metadata() {
    let bad_source = ThemeTokenSource::new(
        "themes/rats-theme-tokens.ncl",
        theme_source_bytes(),
        "old-generator",
    );
    let mut artifacts = expected_theme_artifacts(
        &bad_source,
        crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
    );
    artifacts.pop();
    if let Some(first) = artifacts.first_mut() {
        first.content = b"stale".to_vec();
        first.source_blake3 = "stale-source".to_string();
    }
    artifacts.push(ThemeGeneratedArtifact::new(
        "theme-artifacts/bad/browser.generated",
        "browser",
        "old-generator",
        "stale-source",
        b"bad".to_vec(),
    ));

    let outcome = validate_theme_artifact_freshness(
        &bad_source,
        &artifacts,
        crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
    );

    assert!(!outcome.is_valid());
    assert!(outcome.issues.len() >= EXPECTED_ARTIFACT_GUARD_ISSUES);
    assert_issue(&outcome, ThemeIssueCode::MissingGeneratedArtifact);
    assert_issue(&outcome, ThemeIssueCode::StaleGeneratedOutput);
    assert_issue(&outcome, ThemeIssueCode::UnsupportedGenerator);
    assert_issue(&outcome, ThemeIssueCode::UnsupportedRendererMapping);
}

#[test]
fn theme_preview_matrix_covers_built_in_renderers_and_states() {
    let rows = theme_preview_matrix(crate::generated_theme_tokens::GENERATED_THEME_PRESETS);

    let outcome = validate_theme_preview_matrix(
        &rows,
        crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
    );

    assert!(outcome.is_valid());
    assert!(rows.iter().any(|row| row.renderer == RENDERER_RATATUI_RUST));
    assert!(
        rows.iter()
            .any(|row| row.renderer == RENDERER_METEORITE_CSS)
    );
    assert!(
        rows.iter()
            .all(|row| row.states.len() == PREVIEW_STATES.len())
    );
}

#[test]
fn theme_preview_matrix_rejects_missing_roles_and_renderer_mapping() {
    let rows = vec![ThemePreviewRow::new(
        "rats-light",
        "browser",
        vec!["focused".to_string()],
        vec!["missing-role".to_string()],
    )];

    let outcome = validate_theme_preview_matrix(
        &rows,
        crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
    );

    assert!(!outcome.is_valid());
    assert_issue(&outcome, ThemeIssueCode::MissingToken);
    assert_issue(&outcome, ThemeIssueCode::UnsupportedRendererMapping);
}

const EXPECTED_ARTIFACT_GUARD_ISSUES: usize = 4;

/// Schema-valid light preset whose muted text and warning indicator are too
/// light for their declared floors: `#9ca3af` on `#ffffff`/`#f8fafc` measures
/// below 4.5:1 and `#fef3c7` on the same surfaces measures below 3:1.
const LOW_CONTRAST_LIGHT_COLORS: &[crate::generated_theme_tokens::GeneratedColorToken] = &[
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "primary",
        hex: "#2563eb",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "secondary",
        hex: "#0891b2",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "background",
        hex: "#ffffff",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "surface",
        hex: "#f8fafc",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "text",
        hex: "#111827",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "text-muted",
        hex: "#9ca3af",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "success",
        hex: "#16a34a",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "warning",
        hex: "#fef3c7",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "error",
        hex: "#dc2626",
    },
];

const LOW_CONTRAST_LIGHT_CSS: &str = ":root[data-rats-theme=\"low-contrast-light\"] {\n  --rats-primary: #2563eb;\n  --rats-secondary: #0891b2;\n  --rats-background: #ffffff;\n  --rats-surface: #f8fafc;\n  --rats-text: #111827;\n  --rats-text-muted: #9ca3af;\n  --rats-success: #16a34a;\n  --rats-warning: #fef3c7;\n  --rats-error: #dc2626;\n}\n";

fn low_contrast_light_preset() -> crate::generated_theme_tokens::GeneratedThemePreset {
    crate::generated_theme_tokens::GeneratedThemePreset {
        name: "low-contrast-light",
        variant: "low",
        colors: LOW_CONTRAST_LIGHT_COLORS,
        css: LOW_CONTRAST_LIGHT_CSS,
    }
}

#[test]
fn builtin_preset_contrast_ratios_are_recorded() {
    use crate::theme_tokens::contrast;

    let expectations: &[(&str, &str, &str, f64)] = &[
        ("rats-terminal-dark", "text", "background", 17.0563),
        ("rats-terminal-dark", "text", "surface", 15.0212),
        ("rats-terminal-dark", "text-muted", "background", 7.3843),
        ("rats-terminal-dark", "text-muted", "surface", 6.5033),
        ("rats-terminal-dark", "primary", "background", 7.1579),
        ("rats-terminal-dark", "primary", "surface", 6.3039),
        ("rats-terminal-dark", "success", "background", 8.2277),
        ("rats-terminal-dark", "success", "surface", 7.2460),
        ("rats-terminal-dark", "warning", "background", 12.2420),
        ("rats-terminal-dark", "warning", "surface", 10.7814),
        ("rats-terminal-dark", "error", "background", 4.9819),
        ("rats-terminal-dark", "error", "surface", 4.3875),
        ("rats-light", "text", "background", 17.7397),
        ("rats-light", "text", "surface", 16.9551),
        ("rats-light", "text-muted", "background", 4.8345),
        ("rats-light", "text-muted", "surface", 4.6207),
        ("rats-light", "primary", "background", 5.1686),
        ("rats-light", "primary", "surface", 4.9400),
        ("rats-light", "success", "background", 3.2957),
        ("rats-light", "success", "surface", 3.1500),
        ("rats-light", "warning", "background", 3.1858),
        ("rats-light", "warning", "surface", 3.0449),
        ("rats-light", "error", "background", 4.8294),
        ("rats-light", "error", "surface", 4.6158),
    ];

    for preset in crate::generated_theme_tokens::GENERATED_THEME_PRESETS {
        let hex_by_role = preset
            .colors
            .iter()
            .map(|color| (color.role, color.hex))
            .collect::<std::collections::BTreeMap<_, _>>();
        for (expected_preset, role, surface, expected_ratio) in expectations {
            if *expected_preset != preset.name {
                continue;
            }
            let ratio = contrast::contrast_ratio(
                contrast::parse_authored_hex(hex_by_role[role]).unwrap(),
                contrast::parse_authored_hex(hex_by_role[surface]).unwrap(),
            );
            // Keep the recorded compatibility table exact: an intentional
            // token change must update these values deliberately.
            assert!(
                ((ratio - expected_ratio).abs() < 5e-5),
                "{}/{} on {}: measured {ratio:.4}, recorded {expected_ratio}",
                preset.name,
                role,
                surface
            );
            let floor = if contrast::CONTRAST_TEXT_ROLES.contains(role) {
                contrast::TEXT_CONTRAST_FLOOR
            } else {
                contrast::NON_TEXT_CONTRAST_FLOOR
            };
            assert!(
                contrast::meets_floor(ratio, floor),
                "{}/{} on {} measured {ratio:.4} below floor {floor}",
                preset.name,
                role,
                surface
            );
        }
    }
}

#[test]
fn schema_valid_low_contrast_preset_fails_validation() {
    let presets = &[low_contrast_light_preset()];

    let outcome = validate_theme_presets(presets);

    assert!(
        !outcome.is_valid(),
        "a schema-valid preset with below-floor text and status contrast must fail validation"
    );
    let text_issue = outcome
        .issues
        .iter()
        .find(|issue| issue.subject == "low-contrast-light/text-muted-on-background")
        .expect("the muted-text contrast issue must be reported");
    assert_eq!(text_issue.code, ThemeIssueCode::InsufficientContrast);
    assert!(
        text_issue.message.contains("text-muted"),
        "diagnostic must name the foreground role: {}",
        text_issue.message
    );
    assert!(
        text_issue.message.contains("background"),
        "diagnostic must name the surface role: {}",
        text_issue.message
    );
    assert!(
        text_issue.message.contains("2.54"),
        "diagnostic must render the measured ratio: {}",
        text_issue.message
    );
    assert!(
        text_issue.message.contains("4.50"),
        "diagnostic must render the required floor: {}",
        text_issue.message
    );
    let status_issue = outcome
        .issues
        .iter()
        .find(|issue| issue.subject == "low-contrast-light/warning-on-surface")
        .expect("the status-indicator contrast issue must be reported");
    assert_eq!(status_issue.code, ThemeIssueCode::InsufficientContrast);
    assert!(
        status_issue.message.contains("3.00"),
        "status diagnostics must render the non-text floor: {}",
        status_issue.message
    );
}

#[test]
fn contrast_failure_gates_generated_artifact_acceptance() {
    let source = theme_source();
    let preset = low_contrast_light_preset();
    let artifacts = expected_theme_artifacts(&source, std::slice::from_ref(&preset));

    let outcome =
        validate_theme_artifact_freshness(&source, &artifacts, std::slice::from_ref(&preset));

    assert!(!outcome.is_valid());
    assert_issue(&outcome, ThemeIssueCode::InsufficientContrast);
    // The gate is read-only: the accepted CSS projection stays byte-identical
    // to the fixture the generator produced, and no artifact content changed.
    assert_eq!(artifacts[0].content, export_css(&preset).as_bytes());
    assert_eq!(preset.css, LOW_CONTRAST_LIGHT_CSS);
}

#[test]
fn built_in_presets_pass_contrast_and_artifact_freshness() {
    let source = theme_source();
    let artifacts = expected_theme_artifacts(
        &source,
        crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
    );

    let outcome = validate_theme_artifact_freshness(
        &source,
        &artifacts,
        crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
    );

    assert!(
        outcome.is_valid(),
        "current presets must pass contrast before their artifacts stay accepted: {:?}",
        outcome.issues
    );
}

#[test]
fn equal_background_and_surface_rgb_fails_validation() {
    let presets = &[crate::generated_theme_tokens::GeneratedThemePreset {
        name: "flat-surfaces",
        variant: "flat",
        colors: FLAT_SURFACE_COLORS,
        css: FLAT_SURFACE_CSS,
    }];

    let outcome = validate_theme_presets(presets);

    assert!(
        !outcome.is_valid(),
        "a preset whose background equals its surface must fail validation"
    );
}

const FLAT_SURFACE_COLORS: &[crate::generated_theme_tokens::GeneratedColorToken] = &[
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "primary",
        hex: "#2563eb",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "secondary",
        hex: "#0891b2",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "background",
        hex: "#ffffff",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "surface",
        hex: "#ffffff",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "text",
        hex: "#111827",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "text-muted",
        hex: "#6b7280",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "success",
        hex: "#16a34a",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "warning",
        hex: "#d97706",
    },
    crate::generated_theme_tokens::GeneratedColorToken {
        role: "error",
        hex: "#dc2626",
    },
];

const FLAT_SURFACE_CSS: &str = ":root[data-rats-theme=\"flat-surfaces\"] {\n  --rats-primary: #2563eb;\n  --rats-secondary: #0891b2;\n  --rats-background: #ffffff;\n  --rats-surface: #ffffff;\n  --rats-text: #111827;\n  --rats-text-muted: #6b7280;\n  --rats-success: #16a34a;\n  --rats-warning: #d97706;\n  --rats-error: #dc2626;\n}\n";

fn theme_source() -> ThemeTokenSource {
    ThemeTokenSource::new(
        "themes/rats-theme-tokens.ncl",
        theme_source_bytes(),
        SUPPORTED_THEME_GENERATOR,
    )
}

fn theme_source_bytes() -> Vec<u8> {
    include_bytes!("../../../themes/rats-theme-tokens.ncl").to_vec()
}

fn assert_issue(report: &ThemeValidationReport, code: ThemeIssueCode) {
    assert!(report.issues.iter().any(|issue| issue.code == code));
}
