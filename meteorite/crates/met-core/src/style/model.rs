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
        let p = &self.palette;
        let t = &self.tokens;
        let scheme = if self.name == "light" { "light" } else { "dark" };

        let mut css = format!(
            r#":root {{
  color-scheme: {scheme};
  --met-bg: {bg};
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
            scheme = scheme,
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
                ".met-{key} {{ --_c: var(--met-{key}); --_bg: color-mix(in srgb, var(--met-{key}) 15%, transparent); }}\n"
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

    use crate::Palette;