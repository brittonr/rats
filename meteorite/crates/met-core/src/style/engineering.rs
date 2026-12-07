//! Opt-in engineering visual recipes extracted from Kiln's identity.
//!
//! The recipes are class-scoped (`met-engineering`) and emitted only when a
//! consumer mounts [`EngineeringRecipes`]. Role colors come from
//! [`EngineeringPalette`], where brand, action and status roles vary
//! independently. Applications add the `met-engineering` class to their own
//! root; the component never inserts a layout wrapper.

use dioxus::prelude::*;

use super::Appearance;
use super::Palette;
use super::Theme;

/// The optional engineering stylesheet, for external delivery.
pub const ENGINEERING_CSS: &str = include_str!("../../assets/meteorite/engineering.css");

/// The class that opts a subtree into the engineering recipes.
pub const ENGINEERING_SCOPE_CLASS: &str = "met-engineering";

/// Independent brand, action and status roles for the engineering recipes.
///
/// The roles are literal values; the application owns which one means what.
/// Changing `brand` does not change `action`, success, warning or danger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineeringPalette {
    pub ink: String,
    pub paper: String,
    pub surface: String,
    pub brand: String,
    pub action: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
    pub muted: String,
    pub border: String,
    pub font_family: String,
}

impl EngineeringPalette {
    pub fn light() -> Self {
        Self {
            ink: "#09090b".into(),
            paper: "#f5f5f0".into(),
            surface: "#ffffff".into(),
            brand: "#1d4ed8".into(),
            action: "#111827".into(),
            success: "#15803d".into(),
            warning: "#a16207".into(),
            danger: "#b91c1c".into(),
            muted: "#6b7280".into(),
            border: "#d4d4d8".into(),
            font_family: "\"Geist\", \"Inter\", ui-sans-serif, system-ui, sans-serif".into(),
        }
    }

    pub fn dark() -> Self {
        Self {
            ink: "#fafafa".into(),
            paper: "#09090b".into(),
            surface: "#111113".into(),
            brand: "#60a5fa".into(),
            action: "#e4e4e7".into(),
            success: "#4ade80".into(),
            warning: "#facc15".into(),
            danger: "#f87171".into(),
            muted: "#a1a1aa".into(),
            border: "#27272a".into(),
            font_family: "\"Geist\", \"Inter\", ui-sans-serif, system-ui, sans-serif".into(),
        }
    }

    /// Build a Meteorite theme exposing the engineering roles as extra tokens.
    ///
    /// The theme name is a display label only. Pass the chosen
    /// [`Appearance`] to `ThemeProvider` separately so renaming the theme
    /// cannot change `color-scheme`.
    pub fn theme(&self, name: impl Into<String>) -> Theme {
        let mut palette = Palette {
            bg: self.paper.clone(),
            fg: self.ink.clone(),
            primary: self.action.clone(),
            secondary: self.brand.clone(),
            success: self.success.clone(),
            warning: self.warning.clone(),
            danger: self.danger.clone(),
            muted: self.muted.clone(),
            border: self.border.clone(),
            extra: Default::default(),
        };
        palette.extra.insert("eng-ink".into(), self.ink.clone());
        palette.extra.insert("eng-paper".into(), self.paper.clone());
        palette.extra.insert("eng-surface".into(), self.surface.clone());
        palette.extra.insert("eng-brand".into(), self.brand.clone());
        palette.extra.insert("eng-action".into(), self.action.clone());
        palette.extra.insert("eng-success".into(), self.success.clone());
        palette.extra.insert("eng-warning".into(), self.warning.clone());
        palette.extra.insert("eng-danger".into(), self.danger.clone());
        palette.extra.insert("eng-muted".into(), self.muted.clone());
        palette.extra.insert("eng-border".into(), self.border.clone());
        palette.extra.insert("eng-font-family".into(), self.font_family.clone());

        let mut theme = Theme::custom(name, palette);
        theme.tokens.extra.insert("eng-font-family".into(), self.font_family.clone());
        theme
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct EngineeringRecipesProps {
    /// Emit the engineering stylesheet. Enabled by default; set to `false`
    /// when the application serves `ENGINEERING_CSS` externally.
    #[props(default = true)]
    pub emit_stylesheet: bool,
    /// Extra class placed on the hidden style marker, not on the children.
    #[props(default)]
    pub class: String,
    pub children: Element,
}

/// Emits the optional engineering recipes without wrapping or restyling the
/// caller's tree. The caller must opt a subtree in with
/// [`ENGINEERING_SCOPE_CLASS`].
#[component]
pub fn EngineeringRecipes(props: EngineeringRecipesProps) -> Element {
    rsx! {
        if props.emit_stylesheet {
            style {
                class: "{ENGINEERING_SCOPE_CLASS}-stylesheet {props.class}",
                "data-met-engineering": "true",
                "{ENGINEERING_CSS}"
            }
        }
        {props.children}
    }
}

/// Appearance role exported for consumers that build an engineering theme.
pub fn engineering_appearance(dark: bool) -> Appearance {
    if dark { Appearance::Dark } else { Appearance::Light }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_and_action_roles_are_independent() {
        let palette = EngineeringPalette::light();
        let theme = palette.theme("consumer-identity");

        assert_eq!(theme.palette.primary, palette.action);
        assert_eq!(theme.palette.secondary, palette.brand);
        assert_ne!(theme.palette.primary, theme.palette.secondary);

        let mut changed = palette.clone();
        changed.brand = "#ff00aa".into();
        let changed_theme = changed.theme("consumer-identity");
        assert_eq!(changed_theme.palette.primary, palette.action);
        assert_eq!(changed_theme.palette.extra.get("eng-brand"), Some(&"#ff00aa".to_string()));
    }

    #[test]
    fn engineering_theme_emits_its_roles_as_extra_variables() {
        let css = EngineeringPalette::dark().theme("renamed").to_css_vars_with(".app", Appearance::Dark);

        for role in ["eng-brand", "eng-action", "eng-success", "eng-warning", "eng-danger"] {
            assert!(css.contains(&format!("--met-{role}:")), "missing {role}: {css}");
        }
    }

    #[test]
    fn recipes_are_scoped_and_keep_square_geometry() {
        assert!(!ENGINEERING_CSS.contains(":root"));
        assert!(ENGINEERING_CSS.contains(".met-engineering .met-button"));
        assert!(ENGINEERING_CSS.contains("--met-radius-md: 0"));
        assert!(ENGINEERING_CSS.contains("box-shadow: var(--met-eng-shadow-hard)"));
        assert!(ENGINEERING_CSS.contains("prefers-reduced-motion"));
        assert!(ENGINEERING_CSS.contains("forced-colors"));
    }
}
