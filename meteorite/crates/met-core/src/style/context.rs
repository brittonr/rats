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
);

/// Read the current theme from context.
pub fn use_theme() -> super::Theme {
    dioxus::prelude::use_context::<dioxus::prelude::Signal<super::Theme>>().read().clone()
}

/// Read the theme signal directly.
pub fn use_theme_signal() -> dioxus::prelude::Signal<super::Theme> {
    dioxus::prelude::use_context::<dioxus::prelude::Signal<super::Theme>>()
}

#[derive(dioxus::prelude::Props, Clone, PartialEq)]
pub struct ThemeProviderProps {
    #[props(default)]
    pub theme: super::Theme,
    pub children: dioxus::prelude::Element,
}

/// Provides a [`Theme`](super::Theme) to the component subtree via context.
#[dioxus::prelude::component]
pub fn ThemeProvider(props: ThemeProviderProps) -> dioxus::prelude::Element {
    let mut theme_signal = dioxus::prelude::use_context_provider(|| dioxus::prelude::Signal::new(props.theme.clone()));

    // `theme` is a plain prop, so the effect needs it as a reactive dependency; reading no
    // signal it would run once and every later theme prop would be ignored.
    dioxus::prelude::use_effect(dioxus::prelude::use_reactive((&props.theme,), move |(theme,)| {
        theme_signal.set(theme);
    }));

    let vars_css = dioxus::prelude::use_memo(move || theme_signal.read().to_css_vars());

    dioxus::prelude::rsx! {
        style { "{vars_css}" }
        style { "{METEORITE_CSS}" }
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

    use super::ThemeProvider;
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
}
