//! Status badge with variant-based styling.

use dioxus::prelude::*;

const STATUS_BADGE_BASE_CLASS: &str = "met-status-badge";
const STATUS_ICON_CLASS: &str = "met-status-icon";
const STATUS_TEXT_CLASS: &str = "met-status-text";
const STATUS_ANIMATED_CLASS: &str = "met-status--animated";

/// Status variants for the badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusVariant {
    #[default]
    Idle,
    Processing,
    Success,
    Error,
    Warning,
    Cached,
}

impl StatusVariant {
    fn icon(&self) -> &'static str {
        match self {
            Self::Idle => "⚪",
            Self::Processing => "🔄",
            Self::Success => "✅",
            Self::Error => "❌",
            Self::Warning => "⚠️",
            Self::Cached => "💾",
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Processing => "Processing",
            Self::Success => "Success",
            Self::Error => "Error",
            Self::Warning => "Warning",
            Self::Cached => "Cached",
        }
    }

    fn css_class(&self) -> &'static str {
        match self {
            Self::Idle => "met-status--idle",
            Self::Processing => "met-status--processing",
            Self::Success => "met-status--success",
            Self::Error => "met-status--error",
            Self::Warning => "met-status--warning",
            Self::Cached => "met-status--cached",
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StatusBadgeProps {
    /// The status variant
    pub variant: StatusVariant,
    /// Override the default label text
    #[props(default)]
    pub text: String,
    /// Show a pulsing animation for processing status
    #[props(default)]
    pub animated: bool,
    #[props(default)]
    pub class: String,
    #[props(default = STATUS_ICON_CLASS.to_string())]
    pub icon_class: String,
    #[props(default = STATUS_TEXT_CLASS.to_string())]
    pub text_class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

/// Status badge with icon + label.
///
/// ```rust,ignore
/// StatusBadge { variant: StatusVariant::Success }
/// StatusBadge { variant: StatusVariant::Processing, animated: true }
/// StatusBadge { variant: StatusVariant::Error, text: "Failed to load" }
/// ```
#[component]
pub fn StatusBadge(props: StatusBadgeProps) -> Element {
    let label = status_label(props.variant, &props.text);
    let class = status_badge_classes(props.variant, props.animated, &props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            span { class: "{props.icon_class}", {props.variant.icon()} }
            span { class: "{props.text_class}", {label} }
        }
    }
}

fn status_label<'a>(variant: StatusVariant, text: &'a str) -> &'a str {
    if text.is_empty() { variant.label() } else { text }
}

fn status_badge_classes(variant: StatusVariant, animated: bool, extra_class: &str) -> String {
    join_classes(&[
        STATUS_BADGE_BASE_CLASS,
        variant.css_class(),
        status_animated_class(variant, animated),
        extra_class,
    ])
}

fn status_animated_class(variant: StatusVariant, animated: bool) -> &'static str {
    if animated && variant == StatusVariant::Processing {
        STATUS_ANIMATED_CLASS
    } else {
        ""
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-status";

    #[test]
    fn status_label_uses_default_when_text_is_empty() {
        assert_eq!(status_label(StatusVariant::Success, ""), "Success");
    }

    #[test]
    fn status_label_uses_override_text_when_present() {
        assert_eq!(status_label(StatusVariant::Error, "Failed"), "Failed");
    }

    #[test]
    fn status_classes_include_processing_animation_and_extra_class() {
        let classes = status_badge_classes(StatusVariant::Processing, true, EXTRA_CLASS);

        assert_eq!(classes, "met-status-badge met-status--processing met-status--animated consumer-status");
    }

    #[test]
    fn status_classes_omit_animation_for_non_processing_status() {
        let classes = status_badge_classes(StatusVariant::Success, true, "");

        assert_eq!(classes, "met-status-badge met-status--success");
    }
}
