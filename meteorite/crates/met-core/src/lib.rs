//! Core primitives, theming, and shared types for meteorite.

mod kind;
mod scale;
mod style;

pub mod size {
    pub use super::scale::Size;
}

pub mod theme {
    pub use super::style::Appearance;
    pub use super::style::Palette;
    pub use super::style::Theme;
    pub use super::style::ThemeBuilder;
    pub use super::style::ThemeProvider;
    pub use super::style::ThemeProviderProps;
    pub use super::style::ThemeScope;
    pub use super::style::ThemeScopeProps;
    pub use super::style::Tokens;
    pub use super::style::meteorite_stylesheet;
    pub use super::style::use_theme;
    pub use super::style::use_theme_signal;
}

pub mod engineering {
    pub use super::style::engineering::ENGINEERING_CSS;
    pub use super::style::engineering::ENGINEERING_SCOPE_CLASS;
    pub use super::style::engineering::EngineeringPalette;
    pub use super::style::engineering::EngineeringRecipes;
    pub use super::style::engineering::EngineeringRecipesProps;
    pub use super::style::engineering::engineering_appearance;
}

pub mod variant {
    pub use super::kind::Variant;
}

pub use kind::Variant;
pub use scale::Size;
pub use style::Appearance;
pub use style::ENGINEERING_CSS;
pub use style::ENGINEERING_SCOPE_CLASS;
pub use style::EngineeringPalette;
pub use style::EngineeringRecipes;
pub use style::EngineeringRecipesProps;
pub use style::Palette;
pub use style::Theme;
pub use style::ThemeProvider;
pub use style::ThemeScope;
pub use style::ThemeScopeProps;
pub use style::Tokens;
pub use style::use_theme;
pub use style::use_theme_signal;
