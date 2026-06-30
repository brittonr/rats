/// Color palette for a theme.
///
/// The built-in fields cover the standard UI variants. Add arbitrary colors via
/// [`extra`](Palette::extra); each entry becomes a `--met-{key}` CSS variable
/// and can be referenced with [`Variant::Custom`](crate::Variant::Custom).
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    pub bg: String,
    pub fg: String,
    pub primary: String,
    pub secondary: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
    pub muted: String,
    pub border: String,
    /// Arbitrary extra colors. Each key `k` emits `--met-{k}` and generates a
    /// `.met-{k}` variant class in the CSS output.
    pub extra: std::collections::BTreeMap<String, String>,
}

impl Palette {
    /// Dark palette defaults.
    pub fn dark() -> Self {
        Self {
            bg: "#0a0a0a".into(),
            fg: "#fafafa".into(),
            primary: "#3b82f6".into(),
            secondary: "#6366f1".into(),
            success: "#22c55e".into(),
            warning: "#eab308".into(),
            danger: "#ef4444".into(),
            muted: "#71717a".into(),
            border: "#27272a".into(),
            extra: std::collections::BTreeMap::new(),
        }
    }

    /// Light palette defaults.
    pub fn light() -> Self {
        Self {
            bg: "#ffffff".into(),
            fg: "#09090b".into(),
            primary: "#2563eb".into(),
            secondary: "#4f46e5".into(),
            success: "#16a34a".into(),
            warning: "#ca8a04".into(),
            danger: "#dc2626".into(),
            muted: "#a1a1aa".into(),
            border: "#e4e4e7".into(),
            extra: std::collections::BTreeMap::new(),
        }
    }
}

/// Design tokens for spacing, radius, and typography.
///
/// Add arbitrary tokens via [`extra`](Tokens::extra); each entry becomes a
/// `--met-{key}` CSS variable.
#[derive(Debug, Clone, PartialEq)]
pub struct Tokens {
    pub radius_sm: String,
    pub radius_md: String,
    pub radius_lg: String,
    pub font_sm: String,
    pub font_md: String,
    pub font_lg: String,
    pub space_xs: String,
    pub space_sm: String,
    pub space_md: String,
    pub space_lg: String,
    pub space_xl: String,
    /// Arbitrary extra tokens. Each key `k` emits `--met-{k}`.
    pub extra: std::collections::BTreeMap<String, String>,
}

impl Default for Tokens {
    fn default() -> Self {
        Self {
            radius_sm: "4px".into(),
            radius_md: "6px".into(),
            radius_lg: "12px".into(),
            font_sm: "0.875rem".into(),
            font_md: "1rem".into(),
            font_lg: "1.25rem".into(),
            space_xs: "4px".into(),
            space_sm: "8px".into(),
            space_md: "16px".into(),
            space_lg: "24px".into(),
            space_xl: "32px".into(),
            extra: std::collections::BTreeMap::new(),
        }
    }
}
