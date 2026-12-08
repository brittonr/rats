//! Mounted-browser fixture for theme context, scoped variables, external
//! stylesheet policy and the standard provider.
//!
//! The host roots carry authored `color-scheme`, typography, custom properties
//! and geometry before any provider mounts. The context-only provider must not
//! emit style nodes, variables or a layout wrapper; [`ThemeScope`] variables and
//! variant rules must stay on their selector; and two independently themed
//! instances must not overwrite each other or the host root.

use dioxus::prelude::*;
use met_core::Appearance;
use met_core::Palette;
use met_core::Theme;
use met_core::ThemeProvider;
use met_core::ThemeScope;
use met_core::theme::meteorite_stylesheet;
use met_core::use_theme;
use met_core::use_theme_signal;

const FIXTURE_ID: &str = "mounted-theme-scope.meteorite.v1";
const HOST_STYLE: &str = "color-scheme: dark; font-family: monospace; --host-accent: rgb(1, 2, 3); width: 640px; max-width: 100%; min-height: 180px; padding: 8px; border: 1px solid rgb(10, 20, 30);";

/// Mounts the theme context and scope fixture used by Chromium evidence.
#[component]
pub fn BrowserMountedThemeScopeFixture() -> Element {
    let mut context_theme = use_signal(|| Theme::dark());
    let mut context_mounted = use_signal(|| true);
    let mut context_updates = use_signal(|| 0_u32);
    let mut scope_a_alt = use_signal(|| false);
    let mut scope_b_alt = use_signal(|| false);
    let mut external_theme = use_signal(|| external_theme_value(false));
    let standard = standard_theme();
    let scope_a = if scope_a_alt() {
        scope_a_theme(true)
    } else {
        scope_a_theme(false)
    };
    let scope_b = if scope_b_alt() {
        scope_b_theme(true)
    } else {
        scope_b_theme(false)
    };
    let portal = portal_theme();

    rsx! {
        section {
            id: "mounted-theme-scope-runtime-fixture",
            "data-mounted-theme-scope-fixture": FIXTURE_ID,
            "data-mounted-theme-scope-ready": "true",
            "data-context-theme": context_theme.read().name.clone(),
            "data-context-mounted": if context_mounted() { "true" } else { "false" },
            "data-context-updates": "{context_updates}",
            "data-scope-a-theme": scope_a.name.clone(),
            "data-scope-b-theme": scope_b.name.clone(),
            "data-external-theme": external_theme.read().name.clone(),
            "data-standard-theme": standard.name.clone(),
            "data-portal-theme": portal.name.clone(),

            h2 { "Mounted theme scope" }

            div { id: "mounted-theme-standard-root", "data-theme-standard-root": "true",
                ThemeProvider {
                    theme: standard.clone(),
                    appearance: Appearance::FromTheme,
                    span { "data-standard-child": "true", "standard provider child" }
                    button { r#type: "button", class: "met-btn", "data-standard-button": "true", "standard button" }
                }
            }

            div { id: "mounted-theme-host-baseline", "data-theme-host-baseline": "true", style: "{HOST_STYLE}",
                span { "data-host-child": "context", "host context child" }
                div { style: "width: 320px; max-width: 100%;",
                    span { "data-host-child": "scope-a", "host scope a child" }
                }
                div { style: "width: 320px; max-width: 100%;",
                    span { "data-host-child": "scope-b", "host scope b child" }
                }
            }

            div { id: "mounted-theme-host-root", "data-theme-host-root": "true", style: "{HOST_STYLE}",
                if context_mounted() {
                    ThemeProvider {
                        theme: context_theme(),
                        emit_variables: false,
                        emit_stylesheet: false,
                        appearance: Appearance::Inherit,
                        ThemeObserver { slot: "host".to_string() }
                    }
                }
                div { class: "mounted-theme-scope-a", style: "width: 320px; max-width: 100%;",
                    ThemeScope {
                        theme: scope_a.clone(),
                        selector: ".mounted-theme-scope-a".to_string(),
                        appearance: Appearance::Inherit,
                        span { "data-host-child": "scope-a", "scoped a child" }
                        span { class: "met-accent-a", "data-scope-a-variant": "true", "scope a variant" }
                        span { class: "met-accent-b", "data-scope-a-cross": "true", "scope a cross variant" }
                    }
                }
                div { class: "mounted-theme-scope-b", style: "width: 320px; max-width: 100%;",
                    ThemeScope {
                        theme: scope_b.clone(),
                        selector: ".mounted-theme-scope-b".to_string(),
                        appearance: Appearance::Inherit,
                        span { "data-host-child": "scope-b", "scoped b child" }
                        span { class: "met-accent-b", "data-scope-b-variant": "true", "scope b variant" }
                        span { class: "met-accent-a", "data-scope-b-cross": "true", "scope b cross variant" }
                    }
                }
            }

            div { id: "mounted-theme-external-root", "data-theme-external-root": "true",
                style { "data-external-stylesheet": "true", "{meteorite_stylesheet()}" }
                ThemeProvider {
                    theme: external_theme(),
                    emit_variables: false,
                    emit_stylesheet: false,
                    appearance: Appearance::Inherit,
                    ThemeObserver { slot: "external".to_string() }
                }
                button { r#type: "button", class: "met-btn", "data-external-button": "true", "external button" }
            }

            div { id: "mounted-theme-portal", class: "mounted-theme-portal", "data-theme-portal-root": "true",
                ThemeScope {
                    theme: portal.clone(),
                    selector: ".mounted-theme-portal".to_string(),
                    appearance: Appearance::Inherit,
                    span { "data-portal-child": "true", "portaled child" }
                }
            }

            div { id: "mounted-theme-controls", role: "group", "aria-label": "Mounted theme fixtures",
                button {
                    id: "mounted-theme-update-context",
                    r#type: "button",
                    onclick: move |_| {
                        let next = next_theme(&context_theme.read());
                        context_theme.set(next);
                        context_updates += 1;
                    },
                    "Update context theme"
                }
                button {
                    id: "mounted-theme-toggle-context",
                    r#type: "button",
                    onclick: move |_| context_mounted.toggle(),
                    "Toggle context provider"
                }
                button {
                    id: "mounted-theme-update-a",
                    r#type: "button",
                    onclick: move |_| scope_a_alt.toggle(),
                    "Toggle scope A theme"
                }
                button {
                    id: "mounted-theme-update-b",
                    r#type: "button",
                    onclick: move |_| scope_b_alt.toggle(),
                    "Toggle scope B theme"
                }
                button {
                    id: "mounted-theme-update-external",
                    r#type: "button",
                    onclick: move |_| {
                        let next = external_theme_value(external_alt(&external_theme.read()));
                        external_theme.set(next);
                    },
                    "Update external theme"
                }
                button {
                    id: "mounted-theme-reset",
                    r#type: "button",
                    onclick: move |_| {
                        context_theme.set(Theme::dark());
                        context_mounted.set(true);
                        context_updates.set(0);
                        scope_a_alt.set(false);
                        scope_b_alt.set(false);
                        external_theme.set(external_theme_value(false));
                    },
                    "Reset themes"
                }
            }
        }
    }
}

#[component]
fn ThemeObserver(slot: String) -> Element {
    let theme = use_theme();
    let signal = use_theme_signal();
    let mut effect_runs = use_signal(|| 0_u32);
    use_effect(move || {
        let _ = signal.read();
        effect_runs += 1;
    });
    rsx! {
        span {
            "data-theme-observer": "{slot}",
            "data-host-child": "{slot}",
            "data-observed-theme": "{theme.name}",
            "data-effect-runs": "{effect_runs}",
            "context observer"
        }
    }
}

fn next_theme(current: &Theme) -> Theme {
    if current.name == "mounted-context-light" {
        Theme::dark()
    } else {
        Theme::custom("mounted-context-light", Palette::light())
    }
}

fn scope_a_theme(alt: bool) -> Theme {
    let mut palette = if alt { Palette::dark() } else { Palette::light() };
    if alt {
        palette.bg = "#101020".to_string();
        palette.fg = "#e8e8f0".to_string();
    }
    palette.extra.insert("accent-a".to_string(), "#ff0001".to_string());
    palette.extra.insert("shared-a".to_string(), "#00ff01".to_string());
    Theme::custom(if alt { "scope-a-dark" } else { "scope-a-light" }, palette)
}

fn scope_b_theme(alt: bool) -> Theme {
    let mut palette = if alt { Palette::light() } else { Palette::dark() };
    if alt {
        palette.bg = "#f0f0f0".to_string();
        palette.fg = "#101010".to_string();
    }
    palette.extra.insert("accent-b".to_string(), "#0000ff".to_string());
    Theme::custom(if alt { "scope-b-light" } else { "scope-b-dark" }, palette)
}

fn standard_theme() -> Theme {
    Theme::custom("mounted-standard", Palette::dark())
}

fn portal_theme() -> Theme {
    Theme::custom("mounted-portal", Palette::light())
}

fn external_theme_value(alt: bool) -> Theme {
    Theme::custom(
        if alt {
            "mounted-external-light"
        } else {
            "mounted-external-dark"
        },
        if alt { Palette::light() } else { Palette::dark() },
    )
}

fn external_alt(theme: &Theme) -> bool {
    theme.name == "mounted-external-dark"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_themes_are_independent_and_distinct() {
        let a = scope_a_theme(false);
        let b = scope_b_theme(false);
        assert_ne!(a.name, b.name);
        assert_ne!(a.palette.bg, b.palette.bg);
        assert!(a.palette.extra.contains_key("accent-a"));
        assert!(!a.palette.extra.contains_key("accent-b"));
        assert!(b.palette.extra.contains_key("accent-b"));
        assert!(!b.palette.extra.contains_key("accent-a"));
        assert_eq!(next_theme(&Theme::dark()).name, "mounted-context-light");
        assert_eq!(next_theme(&Theme::custom("mounted-context-light", Palette::light())).name, "dark");
        assert_eq!(external_theme_value(true).name, "mounted-external-light");
        assert_eq!(external_theme_value(false).name, "mounted-external-dark");
        assert!(!HOST_STYLE.contains("!important"));
    }

    #[test]
    fn scoped_variant_rules_target_only_their_own_selector() {
        let a = scope_a_theme(false).to_css_vars_with(".mounted-theme-scope-a", Appearance::Inherit);
        let b = scope_b_theme(false).to_css_vars_with(".mounted-theme-scope-b", Appearance::Inherit);
        assert!(a.contains(".mounted-theme-scope-a .met-accent-a"));
        assert!(!a.contains(".mounted-theme-scope-a .met-accent-b"));
        assert!(b.contains(".mounted-theme-scope-b .met-accent-b"));
        assert!(!b.contains(".mounted-theme-scope-b .met-accent-a"));
        assert!(!a.contains(":root"));
        assert!(!b.contains(":root"));
        assert!(!a.contains("!important"));
    }
}
