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

    dioxus::prelude::use_effect(move || {
        theme_signal.set(props.theme.clone());
    });

    let vars_css = dioxus::prelude::use_memo(move || theme_signal.read().to_css_vars());

    dioxus::prelude::rsx! {
        style { "{vars_css}" }
        style { "{METEORITE_CSS}" }
        {props.children}
    }
}
