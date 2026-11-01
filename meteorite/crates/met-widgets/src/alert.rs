use dioxus::prelude::*;
use met_core::Variant;

const ALERT_BASE_CLASS: &str = "met-alert";
const ALERT_ICON_CLASS: &str = "met-alert-icon";
const ALERT_CONTENT_CLASS: &str = "met-alert-content";
const ALERT_TITLE_CLASS: &str = "met-alert-title";
const ALERT_BODY_CLASS: &str = "met-alert-body";
const ALERT_DISMISS_CLASS: &str = "met-alert-dismiss";
const ALERT_ROLE: &str = "alert";
const DISMISS_LABEL: &str = "Dismiss";
const SUCCESS_ICON: &str = "✓";
const ERROR_ICON: &str = "✕";
const WARNING_ICON: &str = "⚠";
const INFO_ICON: &str = "ℹ";

#[derive(Props, Clone, PartialEq)]
pub struct AlertProps {
    /// Alert variant (Success, Warning, Danger, Primary, etc.)
    #[props(default)]
    pub variant: Variant,
    /// Optional title line
    #[props(default)]
    pub title: Option<String>,
    /// Whether the alert can be dismissed
    #[props(default = false)]
    pub dismissible: bool,
    /// Called when dismiss button is clicked
    #[props(default)]
    pub ondismiss: Option<EventHandler<()>>,
    #[props(default)]
    pub class: String,
    #[props(default = ALERT_ICON_CLASS.to_string())]
    pub icon_class: String,
    #[props(default = ALERT_CONTENT_CLASS.to_string())]
    pub content_class: String,
    #[props(default = ALERT_TITLE_CLASS.to_string())]
    pub title_class: String,
    #[props(default = ALERT_BODY_CLASS.to_string())]
    pub body_class: String,
    #[props(default = ALERT_DISMISS_CLASS.to_string())]
    pub dismiss_class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    /// ARIA role. The default keeps the historical alert semantics.
    #[props(default = ALERT_ROLE.to_string())]
    pub role: String,
    /// Optional live-region politeness for non-alert status messages.
    #[props(default)]
    pub aria_live: Option<String>,
    pub children: Element,
}

#[component]
pub fn Alert(props: AlertProps) -> Element {
    let icon = alert_icon(&props.variant);
    let class = alert_classes(&props.variant, &props.class);

    rsx! {
        div {
            class: "{class}",
            role: "{props.role}",
            aria_live: props.aria_live.clone(),
            "data-testid": props.testid.unwrap_or_default(),
            span { class: "{props.icon_class}", {icon} }
            div { class: "{props.content_class}",
                if let Some(title) = &props.title {
                    div { class: "{props.title_class}", {title.clone()} }
                }
                div { class: "{props.body_class}", {props.children} }
            }
            if props.dismissible {
                button {
                    class: "{props.dismiss_class}",
                    aria_label: DISMISS_LABEL,
                    onclick: move |_| {
                        if let Some(handler) = &props.ondismiss {
                            handler.call(());
                        }
                    },
                    {ERROR_ICON}
                }
            }
        }
    }
}

fn alert_classes(variant: &Variant, extra_class: &str) -> String {
    let variant_class = variant.class();
    join_classes(&[ALERT_BASE_CLASS, &variant_class, extra_class])
}

fn alert_icon(variant: &Variant) -> &'static str {
    match variant {
        Variant::Success => SUCCESS_ICON,
        Variant::Danger => ERROR_ICON,
        Variant::Warning => WARNING_ICON,
        _ => INFO_ICON,
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-alert";

    #[test]
    fn alert_classes_include_variant_and_extra_class() {
        let classes = alert_classes(&Variant::Danger, EXTRA_CLASS);

        assert_eq!(classes, "met-alert met-danger consumer-alert");
    }

    #[test]
    fn alert_classes_omit_empty_optional_classes() {
        let classes = alert_classes(&Variant::Default, "");

        assert_eq!(classes, "met-alert met-default");
    }

    #[test]
    fn alert_icons_cover_status_variants() {
        assert_eq!(alert_icon(&Variant::Success), SUCCESS_ICON);
        assert_eq!(alert_icon(&Variant::Danger), ERROR_ICON);
        assert_eq!(alert_icon(&Variant::Warning), WARNING_ICON);
    }

    #[test]
    fn alert_icon_defaults_to_info_for_non_status_variants() {
        assert_eq!(alert_icon(&Variant::Primary), INFO_ICON);
    }
}
