//! Panel layout primitive ported from Seaglass.

use dioxus::prelude::*;

const PANEL_CLASS: &str = "met-panel";
const PANEL_SHADOW_CLASS: &str = "met-panel-shadow";

fn panel_classes(has_shadow: bool, class: &str) -> String {
    let mut classes = vec![PANEL_CLASS];
    if has_shadow {
        classes.push(PANEL_SHADOW_CLASS);
    }
    if !class.is_empty() {
        classes.push(class);
    }
    classes.join(" ")
}

#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Panel content
    pub children: Element,

    /// Panel title
    pub title: Option<String>,

    /// Whether to show a shadow
    #[props(default = true)]
    pub has_shadow: bool,

    /// Additional CSS classes
    #[props(default = String::new())]
    pub class: String,

    /// Optional test ID for E2E testing
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn Panel(props: PanelProps) -> Element {
    let classes = panel_classes(props.has_shadow, &props.class);

    rsx! {
        div {
            class: "{classes}",
            "data-testid": props.testid.unwrap_or_default(),
            if let Some(title) = &props.title {
                div {
                    class: "met-panel-header",
                    h3 {
                        class: "met-panel-title",
                        {title.clone()}
                    }
                }
            }
            div {
                class: "met-panel-body",
                {props.children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_classes_include_shadow_and_extra_class() {
        let classes = panel_classes(true, "custom-panel");

        assert_eq!(classes, "met-panel met-panel-shadow custom-panel");
    }

    #[test]
    fn panel_classes_omit_shadow_when_disabled() {
        let classes = panel_classes(false, "custom-panel");

        assert_eq!(classes, "met-panel custom-panel");
    }

    #[test]
    fn panel_classes_ignore_empty_extra_class() {
        let classes = panel_classes(true, "");

        assert_eq!(classes, "met-panel met-panel-shadow");
    }
}
