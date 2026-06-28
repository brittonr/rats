//! Theme switcher primitives for Meteorite apps.

use std::fmt;

use dioxus::prelude::*;
use met_core::{Palette, Theme};

pub const THEME_MODE_COUNT: usize = 3;
pub const THEME_SWITCHER_CLASS: &str = "met-theme-switcher";
pub const THEME_SWITCHER_TEST_ID: &str = "theme-switcher";
pub const THEME_BUTTON_CLASS: &str = "met-theme-button";
pub const THEME_BUTTON_ACTIVE_CLASS: &str = "met-theme-button met-theme-button-active";
pub const THEME_SWITCHER_CSS: &str = r#"
.met-theme-switcher {
    display: flex;
    gap: var(--met-space-xs);
}

.met-theme-button {
    padding: var(--met-space-xs) var(--met-space-sm);
    border: 1px solid var(--met-border);
    background: var(--met-bg);
    color: var(--met-fg);
    cursor: pointer;
}

.met-theme-button-active {
    background: var(--met-primary);
    color: var(--met-bg);
}
"#;

const LIGHT_CSS_VALUE: &str = "terminal";
const DARK_CSS_VALUE: &str = "dark-terminal";
const WARM_CSS_VALUE: &str = "amber";
const LIGHT_METEORITE_NAME: &str = "light";
const DARK_METEORITE_NAME: &str = "dark";
const WARM_METEORITE_NAME: &str = "warm";
const LIGHT_LABEL: &str = "LIGHT";
const DARK_LABEL: &str = "DARK";
const WARM_LABEL: &str = "WARM";
const WARM_BACKGROUND: &str = "#2a1700";
const WARM_FOREGROUND: &str = "#fff7ed";
const WARM_PRIMARY: &str = "#f59e0b";
const WARM_SECONDARY: &str = "#d97706";
const WARM_SUCCESS: &str = "#65a30d";
const WARM_WARNING: &str = "#facc15";
const WARM_DANGER: &str = "#dc2626";
const WARM_MUTED: &str = "#a16207";
const WARM_BORDER: &str = "#92400e";

const ALL_THEME_MODES: [ThemeMode; THEME_MODE_COUNT] = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Warm];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
    Warm,
}

impl ThemeMode {
    pub const fn css_value(self) -> &'static str {
        match self {
            Self::Light => LIGHT_CSS_VALUE,
            Self::Dark => DARK_CSS_VALUE,
            Self::Warm => WARM_CSS_VALUE,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => LIGHT_LABEL,
            Self::Dark => DARK_LABEL,
            Self::Warm => WARM_LABEL,
        }
    }

    pub const fn all() -> [Self; THEME_MODE_COUNT] {
        ALL_THEME_MODES
    }

    pub fn try_from_css_value(value: &str) -> Result<Self, ThemeModeParseError> {
        match value {
            LIGHT_CSS_VALUE => Ok(Self::Light),
            DARK_CSS_VALUE => Ok(Self::Dark),
            WARM_CSS_VALUE => Ok(Self::Warm),
            _ => Err(ThemeModeParseError::new(value)),
        }
    }

    pub fn from_css_value(value: &str) -> Self {
        Self::try_from_css_value(value).unwrap_or(Self::Light)
    }

    pub fn from_meteorite_theme_name(value: &str) -> Self {
        match value {
            LIGHT_METEORITE_NAME => Self::Light,
            DARK_METEORITE_NAME => Self::Dark,
            WARM_METEORITE_NAME => Self::Warm,
            _ => Self::Light,
        }
    }

    pub fn meteorite_theme(self) -> Theme {
        match self {
            Self::Light => Theme::light(),
            Self::Dark => Theme::dark(),
            Self::Warm => warm_theme(),
        }
    }
}

impl fmt::Display for ThemeMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.css_value())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeModeParseError {
    invalid_css_value: String,
}

impl ThemeModeParseError {
    fn new(value: &str) -> Self {
        Self {
            invalid_css_value: value.to_string(),
        }
    }

    pub fn invalid_css_value(&self) -> &str {
        &self.invalid_css_value
    }
}

impl fmt::Display for ThemeModeParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "unsupported theme mode css value: {}", self.invalid_css_value)
    }
}

impl std::error::Error for ThemeModeParseError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeButtonModel {
    pub theme: ThemeMode,
    pub label: &'static str,
    pub css_value: &'static str,
    pub class: &'static str,
    pub is_active: bool,
}

impl ThemeButtonModel {
    fn new(theme: ThemeMode, selected_theme: ThemeMode) -> Self {
        let is_active = theme == selected_theme;
        Self {
            theme,
            label: theme.label(),
            css_value: theme.css_value(),
            class: theme_button_class(is_active),
            is_active,
        }
    }
}

pub fn theme_button_models(selected_theme: ThemeMode) -> [ThemeButtonModel; THEME_MODE_COUNT] {
    [
        ThemeButtonModel::new(ThemeMode::Light, selected_theme),
        ThemeButtonModel::new(ThemeMode::Dark, selected_theme),
        ThemeButtonModel::new(ThemeMode::Warm, selected_theme),
    ]
}

#[derive(Props, Clone, PartialEq)]
pub struct ThemeSwitcherPrimitiveProps {
    #[props(default = ThemeMode::Light)]
    pub selected_theme: ThemeMode,
    #[props(default)]
    pub on_theme_change: Option<EventHandler<ThemeMode>>,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn ThemeSwitcherPrimitive(props: ThemeSwitcherPrimitiveProps) -> Element {
    let models = theme_button_models(props.selected_theme);
    let class = theme_switcher_class(&props.class);

    rsx! {
        div {
            class,
            "data-testid": THEME_SWITCHER_TEST_ID,
            for model in models {
                button {
                    class: model.class,
                    onclick: move |_| {
                        if let Some(handler) = &props.on_theme_change {
                            handler.call(model.theme);
                        }
                    },
                    "data-theme-value": model.css_value,
                    "aria-pressed": model.is_active.to_string(),
                    {model.label}
                }
            }
        }
    }
}

#[component]
pub fn ThemeSwitcher() -> Element {
    let mut selected_theme = use_signal(|| ThemeMode::Light);

    rsx! {
        ThemeSwitcherPrimitive {
            selected_theme: selected_theme(),
            on_theme_change: move |theme| selected_theme.set(theme),
        }
    }
}

fn theme_button_class(is_active: bool) -> &'static str {
    if is_active {
        THEME_BUTTON_ACTIVE_CLASS
    } else {
        THEME_BUTTON_CLASS
    }
}

fn theme_switcher_class(extra_class: &str) -> String {
    if extra_class.is_empty() {
        THEME_SWITCHER_CLASS.to_string()
    } else {
        format!("{THEME_SWITCHER_CLASS} {extra_class}")
    }
}

fn warm_theme() -> Theme {
    Theme::custom(
        WARM_METEORITE_NAME,
        Palette {
            bg: WARM_BACKGROUND.to_string(),
            fg: WARM_FOREGROUND.to_string(),
            primary: WARM_PRIMARY.to_string(),
            secondary: WARM_SECONDARY.to_string(),
            success: WARM_SUCCESS.to_string(),
            warning: WARM_WARNING.to_string(),
            danger: WARM_DANGER.to_string(),
            muted: WARM_MUTED.to_string(),
            border: WARM_BORDER.to_string(),
            extra: Default::default(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNKNOWN_THEME_CSS: &str = "unknown-theme";
    const EXTRA_CLASS: &str = "toolbar";

    #[test]
    fn theme_modes_preserve_labels_and_css_values() {
        let modes = ThemeMode::all();
        let [light, dark, warm] = modes;

        assert_eq!(modes.len(), THEME_MODE_COUNT);
        assert_eq!(light.label(), LIGHT_LABEL);
        assert_eq!(light.css_value(), LIGHT_CSS_VALUE);
        assert_eq!(dark.label(), DARK_LABEL);
        assert_eq!(dark.css_value(), DARK_CSS_VALUE);
        assert_eq!(warm.label(), WARM_LABEL);
        assert_eq!(warm.css_value(), WARM_CSS_VALUE);
    }

    #[test]
    fn button_models_mark_selected_theme_active() {
        let models = theme_button_models(ThemeMode::Dark);
        let [light, dark, warm] = models;

        assert_eq!(light.class, THEME_BUTTON_CLASS);
        assert!(!light.is_active);
        assert_eq!(dark.class, THEME_BUTTON_ACTIVE_CLASS);
        assert!(dark.is_active);
        assert_eq!(warm.class, THEME_BUTTON_CLASS);
        assert!(!warm.is_active);
    }

    #[test]
    fn parse_known_theme_mode_from_css_value() {
        let mode = ThemeMode::try_from_css_value(WARM_CSS_VALUE);

        assert_eq!(mode, Ok(ThemeMode::Warm));
    }

    #[test]
    fn meteorite_theme_names_map_to_theme_modes() {
        assert_eq!(ThemeMode::from_meteorite_theme_name(LIGHT_METEORITE_NAME), ThemeMode::Light);
        assert_eq!(ThemeMode::from_meteorite_theme_name(DARK_METEORITE_NAME), ThemeMode::Dark);
        assert_eq!(ThemeMode::from_meteorite_theme_name(WARM_METEORITE_NAME), ThemeMode::Warm);
    }

    #[test]
    fn unsupported_theme_mode_returns_structured_error() {
        let error = ThemeMode::try_from_css_value(UNKNOWN_THEME_CSS)
            .expect_err("unsupported theme mode should fail explicitly");

        assert_eq!(error.invalid_css_value(), UNKNOWN_THEME_CSS);
        assert!(error.to_string().contains(UNKNOWN_THEME_CSS));
    }

    #[test]
    fn compatibility_parser_falls_back_to_light() {
        let mode = ThemeMode::from_css_value(UNKNOWN_THEME_CSS);

        assert_eq!(mode, ThemeMode::Light);
    }

    #[test]
    fn warm_theme_maps_to_meteorite_theme() {
        let theme = ThemeMode::Warm.meteorite_theme();

        assert_eq!(theme.name, WARM_METEORITE_NAME);
        assert_eq!(theme.palette.primary, WARM_PRIMARY);
    }

    #[test]
    fn switcher_class_appends_extra_class() {
        let class = theme_switcher_class(EXTRA_CLASS);

        assert_eq!(class, "met-theme-switcher toolbar");
    }

    #[test]
    fn switcher_class_omits_empty_extra_class() {
        let class = theme_switcher_class("");

        assert_eq!(class, THEME_SWITCHER_CLASS);
    }
}
