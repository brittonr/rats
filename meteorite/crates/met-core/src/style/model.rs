/// Appearance supplied independently of the theme display name.
///
/// [`FromTheme`](Appearance::FromTheme) preserves the historical behavior:
/// a theme named `light` is light, every other name (including unknown custom
/// names) is dark. Applications that rename themes can select an explicit
/// appearance, or [`Inherit`](Appearance::Inherit) to leave `color-scheme`
/// untouched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Appearance {
    /// Derive the scheme from the built-in theme name (legacy behavior).
    #[default]
    FromTheme,
    /// Emit `color-scheme: light`.
    Light,
    /// Emit `color-scheme: dark`.
    Dark,
    /// Emit no `color-scheme` declaration; the host keeps its own value.
    Inherit,
}

impl Appearance {
    /// CSS `color-scheme` value for this appearance, if one is emitted.
    pub fn css_scheme(self, theme_name: &str) -> Option<&'static str> {
        match self {
            Self::FromTheme if theme_name == "light" => Some("light"),
            Self::FromTheme => Some("dark"),
            Self::Light => Some("light"),
            Self::Dark => Some("dark"),
            Self::Inherit => None,
        }
    }
}

/// Theme configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub palette: super::Palette,
    pub tokens: super::Tokens,
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            name: "dark".into(),
            palette: super::Palette::dark(),
            tokens: super::Tokens::default(),
        }
    }

    pub fn light() -> Self {
        Self {
            name: "light".into(),
            palette: super::Palette::light(),
            tokens: super::Tokens::default(),
        }
    }

    /// Build a custom theme from a palette, using default tokens.
    pub fn custom(name: impl Into<String>, palette: super::Palette) -> Self {
        Self {
            name: name.into(),
            palette,
            tokens: super::Tokens::default(),
        }
    }

    /// Start a builder for a custom theme.
    pub fn builder(name: impl Into<String>) -> ThemeBuilder {
        ThemeBuilder {
            name: name.into(),
            palette: super::Palette::dark(),
            tokens: super::Tokens::default(),
        }
    }

    /// Emit CSS custom properties for this theme.
    pub fn to_css_vars(&self) -> String {
        self.to_css_vars_with(":root", Appearance::FromTheme)
    }

    /// Emit CSS custom properties scoped to `scope`, using the theme name for
    /// appearance (legacy behavior for custom names is dark).
    ///
    /// `scope` is an application-owned selector, not untrusted user CSS.
    pub fn to_css_vars_scoped(&self, scope: &str) -> String {
        self.to_css_vars_with(scope, Appearance::FromTheme)
    }

    /// Emit CSS custom properties scoped to `scope` with an explicit
    /// appearance. Extra-color variant rules are scoped beneath `scope` so two
    /// themed subtrees cannot overwrite each other's variants.
    pub fn to_css_vars_with(&self, scope: &str, appearance: Appearance) -> String {
        let scope = if scope.trim().is_empty() { ":root" } else { scope };
        let p = &self.palette;
        let t = &self.tokens;
        let scheme = appearance.css_scheme(&self.name);

        let mut css = format!(
            r#"{scope} {{
{scheme_decl}  --met-bg: {bg};
  --met-fg: {fg};
  --met-primary: {primary};
  --met-secondary: {secondary};
  --met-success: {success};
  --met-warning: {warning};
  --met-danger: {danger};
  --met-muted: {muted};
  --met-border: {border};
  --met-radius-sm: {r_sm};
  --met-radius-md: {r_md};
  --met-radius-lg: {r_lg};
  --met-font-sm: {f_sm};
  --met-font-md: {f_md};
  --met-font-lg: {f_lg};
  --met-space-xs: {s_xs};
  --met-space-sm: {s_sm};
  --met-space-md: {s_md};
  --met-space-lg: {s_lg};
  --met-space-xl: {s_xl};"#,
            bg = p.bg,
            fg = p.fg,
            primary = p.primary,
            secondary = p.secondary,
            success = p.success,
            warning = p.warning,
            danger = p.danger,
            muted = p.muted,
            border = p.border,
            r_sm = t.radius_sm,
            r_md = t.radius_md,
            r_lg = t.radius_lg,
            f_sm = t.font_sm,
            f_md = t.font_md,
            f_lg = t.font_lg,
            s_xs = t.space_xs,
            s_sm = t.space_sm,
            s_md = t.space_md,
            s_lg = t.space_lg,
            s_xl = t.space_xl,
            scope = scope,
            scheme_decl = scheme.map(|scheme| format!("  color-scheme: {scheme};\n")).unwrap_or_default(),
        );

        for (key, val) in &p.extra {
            css.push_str(&format!("\n  --met-{key}: {val};"));
        }
        for (key, val) in &t.extra {
            css.push_str(&format!("\n  --met-{key}: {val};"));
        }
        css.push_str("\n}\n");

        for key in p.extra.keys() {
            css.push_str(&format!(
                "{scope} .met-{key} {{ --_c: var(--met-{key}); --_bg: color-mix(in srgb, var(--met-{key}) 15%, transparent); }}\n"
            ));
        }

        css
    }

    /// Resolve a Variant to its palette color string.
    pub fn variant_color(&self, variant: &crate::Variant) -> &str {
        match variant {
            crate::Variant::Default => &self.palette.fg,
            crate::Variant::Primary => &self.palette.primary,
            crate::Variant::Secondary => &self.palette.secondary,
            crate::Variant::Success => &self.palette.success,
            crate::Variant::Warning => &self.palette.warning,
            crate::Variant::Danger => &self.palette.danger,
            crate::Variant::Ghost => "transparent",
            crate::Variant::Custom(name) => {
                self.palette.extra.get(name.as_str()).map_or(self.palette.fg.as_str(), String::as_str)
            }
        }
    }
}

/// Fluent builder for constructing a [`Theme`].
pub struct ThemeBuilder {
    name: String,
    palette: super::Palette,
    tokens: super::Tokens,
}

impl ThemeBuilder {
    /// Set the full palette.
    pub fn palette(mut self, palette: super::Palette) -> Self {
        self.palette = palette;
        self
    }

    /// Set the full token set.
    pub fn tokens(mut self, tokens: super::Tokens) -> Self {
        self.tokens = tokens;
        self
    }

    /// Add a custom color. Generates `--met-{name}` and `.met-{name}` class.
    pub fn extra_color(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.palette.extra.insert(name.into(), value.into());
        self
    }

    /// Add a custom token. Generates `--met-{name}`.
    pub fn extra_token(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.tokens.extra.insert(name.into(), value.into());
        self
    }

    pub fn build(self) -> Theme {
        Theme {
            name: self.name,
            palette: self.palette,
            tokens: self.tokens,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Palette;

    #[test]
    fn legacy_css_vars_stay_at_root() {
        let css = Theme::dark().to_css_vars();

        assert!(css.starts_with(":root {"));
        assert!(css.contains("color-scheme: dark;"));
    }

    #[test]
    fn scoped_css_vars_do_not_write_root() {
        let theme = Theme::builder("consumer")
            .extra_color("accent", "#ff8800")
            .build();
        let css = theme.to_css_vars_scoped("#app");

        assert!(css.starts_with("#app {"));
        assert!(!css.contains(":root"));
        assert!(css.contains("#app .met-accent"), "variant rule escaped the scope: {css}");
    }

    #[test]
    fn explicit_appearance_is_independent_of_the_theme_name() {
        let renamed = Theme::custom("kiln-ink", Palette::light());
        let light = renamed.to_css_vars_with(".pane", Appearance::Light);
        let inherited = renamed.to_css_vars_with(".pane", Appearance::Inherit);

        assert!(light.contains("color-scheme: light;"));
        assert!(!inherited.contains("color-scheme"));
        assert_eq!(Appearance::FromTheme.css_scheme("kiln-ink"), Some("dark"));
    }

    #[test]
    fn empty_scope_falls_back_to_root() {
        let css = Theme::dark().to_css_vars_with("  ", Appearance::Dark);

        assert!(css.starts_with(":root {"));
    }
}
