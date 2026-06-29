//! Themed toast notifications.
//!
//! This module re-exports `dioxus_primitives::toast` and also provides a
//! simple data-driven toast stack for consumers that manage notifications in
//! their own state model.

use dioxus::prelude::*;
use met_core::Variant;
use met_widgets::Alert;

pub use dioxus_primitives::toast::ToastOptions;
pub use dioxus_primitives::toast::ToastProvider;
pub use dioxus_primitives::toast::ToastType;
pub use dioxus_primitives::toast::Toasts;
pub use dioxus_primitives::toast::use_toast;

const TOAST_CONTAINER_CLASS: &str = "met-toast-container";
const TOAST_CLASS: &str = "met-toast";
const TOAST_ICON_CLASS: &str = "met-toast-icon";
const TOAST_MESSAGE_CLASS: &str = "met-toast-message";
const TOAST_CONTENT_CLASS: &str = "met-toast-content";
const TOAST_SUCCESS_CLASS: &str = "met-toast-success";
const TOAST_ERROR_CLASS: &str = "met-toast-error";
const TOAST_INFO_CLASS: &str = "met-toast-info";
const TOAST_WARNING_CLASS: &str = "met-toast-warning";
const ALERT_ICON_CLASS: &str = "met-toast-alert-icon";
const ALERT_CONTENT_CLASS: &str = "met-toast-alert-content";
const ALERT_TITLE_CLASS: &str = "met-toast-alert-title";
const ALERT_BODY_CLASS: &str = "met-toast-alert-body";
const ALERT_DISMISS_CLASS: &str = "met-toast-alert-dismiss";
const SUCCESS_ICON: &str = "✓";
const ERROR_ICON: &str = "✗";
const INFO_ICON: &str = "ℹ";
const WARNING_ICON: &str = "⚠";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastLevel {
    Success,
    Error,
    Info,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastData {
    pub id: u32,
    pub message: String,
    pub level: ToastLevel,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastClasses {
    pub container: String,
    pub toast: String,
    pub icon: String,
    pub message: String,
    pub content: String,
    pub success: String,
    pub error: String,
    pub info: String,
    pub warning: String,
    pub alert_icon: String,
    pub alert_content: String,
    pub alert_title: String,
    pub alert_body: String,
    pub alert_dismiss: String,
}

impl Default for ToastClasses {
    fn default() -> Self {
        Self {
            container: TOAST_CONTAINER_CLASS.to_string(),
            toast: TOAST_CLASS.to_string(),
            icon: TOAST_ICON_CLASS.to_string(),
            message: TOAST_MESSAGE_CLASS.to_string(),
            content: TOAST_CONTENT_CLASS.to_string(),
            success: TOAST_SUCCESS_CLASS.to_string(),
            error: TOAST_ERROR_CLASS.to_string(),
            info: TOAST_INFO_CLASS.to_string(),
            warning: TOAST_WARNING_CLASS.to_string(),
            alert_icon: ALERT_ICON_CLASS.to_string(),
            alert_content: ALERT_CONTENT_CLASS.to_string(),
            alert_title: ALERT_TITLE_CLASS.to_string(),
            alert_body: ALERT_BODY_CLASS.to_string(),
            alert_dismiss: ALERT_DISMISS_CLASS.to_string(),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ToastContainerProps {
    pub toasts: Vec<ToastData>,
    pub on_dismiss: EventHandler<u32>,
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default)]
    pub classes: ToastClasses,
}

#[component]
pub fn ToastContainer(props: ToastContainerProps) -> Element {
    rsx! {
        div {
            class: "{props.classes.container}",
            "data-testid": props.testid.unwrap_or_default(),
            for toast in props.toasts.iter() {
                ToastNotification {
                    key: "{toast.id}",
                    toast: toast.clone(),
                    on_dismiss: props.on_dismiss,
                    classes: props.classes.clone(),
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ToastNotificationProps {
    pub toast: ToastData,
    pub on_dismiss: EventHandler<u32>,
    #[props(default)]
    pub classes: ToastClasses,
}

#[component]
pub fn ToastNotification(props: ToastNotificationProps) -> Element {
    let toast_id = props.toast.id;
    let duration_ms = props.toast.duration_ms;

    use_effect(move || {
        spawn(async move {
            gloo_timers::future::TimeoutFuture::new(timeout_duration_ms(duration_ms)).await;
            props.on_dismiss.call(toast_id);
        });
    });

    let variant = toast_level_variant(props.toast.level);
    let icon = toast_level_icon(props.toast.level);
    let toast_class = toast_class(props.toast.level, &props.classes);

    rsx! {
        Alert {
            variant,
            title: None,
            dismissible: true,
            ondismiss: Some(EventHandler::new(move |_| props.on_dismiss.call(toast_id))),
            class: toast_class,
            icon_class: props.classes.alert_icon,
            content_class: props.classes.alert_content,
            title_class: props.classes.alert_title,
            body_class: props.classes.alert_body,
            dismiss_class: props.classes.alert_dismiss,
            div { class: "{props.classes.content}",
                span { class: "{props.classes.icon}", {icon} }
                span { class: "{props.classes.message}", "{props.toast.message}" }
            }
        }
    }
}

fn timeout_duration_ms(duration_ms: u64) -> u32 {
    match u32::try_from(duration_ms) {
        Ok(timeout_ms) => timeout_ms,
        Err(_) => u32::MAX,
    }
}

fn toast_level_variant(level: ToastLevel) -> Variant {
    match level {
        ToastLevel::Success => Variant::Success,
        ToastLevel::Error => Variant::Danger,
        ToastLevel::Info => Variant::Custom("info".to_string()),
        ToastLevel::Warning => Variant::Warning,
    }
}

fn toast_level_class(level: ToastLevel, classes: &ToastClasses) -> &str {
    match level {
        ToastLevel::Success => &classes.success,
        ToastLevel::Error => &classes.error,
        ToastLevel::Info => &classes.info,
        ToastLevel::Warning => &classes.warning,
    }
}

fn toast_level_icon(level: ToastLevel) -> &'static str {
    match level {
        ToastLevel::Success => SUCCESS_ICON,
        ToastLevel::Error => ERROR_ICON,
        ToastLevel::Info => INFO_ICON,
        ToastLevel::Warning => WARNING_ICON,
    }
}

fn toast_class(level: ToastLevel, classes: &ToastClasses) -> String {
    join_classes(&[&classes.toast, toast_level_class(level, classes)])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX_U32_AS_U64: u64 = u32::MAX as u64;
    const OVERFLOW_DURATION_MS: u64 = MAX_U32_AS_U64 + 1;

    #[test]
    fn timeout_duration_ms_preserves_u32_range() {
        assert_eq!(timeout_duration_ms(MAX_U32_AS_U64), u32::MAX);
    }

    #[test]
    fn timeout_duration_ms_saturates_overflow() {
        assert_eq!(timeout_duration_ms(OVERFLOW_DURATION_MS), u32::MAX);
    }

    #[test]
    fn toast_level_variant_maps_error_to_danger() {
        assert_eq!(toast_level_variant(ToastLevel::Error), Variant::Danger);
    }

    #[test]
    fn toast_level_icon_covers_warning() {
        assert_eq!(toast_level_icon(ToastLevel::Warning), WARNING_ICON);
    }

    #[test]
    fn toast_class_includes_level_class() {
        let classes = toast_class(ToastLevel::Success, &ToastClasses::default());

        assert_eq!(classes, "met-toast met-toast-success");
    }
}
