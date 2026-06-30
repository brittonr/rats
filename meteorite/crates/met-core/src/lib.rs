//! Core primitives, theming, and shared types for meteorite.

mod kind;
mod scale;
mod style;

pub mod size {
    pub use super::scale::Size;
}

pub mod theme {
    pub use super::style::Palette;
    pub use super::style::Theme;
    pub use super::style::ThemeBuilder;
    pub use super::style::ThemeProvider;
    pub use super::style::ThemeProviderProps;
    pub use super::style::Tokens;
    pub use super::style::use_theme;
    pub use super::style::use_theme_signal;
}

pub mod variant {
    pub use super::kind::Variant;
}

pub use kind::Variant;
pub use scale::Size;
pub use style::Palette;
pub use style::Theme;
pub use style::ThemeProvider;
pub use style::Tokens;
pub use style::use_theme;
pub use style::use_theme_signal;
