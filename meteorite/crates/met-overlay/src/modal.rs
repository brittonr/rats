//! Convenience alias: `Modal` is a dialog that is always modal.
//!
//! The primitive wrapper mirrors `dioxus_primitives::dialog`. `ModalShell`
//! provides a data-driven compatibility modal with legacy class hooks.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
pub use dioxus_primitives::dialog::DialogContent as ModalContent;
pub use dioxus_primitives::dialog::DialogTitle as ModalTitle;

static NEXT_MODAL_INSTANCE: AtomicUsize = AtomicUsize::new(0);

const MODAL_BASE_CLASS: &str = "met-modal";
const MODAL_OVERLAY_CLASS: &str = "met-modal-overlay";
const MODAL_PANEL_CLASS: &str = "met-modal-panel";
const MODAL_HEADER_CLASS: &str = "met-modal-header";
const MODAL_TITLE_CLASS: &str = "met-modal-title";
const MODAL_CLOSE_CLASS: &str = "met-modal-close";
const MODAL_BODY_CLASS: &str = "met-modal-body";
const MODAL_FOOTER_CLASS: &str = "met-modal-footer";
const MODAL_SMALL_CLASS: &str = "met-modal-sm";
const MODAL_MEDIUM_CLASS: &str = "met-modal-md";
const MODAL_LARGE_CLASS: &str = "met-modal-lg";
const MODAL_EXTRA_LARGE_CLASS: &str = "met-modal-xl";
const MODAL_FULL_CLASS: &str = "met-modal-full";
const CLOSE_LABEL: &str = "✕";

#[derive(Props, Clone, PartialEq)]
pub struct ModalProps {
    pub open: ReadSignal<Option<bool>>,
    #[props(default)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Callback<bool>,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn Modal(props: ModalProps) -> Element {
    rsx! {
        dioxus_primitives::dialog::DialogRoot {
            class: "{MODAL_BASE_CLASS} {props.class}",
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            is_modal: true,
            {props.children}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModalSize {
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
    Full,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModalShellClasses {
    pub overlay: String,
    pub panel: String,
    pub header: String,
    pub title: String,
    pub close: String,
    pub body: String,
    pub footer: String,
    pub small: String,
    pub medium: String,
    pub large: String,
    pub extra_large: String,
    pub full: String,
}

impl Default for ModalShellClasses {
    fn default() -> Self {
        Self {
            overlay: MODAL_OVERLAY_CLASS.to_string(),
            panel: MODAL_PANEL_CLASS.to_string(),
            header: MODAL_HEADER_CLASS.to_string(),
            title: MODAL_TITLE_CLASS.to_string(),
            close: MODAL_CLOSE_CLASS.to_string(),
            body: MODAL_BODY_CLASS.to_string(),
            footer: MODAL_FOOTER_CLASS.to_string(),
            small: MODAL_SMALL_CLASS.to_string(),
            medium: MODAL_MEDIUM_CLASS.to_string(),
            large: MODAL_LARGE_CLASS.to_string(),
            extra_large: MODAL_EXTRA_LARGE_CLASS.to_string(),
            full: MODAL_FULL_CLASS.to_string(),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ModalShellProps {
    /// Whether the modal is open.
    pub open: bool,
    /// Modal content.
    pub children: Element,
    /// Modal title.
    #[props(default)]
    pub title: Option<String>,
    /// Modal visual scale.
    #[props(default)]
    pub size: ModalSize,
    /// Close handler.
    pub onclose: EventHandler<()>,
    /// Whether to show close button.
    #[props(default = true)]
    pub close_button: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Optional test ID for E2E testing.
    #[props(default)]
    pub testid: Option<&'static str>,
    /// Class hooks for consumer compatibility.
    #[props(default)]
    pub classes: ModalShellClasses,
}

#[component]
pub fn ModalShell(props: ModalShellProps) -> Element {
    let instance = use_hook(|| modal_instance_id(NEXT_MODAL_INSTANCE.fetch_add(1, Ordering::Relaxed)));
    let title_id = format!("{instance}-title");

    #[cfg(target_arch = "wasm32")]
    {
        let instance = instance.clone();
        use_effect(use_reactive((&props.open,), move |(open,)| {
            let _ = dioxus::document::eval(&modal_focus_eval(&instance, open));
        }));
    }

    if !props.open {
        return rsx! {};
    }

    let panel_class = modal_panel_class(props.size, &props.class, &props.classes);

    rsx! {
        div {
            class: "{props.classes.overlay}",
            tabindex: "0",
            "data-modal-instance": "{instance}",
            onclick: move |_| props.onclose.call(()),
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    props.onclose.call(());
                }
            },
            div {
                class: "{panel_class}",
                role: "dialog",
                "aria-modal": "true",
                "aria-labelledby": props.title.as_ref().map(|_| title_id.clone()),
                "data-testid": props.testid.unwrap_or_default(),
                onclick: move |event: Event<MouseData>| event.stop_propagation(),
                if props.title.is_some() || props.close_button {
                    div { class: "{props.classes.header}",
                        if let Some(title) = &props.title {
                            h2 { id: "{title_id}", class: "{props.classes.title}", {title.clone()} }
                        }
                        if props.close_button {
                            button {
                                class: "{props.classes.close}",
                                onclick: move |_| props.onclose.call(()),
                                {CLOSE_LABEL}
                            }
                        }
                    }
                }
                div { class: "{props.classes.body}", {props.children} }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ModalFooterProps {
    /// Footer content.
    pub children: Element,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Class hooks for consumer compatibility.
    #[props(default = MODAL_FOOTER_CLASS.to_string())]
    pub footer_class: String,
}

#[component]
pub fn ModalFooter(props: ModalFooterProps) -> Element {
    let class = join_classes(&[&props.footer_class, &props.class]);

    rsx! { div { class: "{class}", {props.children} } }
}

fn modal_panel_class(size: ModalSize, extra_class: &str, classes: &ModalShellClasses) -> String {
    join_classes(&[&classes.panel, modal_size_class(size, classes), extra_class])
}

fn modal_instance_id(raw: usize) -> String {
    format!("met-modal-instance-{raw}")
}

#[cfg(any(target_arch = "wasm32", test))]
fn modal_focus_selector(instance: &str) -> String {
    format!("[data-modal-instance=\"{instance}\"]")
}

#[cfg(any(target_arch = "wasm32", test))]
fn modal_focus_eval(instance: &str, open: bool) -> String {
    let selector = modal_focus_selector(instance);
    if open {
        format!(
            "(()=>{{const key='{instance}';window.__metModalFocus=window.__metModalFocus||{{}};window.__metModalFocus[key]=document.activeElement;const root=document.querySelector('{selector}');if(!root)return;root.focus();if(root.__metModalTrap)return;root.__metModalTrap=(event)=>{{if(event.key!=='Tab')return;const nodes=[...root.querySelectorAll('button,[href],input,select,textarea,[tabindex]:not([tabindex=\"-1\"])')].filter((element)=>!element.disabled&&element.tabIndex>=0);if(!nodes.length){{event.preventDefault();return;}}const current=nodes.indexOf(document.activeElement);const next=event.shiftKey?(current<=0?nodes.length-1:current-1):(current===nodes.length-1?0:current+1);event.preventDefault();nodes[next].focus();}};root.addEventListener('keydown',root.__metModalTrap);}})()"
        )
    } else {
        format!(
            "(()=>{{const key='{instance}';const target=window.__metModalFocus?.[key];if(target&&document.contains(target))target.focus();delete window.__metModalFocus?.[key];}})()"
        )
    }
}

fn modal_size_class(size: ModalSize, classes: &ModalShellClasses) -> &str {
    match size {
        ModalSize::Small => &classes.small,
        ModalSize::Medium => &classes.medium,
        ModalSize::Large => &classes.large,
        ModalSize::ExtraLarge => &classes.extra_large,
        ModalSize::Full => &classes.full,
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-modal";

    #[test]
    fn modal_panel_class_includes_size_and_extra_class() {
        let classes = modal_panel_class(ModalSize::ExtraLarge, EXTRA_CLASS, &ModalShellClasses::default());

        assert_eq!(classes, "met-modal-panel met-modal-xl consumer-modal");
    }

    #[test]
    fn modal_panel_class_uses_medium_size_by_default() {
        let classes = modal_panel_class(ModalSize::Medium, "", &ModalShellClasses::default());

        assert_eq!(classes, "met-modal-panel met-modal-md");
    }

    #[test]
    fn modal_size_class_maps_full_size() {
        let classes = ModalShellClasses::default();

        assert_eq!(modal_size_class(ModalSize::Full, &classes), "met-modal-full");
    }

    #[test]
    fn focus_targets_are_scoped_to_the_instance_not_a_global_class() {
        let first = modal_instance_id(1);
        let second = modal_instance_id(2);
        assert_ne!(first, second);
        assert_eq!(modal_focus_selector(&first), "[data-modal-instance=\"met-modal-instance-1\"]");
        assert!(!modal_focus_selector(&first).contains(MODAL_OVERLAY_CLASS));
    }

    #[test]
    fn open_and_close_scripts_use_the_same_instance_key() {
        let open = modal_focus_eval("met-modal-instance-7", true);
        let close = modal_focus_eval("met-modal-instance-7", false);
        assert!(open.contains("data-modal-instance=\"met-modal-instance-7\""), "{open}");
        assert!(open.contains("const key='met-modal-instance-7'"), "{open}");
        assert!(close.contains("const key='met-modal-instance-7'"), "{close}");
        assert!(open.contains("event.key!=='Tab'"), "{open}");
        assert!(open.contains("event.shiftKey"), "{open}");
        assert!(!open.contains(MODAL_OVERLAY_CLASS), "{open}");
    }
}
