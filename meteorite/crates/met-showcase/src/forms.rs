//! Form, status, and navigation primitives that the original sections did not cover.

use dioxus::prelude::*;
use met_core::Size;
use met_layout::HStack;
use met_layout::VStack;
use met_widgets::Button;
use met_widgets::FormError;
use met_widgets::FormGroup;
use met_widgets::FormLabel;
use met_widgets::FormSelect;
use met_widgets::FormTextarea;
use met_widgets::LoadingOverlay;
use met_widgets::NativeSelect;
use met_widgets::ProgressIndicator;
use met_widgets::RadioGroup;
use met_widgets::RadioOption;
use met_widgets::RadioOrientation;
use met_widgets::SimpleTabItem;
use met_widgets::SimpleTabs;
use met_widgets::StatusBadge;
use met_widgets::StatusVariant;
use met_widgets::TextInput;
use met_widgets::Textarea;
use met_widgets::ThemeSwitcher;

/// Accordion section, text input, textarea, native select, and form controls.
#[component]
pub fn FormExtrasDemo() -> Element {
    let mut text = use_signal(|| "Editable value".to_string());
    let mut body = use_signal(|| "Multiline text".to_string());
    let mut native = use_signal(|| "beta".to_string());
    let mut form_select = use_signal(|| "staging".to_string());
    let mut form_body = use_signal(|| "Form textarea value".to_string());

    rsx! {
        div {
            "data-met-showcase-component": "form-controls",
            VStack {
                FormGroup {
                    FormLabel { text: "TextInput".to_string(), required: true }
                    TextInput {
                        value: text(),
                        placeholder: "Type here…".to_string(),
                        on_value_input: move |value| text.set(value),
                    }
                }
                FormGroup {
                    FormLabel { text: "Textarea".to_string() }
                    Textarea {
                        value: body(),
                        rows: 3,
                        oninput: move |value| body.set(value),
                    }
                }
                FormGroup {
                    FormLabel { text: "NativeSelect".to_string() }
                    NativeSelect {
                        value: native(),
                        options: vec!["alpha".to_string(), "beta".to_string(), "gamma".to_string()],
                        on_change: move |value| native.set(value),
                    }
                }
                FormGroup {
                    FormLabel { text: "FormSelect".to_string() }
                    FormSelect {
                        value: form_select(),
                        onchange: move |value| form_select.set(value),
                        option { value: "staging", "Staging" }
                        option { value: "production", "Production" }
                    }
                }
                FormGroup {
                    FormLabel { text: "FormTextarea".to_string() }
                    FormTextarea {
                        value: form_body(),
                        rows: 2,
                        onchange: move |value| form_body.set(value),
                    }
                }
                FormError { message: "FormError names the rejected value".to_string() }
            }
        }
    }
}

/// Radio group in both orientations.
#[component]
pub fn RadioGroupDemo() -> Element {
    let mut horizontal = use_signal(|| "standard".to_string());
    let mut vertical = use_signal(|| "manual".to_string());

    rsx! {
        div {
            "data-met-showcase-component": "radio-group",
            HStack { gap: "var(--met-space-lg)".to_string(),
                RadioGroup {
                    value: horizontal,
                    orientation: RadioOrientation::Horizontal,
                    options: vec![
                        RadioOption::new("standard", "Standard"),
                        RadioOption::new("express", "Express"),
                        RadioOption::new("disabled", "Disabled").disabled(),
                    ],
                    on_change: move |value| horizontal.set(value),
                }
                RadioGroup {
                    value: vertical,
                    orientation: RadioOrientation::Vertical,
                    options: vec![
                        RadioOption::new("automatic", "Automatic"),
                        RadioOption::new("manual", "Manual"),
                    ],
                    on_change: move |value| vertical.set(value),
                }
            }
        }
    }
}

/// Status badges and the loading overlay with an explicit dismiss control.
#[component]
pub fn StatusExtrasDemo() -> Element {
    let mut loading = use_signal(|| false);

    rsx! {
        div {
            "data-met-showcase-component": "status-overlay",
            VStack {
                HStack { gap: "var(--met-space-sm)".to_string(),
                    StatusBadge { variant: StatusVariant::Idle }
                    StatusBadge { variant: StatusVariant::Processing, animated: true }
                    StatusBadge { variant: StatusVariant::Success }
                    StatusBadge { variant: StatusVariant::Warning }
                    StatusBadge { variant: StatusVariant::Error, text: "Failed to save".to_string() }
                    StatusBadge { variant: StatusVariant::Cached }
                }
                div { class: "met-progress", ProgressIndicator { class: "met-progress-bar" } }
                HStack {
                    Button { onclick: move |_| loading.set(true), "Show LoadingOverlay" }
                    span { "LoadingOverlay covers the page until the application clears it." }
                }
                LoadingOverlay { visible: loading(), message: "Loading component…".to_string() }
                if loading() {
                    button {
                        style: "position: fixed; top: 8px; right: 8px; z-index: 101; padding: 4px 8px;",
                        onclick: move |_| loading.set(false),
                        "Dismiss overlay"
                    }
                }
            }
        }
    }
}

/// Simple data-driven tabs next to the primitive-backed tabs already shown.
#[component]
pub fn SimpleTabsDemo() -> Element {
    let mut active = use_signal(|| "overview".to_string());

    rsx! {
        div {
            "data-met-showcase-component": "simple-tabs",
            SimpleTabs {
                active_tab: active(),
                on_tab_change: move |id| active.set(id),
                tabs: vec![
                    SimpleTabItem {
                        id: "overview".to_string(),
                        label: "Overview".to_string(),
                        icon: None,
                        content: rsx! { p { "SimpleTabs renders caller-supplied tab metadata." } },
                    },
                    SimpleTabItem {
                        id: "activity".to_string(),
                        label: "Activity".to_string(),
                        icon: None,
                        content: rsx! { p { "The active id is a controlled prop." } },
                    },
                    SimpleTabItem {
                        id: "settings".to_string(),
                        label: "Settings".to_string(),
                        icon: None,
                        content: rsx! { p { "Changing tabs only emits the new id." } },
                    },
                ],
            }
            span { style: "font-size: var(--met-font-size-sm); color: var(--met-muted);", "active: {active()}" }
        }
    }
}

/// Size variants for the icon and text controls are visible here.
#[component]
pub fn SizeVariantsDemo() -> Element {
    rsx! {
        div {
            "data-met-showcase-component": "size-variants",
            HStack { gap: "var(--met-space-md)".to_string(),
                TextInput { value: "Small".to_string(), size: Size::Sm }
                TextInput { value: "Medium".to_string(), size: Size::Md }
                TextInput { value: "Large".to_string(), size: Size::Lg }
            }
        }
    }
}

/// The self-contained theme switcher wrapper.
#[component]
pub fn ThemeSwitcherDemo() -> Element {
    rsx! {
        div {
            "data-met-showcase-component": "theme-switcher",
            ThemeSwitcher {}
        }
    }
}
