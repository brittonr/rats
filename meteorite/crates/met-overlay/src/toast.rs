//! Themed toast notifications.
//!
//! This module re-exports `dioxus_primitives::toast` and also provides a
//! simple data-driven toast stack for consumers that manage notifications in
//! their own state model.

use dioxus::prelude::*;
pub use dioxus_primitives::toast::ToastOptions;
pub use dioxus_primitives::toast::ToastProvider;
pub use dioxus_primitives::toast::ToastType;
pub use dioxus_primitives::toast::Toasts;
pub use dioxus_primitives::toast::use_toast;
use met_core::Variant;
use met_widgets::Alert;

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
const STATUS_ROLE: &str = "status";
const ALERT_ROLE: &str = "alert";
const POLITE_LIVE: &str = "polite";
const ASSERTIVE_LIVE: &str = "assertive";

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
    /// Caller-owned monotonic creation observation.
    pub created_at_ms: u64,
    pub duration_ms: u64,
}

impl ToastData {
    /// Pure expiry decision over an application-supplied observation.
    pub fn is_expired_at(&self, observed_at_ms: u64) -> bool {
        // An observation before creation is never expired, even for a zero duration (a
        // saturating subtraction would read it as zero elapsed time and expire it).
        observed_at_ms
            .checked_sub(self.created_at_ms)
            .is_some_and(|elapsed_ms| elapsed_ms >= self.duration_ms)
    }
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

    let variant = toast_level_variant(props.toast.level);
    let icon = toast_level_icon(props.toast.level);
    let toast_class = toast_class(props.toast.level, &props.classes);
    let (role, aria_live) = toast_live_region(props.toast.level);

    rsx! {
        Alert {
            variant,
            role: role.to_string(),
            aria_live: Some(aria_live.to_string()),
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

/// Errors interrupt as alerts; every other severity is a polite status.
fn toast_live_region(level: ToastLevel) -> (&'static str, &'static str) {
    match level {
        ToastLevel::Error => (ALERT_ROLE, ASSERTIVE_LIVE),
        ToastLevel::Success | ToastLevel::Info | ToastLevel::Warning => (STATUS_ROLE, POLITE_LIVE),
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

    #[test]
    fn supplied_observation_controls_expiry_without_scheduling() {
        let toast = ToastData {
            id: 1,
            message: "saved".to_string(),
            level: ToastLevel::Success,
            created_at_ms: 10,
            duration_ms: 5,
        };

        assert!(!toast.is_expired_at(9));
        assert!(!toast.is_expired_at(14));
        assert!(toast.is_expired_at(15));
    }

    #[test]
    fn zero_duration_expires_at_creation_but_not_before_it() {
        let toast = ToastData {
            id: 1,
            message: "saved".to_string(),
            level: ToastLevel::Success,
            created_at_ms: 10,
            duration_ms: 0,
        };

        assert!(!toast.is_expired_at(9));
        assert!(toast.is_expired_at(10));
        assert!(toast.is_expired_at(11));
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

    fn live_region_edits(level: ToastLevel) -> String {
        use std::cell::Cell;

        thread_local! {
            static LEVEL: Cell<ToastLevel> = const { Cell::new(ToastLevel::Info) };
        }
        fn harness() -> Element {
            let level = LEVEL.with(Cell::get);
            rsx! {
                ToastNotification {
                    toast: ToastData {
                        id: 1,
                        message: "message".to_string(),
                        level,
                        created_at_ms: 0,
                        duration_ms: 0,
                    },
                    on_dismiss: EventHandler::new(|_| {}),
                }
            }
        }

        LEVEL.with(|slot| slot.set(level));
        let mut dom = VirtualDom::new(harness);
        format!("{:?}", dom.rebuild_to_vec().edits)
    }

    #[test]
    fn errors_are_assertive_alerts_and_other_levels_are_polite_statuses() {
        let error = live_region_edits(ToastLevel::Error);
        assert!(error.contains("alert"), "{error}");
        assert!(error.contains("assertive"), "{error}");

        for level in [ToastLevel::Success, ToastLevel::Info, ToastLevel::Warning] {
            let edits = live_region_edits(level);
            assert!(edits.contains("status"), "{level:?}: {edits}");
            assert!(edits.contains("polite"), "{level:?}: {edits}");
            assert!(!edits.contains("assertive"), "{level:?}: {edits}");
        }
    }
}
