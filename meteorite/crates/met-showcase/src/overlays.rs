//! Overlay components that the dialog/popover/context-menu sections did not cover.

use dioxus::prelude::*;
use met_layout::HStack;
use met_layout::VStack;
use met_leaderkey::HiddenSet;
use met_leaderkey::LeaderAction;
use met_leaderkey::LeaderKeyOverlay;
use met_leaderkey::LeaderMenu;
use met_leaderkey::MenuContribution;
use met_leaderkey::MenuPlacement;
use met_leaderkey::build_from_items;
use met_overlay::modal::Modal;
use met_overlay::modal::ModalContent;
use met_overlay::modal::ModalFooter;
use met_overlay::modal::ModalShell;
use met_overlay::modal::ModalTitle;
use met_overlay::shortcuts::ShortcutsOverlay;
use met_overlay::toast::ToastContainer;
use met_overlay::toast::ToastData;
use met_overlay::toast::ToastLevel;
use met_widgets::Button;

/// Action identity carried by the leader-menu demo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemoLeaderAction {
    Save,
    Open,
    ToggleTheme,
}

fn demo_menu() -> LeaderMenu<DemoLeaderAction> {
    let contributions = vec![
        MenuContribution {
            key: 's',
            label: "save file".to_string(),
            action: LeaderAction::Action(DemoLeaderAction::Save),
            placement: MenuPlacement::Root,
            priority: 10,
            source: "showcase".to_string(),
        },
        MenuContribution {
            key: 'o',
            label: "open file".to_string(),
            action: LeaderAction::Action(DemoLeaderAction::Open),
            placement: MenuPlacement::Root,
            priority: 10,
            source: "showcase".to_string(),
        },
        MenuContribution {
            key: 't',
            label: "theme".to_string(),
            action: LeaderAction::Submenu("theme".to_string()),
            placement: MenuPlacement::Root,
            priority: 10,
            source: "showcase".to_string(),
        },
        MenuContribution {
            key: 'd',
            label: "toggle dark mode".to_string(),
            action: LeaderAction::Action(DemoLeaderAction::ToggleTheme),
            placement: MenuPlacement::Submenu("theme".to_string()),
            priority: 10,
            source: "showcase".to_string(),
        },
    ];
    let (menu, _conflicts) = build_from_items(contributions, &HiddenSet::new());
    menu
}

/// The primitive-backed modal and the data-driven modal shell.
#[component]
pub fn ModalDemo() -> Element {
    let mut dialog_open = use_signal(|| false);
    let mut shell_open = use_signal(|| false);

    rsx! {
        div {
            "data-met-showcase-component": "modal",
            VStack {
                HStack {
                    Button { onclick: move |_| dialog_open.set(true), "Open Modal" }
                    Button { onclick: move |_| shell_open.set(true), "Open ModalShell" }
                }
                if dialog_open() {
                    Modal {
                        open: dialog_open(),
                        on_open_change: move |open| dialog_open.set(open),
                        ModalContent {
                            ModalTitle { "Modal" }
                            p { "Modal is the always-modal Dialog wrapper." }
                            Button { onclick: move |_| dialog_open.set(false), "Close" }
                        }
                    }
                }
                ModalShell {
                    open: shell_open(),
                    title: Some("Edit profile".to_string()),
                    onclose: move |_| shell_open.set(false),
                    p { "ModalShell is the data-driven compatibility modal." }
                    ModalFooter {
                        Button { onclick: move |_| shell_open.set(false), "Cancel" }
                        Button { onclick: move |_| shell_open.set(false), "Save" }
                    }
                }
            }
        }
    }
}

/// Shortcuts overlay with the default data-table shortcut sections.
#[component]
pub fn ShortcutsDemo() -> Element {
    let mut visible = use_signal(|| false);

    rsx! {
        div {
            "data-met-showcase-component": "shortcuts-overlay",
            VStack {
                Button { onclick: move |_| visible.set(true), "Show ShortcutsOverlay" }
                ShortcutsOverlay {
                    visible,
                    on_close: move |_| visible.set(false),
                }
            }
        }
    }
}

/// The toast container rendered directly with caller-owned toast data.
#[component]
pub fn ToastContainerDemo() -> Element {
    let mut toasts = use_signal(|| {
        vec![
            ToastData {
                id: 1,
                message: "Saved".to_string(),
                level: ToastLevel::Success,
                created_at_ms: 0,
                duration_ms: 5_000,
            },
            ToastData {
                id: 2,
                message: "Disk almost full".to_string(),
                level: ToastLevel::Warning,
                created_at_ms: 0,
                duration_ms: 5_000,
            },
        ]
    });

    rsx! {
        div {
            "data-met-showcase-component": "toast-container",
            ToastContainer {
                toasts: toasts(),
                on_dismiss: move |id| toasts.write().retain(|toast| toast.id != id),
            }
        }
    }
}

/// Leader-key popup over shared Ratcore menu state.
#[component]
pub fn LeaderKeyDemo() -> Element {
    let mut menu = use_signal(demo_menu);
    let mut last_action = use_signal(|| "none".to_string());

    rsx! {
        div {
            "data-met-showcase-component": "leader-key",
            VStack {
                HStack {
                    Button {
                        onclick: move |_| {
                            let mut next = demo_menu();
                            next.open();
                            menu.set(next);
                        },
                        "Open LeaderKeyOverlay"
                    }
                    span { "last action: {last_action()}" }
                }
                LeaderKeyOverlay {
                    menu,
                    on_action: move |action: LeaderAction<DemoLeaderAction>| {
                        last_action.set(format!("{action:?}"));
                    },
                }
            }
        }
    }
}
