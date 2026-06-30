#[test]
fn dark_and_light_presets_differ() {
    let dark = met_core::Theme::dark();
    let light = met_core::Theme::light();
    assert_ne!(dark.palette.bg, light.palette.bg);
    assert_ne!(dark.palette.fg, light.palette.fg);
    assert_eq!(dark.name, "dark");
    assert_eq!(light.name, "light");
}

#[test]
fn to_css_vars_contains_all_builtin_vars() {
    let css = met_core::Theme::dark().to_css_vars();
    let expected = [
        "--met-bg",
        "--met-fg",
        "--met-primary",
        "--met-secondary",
        "--met-success",
        "--met-warning",
        "--met-danger",
        "--met-muted",
        "--met-border",
        "--met-radius-sm",
        "--met-radius-md",
        "--met-radius-lg",
        "--met-font-sm",
        "--met-font-md",
        "--met-font-lg",
        "--met-space-xs",
        "--met-space-sm",
        "--met-space-md",
        "--met-space-lg",
        "--met-space-xl",
    ];

    assert!(!css.is_empty());
    for var in expected {
        assert!(css.contains(var), "missing CSS var: {var}");
    }
}

#[test]
fn extra_palette_colors_emit_var_and_class() {
    let theme = met_core::Theme::builder("test")
        .extra_color("brand", "#ff6600")
        .extra_color("accent", "#9333ea")
        .build();
    let css = theme.to_css_vars();

    assert!(css.contains("--met-brand: #ff6600"), "missing --met-brand var");
    assert!(css.contains("--met-accent: #9333ea"), "missing --met-accent var");
    assert!(css.contains(".met-brand {"), "missing .met-brand class");
    assert!(css.contains(".met-accent {"), "missing .met-accent class");
    assert!(css.contains("var(--met-brand)"), "class should reference var");
}

#[test]
fn extra_tokens_emit_vars() {
    let theme = met_core::Theme::builder("test")
        .extra_token("shadow-lg", "0 8px 24px rgba(0,0,0,0.15)")
        .extra_token("transition", "0.2s ease")
        .build();
    let css = theme.to_css_vars();

    assert!(css.contains("--met-shadow-lg: 0 8px 24px rgba(0,0,0,0.15)"));
    assert!(css.contains("--met-transition: 0.2s ease"));
}

#[test]
fn builder_overrides_palette_and_tokens() {
    let inherited_palette = met_core::Palette::light();
    let inherited_tokens = met_core::Theme::dark().tokens;
    let mut palette = inherited_palette.clone();
    let mut tokens = inherited_tokens.clone();
    palette.primary = "#000000".into();
    tokens.radius_md = "99px".into();

    let theme = met_core::Theme::builder("custom").palette(palette).tokens(tokens).build();

    assert_eq!(theme.name, "custom");
    assert_eq!(theme.palette.primary, "#000000");
    assert_eq!(theme.palette.bg, inherited_palette.bg);
    assert_eq!(theme.tokens.radius_md, "99px");
    assert_eq!(theme.tokens.space_sm, inherited_tokens.space_sm);
}

#[test]
fn variant_class_names() {
    assert_eq!(met_core::Variant::Default.class(), "met-default");
    assert_eq!(met_core::Variant::Primary.class(), "met-primary");
    assert_eq!(met_core::Variant::Danger.class(), "met-danger");
    assert_eq!(met_core::Variant::Ghost.class(), "met-ghost");
    assert_eq!(met_core::Variant::Custom("brand".into()).class(), "met-brand");
    assert_eq!(met_core::Variant::Custom("x-y-z".into()).class(), "met-x-y-z");
}

#[test]
fn variant_color_resolves_builtin() {
    let theme = met_core::Theme::dark();
    assert_eq!(theme.variant_color(&met_core::Variant::Primary), &theme.palette.primary);
    assert_eq!(theme.variant_color(&met_core::Variant::Success), &theme.palette.success);
    assert_eq!(theme.variant_color(&met_core::Variant::Ghost), "transparent");
}

#[test]
fn variant_color_resolves_custom() {
    let theme = met_core::Theme::builder("test").extra_color("brand", "#ff6600").build();

    assert_eq!(theme.variant_color(&met_core::Variant::Custom("brand".into())), "#ff6600");
    assert_eq!(theme.variant_color(&met_core::Variant::Custom("nope".into())), &theme.palette.fg);
}

#[test]
fn css_output_is_deterministic() {
    let theme = met_core::Theme::builder("test")
        .extra_color("z-last", "#111")
        .extra_color("a-first", "#222")
        .extra_token("z-tok", "1")
        .extra_token("a-tok", "2")
        .build();

    let css1 = theme.to_css_vars();
    let css2 = theme.to_css_vars();
    let color_positions = (css1.find("--met-a-first"), css1.find("--met-z-last"));

    assert_eq!(css1, css2);
    assert!(
        matches!(color_positions, (Some(a_pos), Some(z_pos)) if a_pos < z_pos),
        "extra colors should be in alphabetical order"
    );
}

#[test]
fn default_config_is_dark() {
    let theme = met_core::Theme::dark();

    assert_eq!(theme.name, "dark");
}
