use dioxus::prelude::ReadableExt;
use dioxus::prelude::WritableExt;

mod dioxus_core {
    pub use dioxus::dioxus_core::*;
}

mod dioxus_elements {
    pub use dioxus::prelude::dioxus_elements::*;
}

mod dioxus_signals {
    pub use dioxus::prelude::dioxus_signals::*;
}

/// Bundled component stylesheet.
const METEORITE_CSS: &str = concat!(
    include_str!("../../assets/meteorite/core.css"),
    "\n",
    include_str!("../../assets/meteorite/primitives.css"),
    "\n",
    include_str!("../../assets/meteorite/layout.css"),
    "\n",
    include_str!("../../assets/meteorite/date_markdown.css"),
    "\n",
    include_str!("../../assets/meteorite/animations.css"),
    "\n",
    include_str!("../../assets/meteorite/rich_components.css"),
);

/// The bundled Meteorite component stylesheet, for applications that serve it
/// externally instead of letting [`ThemeProvider`] inject it.
pub fn meteorite_stylesheet() -> &'static str {
    METEORITE_CSS
}

/// Read the current theme from context.
pub fn use_theme() -> super::Theme {
    dioxus::prelude::use_context::<dioxus::prelude::Signal<super::Theme>>().read().clone()
}

/// Read the theme signal directly.
pub fn use_theme_signal() -> dioxus::prelude::Signal<super::Theme> {
    dioxus::prelude::use_context::<dioxus::prelude::Signal<super::Theme>>()
}

#[cfg(test)]
mod target_size_tests {
    use super::METEORITE_CSS;

    const TARGET_FLOOR: &str = "var(--rats-density-comfortable-target, 24px)";

    /// Every pointer-operable Meteorite control, named by the selector whose
    /// rendered box is the interaction target. Icon-only buttons reuse
    /// `.met-btn`, so they inherit the same floor.
    const TARGET_SIZE_CONTROLS: &[(&str, &str)] = &[
        (".met-btn", "button and icon button"),
        (".met-alert-dismiss", "alert dismiss icon button"),
        (".met-input", "text input"),
        (".met-native-select", "native select"),
        (".met-form-checkbox", "form checkbox label"),
        (".met-checkbox", "checkbox label"),
        (".met-switch", "switch label"),
        (".met-slider", "slider"),
        (".met-accordion-trigger", "accordion trigger"),
        (".met-radio-label", "radio option label"),
        (".met-tab", "simple tab"),
        (".met-theme-button", "theme switcher button"),
        (".met-shortcuts-close", "shortcuts close button"),
        (".met-modal-close", "modal close button"),
        (".met-select [data-component=\"select-trigger\"]", "select trigger"),
        (".met-select [data-component=\"select-option\"]", "select option"),
        (".met-tabs [data-component=\"tab-trigger\"]", "primitive tab trigger"),
        (".met-datepicker-nav", "date picker navigation button"),
        (".met-datepicker-day", "date picker day"),
        (".met-time-input-field", "time input field"),
        (".met-tree-toggle", "tree expand/collapse toggle"),
        (".met-table-th-sortable", "sortable table header"),
        (".met-context-menu [data-component=\"context-menu-item\"]", "context menu item"),
        (".met-command-palette-item", "command palette row"),
        (".met-knowledge-graph-node", "knowledge graph node"),
    ];

    /// Pointer selectors whose 24px floor belongs to a child or to the row
    /// content the selector wraps. Every other `cursor: pointer` selector must
    /// appear in [`TARGET_SIZE_CONTROLS`] and carry the floor itself.
    const POINTER_SELECTOR_EXCEPTIONS: &[(&str, &str)] = &[
        (
            ".met-tree-row",
            "row container; the toggle child carries the floor and sets the row's minimum height",
        ),
        (
            ".met-card-hoverable",
            "whole-card surface; card content is larger than the floor by construction",
        ),
        (
            ".met-code-line-number",
            "gutter button inside an editor row; the row owns the line height",
        ),
    ];

    fn rule_body(css: &str, selector: &str) -> String {
        for block in css.split('}') {
            let Some((head, body)) = block.split_once('{') else {
                continue;
            };
            let selector_line = head.lines().last().unwrap_or(head);
            if selector_line
                .split(',')
                .any(|candidate| candidate.trim() == selector)
            {
                return body.to_string();
            }
        }
        panic!("missing rule for selector {selector}");
    }

    fn cursor_pointer_selectors(css: &str) -> Vec<String> {
        let mut selectors = Vec::new();
        for block in css.split('}') {
            let Some((head, body)) = block.split_once('{') else {
                continue;
            };
            if !body.contains("cursor: pointer") {
                continue;
            }
            let selector_line = head.lines().last().unwrap_or(head);
            for candidate in selector_line.split(',') {
                let candidate = candidate.trim();
                if !candidate.is_empty() {
                    selectors.push(candidate.to_string());
                }
            }
        }
        selectors
    }

    #[test]
    fn button_targets_use_the_checked_density_floor() {
        let rule = rule_body(METEORITE_CSS, ".met-btn");
        assert!(rule.contains(&format!("min-block-size: {TARGET_FLOOR}")), "{rule}");
        assert!(rule.contains(&format!("min-inline-size: {TARGET_FLOOR}")), "{rule}");
    }

    #[test]
    fn every_pointer_control_keeps_the_checked_density_floor() {
        for (selector, role) in TARGET_SIZE_CONTROLS {
            let rule = rule_body(METEORITE_CSS, selector);
            assert!(
                rule.contains(&format!("min-block-size: {TARGET_FLOOR}")),
                "{role} ({selector}) has no 24px block floor: {rule}"
            );
            assert!(
                rule.contains(&format!("min-inline-size: {TARGET_FLOOR}")),
                "{role} ({selector}) has no 24px inline floor: {rule}"
            );
        }
    }

    #[test]
    fn target_size_control_registry_covers_the_required_families() {
        for required in [
            "button and icon button",
            "checkbox label",
            "radio option label",
            "simple tab",
            "select trigger",
            "switch label",
        ] {
            assert!(
                TARGET_SIZE_CONTROLS.iter().any(|(_, role)| *role == required),
                "target-size registry lost {required}"
            );
        }
    }

    #[test]
    fn every_cursor_pointer_selector_is_registered() {
        for selector in cursor_pointer_selectors(METEORITE_CSS) {
            let has_floor = TARGET_SIZE_CONTROLS
                .iter()
                .any(|(control, _)| *control == selector.as_str());
            let is_named_exception = POINTER_SELECTOR_EXCEPTIONS
                .iter()
                .any(|(exception, _)| *exception == selector.as_str());
            assert!(
                has_floor || is_named_exception,
                "cursor: pointer selector {selector} has no target-size registry entry"
            );
        }
    }

    #[test]
    fn pointer_selector_exceptions_stay_live_and_reasoned() {
        let selectors = cursor_pointer_selectors(METEORITE_CSS);
        for (selector, reason) in POINTER_SELECTOR_EXCEPTIONS {
            assert!(!reason.is_empty(), "pointer exception {selector} has no reason");
            assert!(
                selectors.iter().any(|candidate| candidate == selector),
                "pointer exception {selector} no longer uses cursor: pointer"
            );
        }
    }
}

#[derive(dioxus::prelude::Props, Clone, PartialEq)]
pub struct ThemeProviderProps {
    /// Accepted theme supplied by the application.
    #[props(default)]
    pub theme: super::Theme,
    /// Emit the theme's CSS custom properties. Set to `false` for a
    /// context-only provider that leaves host styles untouched.
    #[props(default = true)]
    pub emit_variables: bool,
    /// Selector that receives the CSS custom properties. `None` keeps the
    /// historical document-level `:root` output. Scoped output never writes
    /// `:root` and scopes extra-color variant rules beneath the same selector.
    #[props(default)]
    pub variable_scope: Option<String>,
    /// Emit the bundled Meteorite component stylesheet. Set to `false` when
    /// the application serves its own CSS (including externally served files).
    #[props(default = true)]
    pub emit_stylesheet: bool,
    /// Appearance for the emitted `color-scheme`. Independent of the theme
    /// display name, so renaming a custom theme cannot change host controls.
    #[props(default)]
    pub appearance: super::Appearance,
    pub children: dioxus::prelude::Element,
}

#[derive(dioxus::prelude::Props, Clone, PartialEq)]
pub struct ThemeScopeProps {
    /// Accepted theme supplied by the application.
    pub theme: super::Theme,
    /// Application-owned selector for the subtree or portal root. The scope
    /// emits no `:root` rule and no wrapper element.
    pub selector: String,
    /// Appearance for the emitted `color-scheme`.
    #[props(default)]
    pub appearance: super::Appearance,
    pub children: dioxus::prelude::Element,
}

/// Emit the accepted theme variables scoped to an application-owned selector
/// without inserting a layout wrapper.
///
/// Use this at a portal/overlay root whose DOM sits outside the provider
/// subtree, or for two independently themed comparison panes. The selector must
/// match the root that owns the portaled content; it is application
/// configuration, not untrusted user CSS.
#[dioxus::prelude::component]
pub fn ThemeScope(props: ThemeScopeProps) -> dioxus::prelude::Element {
    let css = props.theme.to_css_vars_with(&props.selector, props.appearance);
    dioxus::prelude::rsx! {
        style { "{css}" }
        {props.children}
    }
}

/// Provides a [`Theme`](super::Theme) to the component subtree via context.
///
/// The standard path emits the theme variables at `:root` plus the bundled
/// stylesheet. Applications preserving their own visual identity can render
/// context only by setting `emit_variables: false` and
/// `emit_stylesheet: false`; no layout wrapper or style node is inserted in
/// either mode.
#[dioxus::prelude::component]
pub fn ThemeProvider(props: ThemeProviderProps) -> dioxus::prelude::Element {
    let mut theme_signal = dioxus::prelude::use_context_provider(|| dioxus::prelude::Signal::new(props.theme.clone()));

    // `theme` is a plain prop, so the effect needs it as a reactive dependency; reading no
    // signal it would run once and every later theme prop would be ignored.
    dioxus::prelude::use_effect(dioxus::prelude::use_reactive((&props.theme,), move |(theme,)| {
        theme_signal.set(theme);
    }));

    let (vars_css, stylesheet) = provider_styles(
        &theme_signal.read(),
        props.emit_variables,
        props.variable_scope.as_deref(),
        props.emit_stylesheet,
        props.appearance,
    );

    dioxus::prelude::rsx! {
        if let Some(vars_css) = vars_css {
            style { "{vars_css}" }
        }
        if stylesheet {
            style { "{METEORITE_CSS}" }
        }
        {props.children}
    }
}

fn provider_styles(
    theme: &super::Theme,
    emit_variables: bool,
    variable_scope: Option<&str>,
    emit_stylesheet: bool,
    appearance: super::Appearance,
) -> (Option<String>, bool) {
    let vars = emit_variables.then(|| {
        theme.to_css_vars_with(variable_scope.unwrap_or(":root"), appearance)
    });
    (vars, emit_stylesheet)
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;

    use super::{METEORITE_CSS, ThemeProvider, provider_styles};
    use crate::style::Theme;

    thread_local! {
        static THEME: std::cell::RefCell<Option<Signal<Theme>>> = const { std::cell::RefCell::new(None) };
    }

    fn harness() -> Element {
        let theme = use_signal(Theme::dark);
        THEME.with(|slot| *slot.borrow_mut() = Some(theme));
        rsx! { ThemeProvider { theme: theme(), span { "child" } } }
    }

    #[test]
    fn a_changed_theme_prop_reaches_the_provided_variables() {
        let mut dom = VirtualDom::new(harness);
        dom.rebuild_in_place();
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            let _ = dom.render_immediate_to_vec();
        }
        let mut theme = THEME.with(|slot| slot.borrow().expect("harness rendered"));

        dom.in_scope(ScopeId::APP, || theme.set(Theme::light()));
        let mut edits = String::new();
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            edits.push_str(&format!("{:?}", dom.render_immediate_to_vec().edits));
        }

        let light_background = format!("--met-bg: {}", Theme::light().palette.bg);
        assert!(edits.contains(&light_background), "the old theme stayed provided: {edits}");
    }

    #[test]
    fn context_only_provider_emits_no_style_nodes_or_variables() {
        let theme = Theme::custom("kiln", crate::Palette::dark());
        let (vars, stylesheet) = provider_styles(&theme, false, None, false, crate::Appearance::Inherit);

        assert_eq!(vars, None);
        assert!(!stylesheet);
    }

    #[test]
    fn scoped_provider_emits_only_the_requested_selector() {
        let (vars, stylesheet) = provider_styles(
            &Theme::dark(),
            true,
            Some(".consumer-root"),
            false,
            crate::Appearance::Inherit,
        );
        let vars = vars.expect("variables requested");

        assert!(vars.contains(".consumer-root"));
        assert!(!vars.contains(":root"));
        assert!(!vars.contains("color-scheme"));
        assert!(!stylesheet);
    }

    #[test]
    fn standard_provider_keeps_document_defaults() {
        let (vars, stylesheet) = provider_styles(&Theme::light(), true, None, true, crate::Appearance::FromTheme);
        let vars = vars.expect("variables requested");

        assert!(vars.contains(":root"));
        assert!(vars.contains("color-scheme: light"));
        assert!(stylesheet);
        assert!(METEORITE_CSS.contains("box-sizing"));
    }

    #[test]
    fn theme_scope_renders_scoped_variables_without_a_root_rule() {
        fn harness() -> Element {
            use crate::ThemeScope;
            let child = "portaled child";
            rsx! {
                ThemeScope {
                    theme: Theme::dark(),
                    selector: ".overlay-portal".to_string(),
                    appearance: crate::Appearance::Inherit,
                    span { "{child}" }
                }
            }
        }

        let mut dom = VirtualDom::new(harness);
        let edits = format!("{:?}", dom.rebuild_to_vec().edits);

        assert!(edits.contains(".overlay-portal"), "scoped selector missing: {edits}");
        assert!(!edits.contains(":root"), "scope wrote the document root: {edits}");
        assert!(!edits.contains("color-scheme"), "inherited appearance emitted a scheme: {edits}");
        assert!(edits.contains("portaled child"), "children were not rendered in place: {edits}");
    }
}
