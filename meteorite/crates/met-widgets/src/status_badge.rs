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
    /// Caller-supplied icon content. When present it replaces the built-in
    /// emoji; the visible status text remains the caller's.
    #[props(default)]
    pub icon: Option<Element>,
    /// Accessible description, exposed with `aria-description`. It is not
    /// rendered as visible text.
    #[props(default)]
    pub description: Option<String>,
    /// Caller CSS class for a custom tone. Unsupported application status
    /// strings are never classified inside Rats.
    #[props(default)]
    pub tone_class: Option<String>,
    /// Expose the badge as a polite live status region.
    #[props(default)]
    pub live: bool,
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
    let class = status_badge_classes_with_tone(
        props.variant,
        props.animated,
        &props.class,
        props.tone_class.as_deref(),
    );
    let role = if props.live { Some("status") } else { None };
    let aria_live = if props.live { Some("polite") } else { None };

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            role: role,
            "aria-live": aria_live,
            "aria-description": props.description,
            span { class: "{props.icon_class}", "aria-hidden": "true",
                if let Some(icon) = props.icon {
                    {icon}
                } else {
                    {props.variant.icon()}
                }
            }
            span { class: "{props.text_class}", {label} }
        }
    }
}

fn status_label<'a>(variant: StatusVariant, text: &'a str) -> &'a str {
    if text.is_empty() { variant.label() } else { text }
}

#[cfg(test)]
fn status_badge_classes(variant: StatusVariant, animated: bool, extra_class: &str) -> String {
    status_badge_classes_with_tone(variant, animated, extra_class, None)
}

fn status_badge_classes_with_tone(
    variant: StatusVariant,
    animated: bool,
    extra_class: &str,
    tone_class: Option<&str>,
) -> String {
    join_classes(&[
        STATUS_BADGE_BASE_CLASS,
        variant.css_class(),
        status_animated_class(variant, animated),
        extra_class,
        tone_class.unwrap_or(""),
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

    #[test]
    fn caller_tone_class_is_additive_and_not_classified() {
        let classes = status_badge_classes_with_tone(
            StatusVariant::Idle,
            false,
            "",
            Some("kiln-outcome--quarantined"),
        );

        assert_eq!(classes, "met-status-badge met-status--idle kiln-outcome--quarantined");
    }

    #[test]
    fn supplied_tone_does_not_change_the_variant_icon() {
        assert_eq!(status_label(StatusVariant::Warning, "Pending review"), "Pending review");
        assert_eq!(StatusVariant::Warning.icon(), "⚠️");
    }
}
