//! Keyboard shortcuts overlay.
//!
//! Data-driven modal that displays keyboard shortcuts organized by section.
//! Supply custom sections or use the default set.

use dioxus::prelude::*;

const SHORTCUTS_BACKDROP_CLASS: &str = "met-shortcuts-backdrop";
const SHORTCUTS_PANEL_CLASS: &str = "met-shortcuts-panel";
const SHORTCUTS_HEADER_CLASS: &str = "met-shortcuts-header";
const SHORTCUTS_HINT_CLASS: &str = "met-shortcuts-hint";
const SHORTCUTS_CLOSE_CLASS: &str = "met-shortcuts-close";
const SHORTCUTS_BODY_CLASS: &str = "met-shortcuts-body";
const SHORTCUTS_SECTION_CLASS: &str = "met-shortcuts-section";
const SHORTCUTS_ROW_CLASS: &str = "met-shortcuts-row";
const SHORTCUTS_KEY_CLASS: &str = "met-shortcuts-key";
const SHORTCUTS_DESC_CLASS: &str = "met-shortcuts-desc";
const DEFAULT_CLOSE_HINT: &str = "Click outside or press Escape to close";
const CLOSE_LABEL: &str = "×";

/// A single keyboard shortcut.
#[derive(Clone, Debug, PartialEq)]
pub struct Shortcut {
    /// Key combination (e.g. "Ctrl+C", "Arrow Keys")
    pub key: String,
    /// What the shortcut does
    pub description: String,
}

impl Shortcut {
    pub fn new(key: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            description: description.into(),
        }
    }
}

/// A group of related shortcuts.
#[derive(Clone, Debug, PartialEq)]
pub struct ShortcutSection {
    pub title: String,
    pub shortcuts: Vec<Shortcut>,
}

impl ShortcutSection {
    pub fn new(title: impl Into<String>, shortcuts: Vec<Shortcut>) -> Self {
        Self {
            title: title.into(),
            shortcuts,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutsOverlayClasses {
    pub backdrop: String,
    pub panel: String,
    pub header: String,
    pub hint: String,
    pub close: String,
    pub body: String,
    pub section: String,
    pub row: String,
    pub key: String,
    pub description: String,
}

impl Default for ShortcutsOverlayClasses {
    fn default() -> Self {
        Self {
            backdrop: SHORTCUTS_BACKDROP_CLASS.to_string(),
            panel: SHORTCUTS_PANEL_CLASS.to_string(),
            header: SHORTCUTS_HEADER_CLASS.to_string(),
            hint: SHORTCUTS_HINT_CLASS.to_string(),
            close: SHORTCUTS_CLOSE_CLASS.to_string(),
            body: SHORTCUTS_BODY_CLASS.to_string(),
            section: SHORTCUTS_SECTION_CLASS.to_string(),
            row: SHORTCUTS_ROW_CLASS.to_string(),
            key: SHORTCUTS_KEY_CLASS.to_string(),
            description: SHORTCUTS_DESC_CLASS.to_string(),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ShortcutsOverlayProps {
    /// Whether the overlay is visible
    pub visible: Signal<bool>,
    /// Called when the overlay should close
    #[props(default)]
    pub on_close: EventHandler<()>,
    /// Custom sections (defaults to data-table shortcuts if omitted)
    #[props(default)]
    pub sections: Option<Vec<ShortcutSection>>,
    /// Overlay title
    #[props(default = "Keyboard Shortcuts".to_string())]
    pub title: String,
    #[props(default)]
    pub class: String,
    /// Optional test ID for E2E testing.
    #[props(default)]
    pub testid: Option<&'static str>,
    /// Close hint shown in the header.
    #[props(default = DEFAULT_CLOSE_HINT.to_string())]
    pub close_hint: String,
    /// Class hooks for consumer compatibility.
    #[props(default)]
    pub classes: ShortcutsOverlayClasses,
}

/// Modal overlay displaying keyboard shortcuts.
#[component]
pub fn ShortcutsOverlay(props: ShortcutsOverlayProps) -> Element {
    // `autofocus` only runs on initial document load, not when this overlay is
    // mounted later. Focus the backdrop so its Escape handler is reachable.
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        if (props.visible)() {
            let _ = dioxus::document::eval("document.querySelector('.met-shortcuts-backdrop')?.focus();");
        }
    });

    if !(props.visible)() {
        return rsx! {};
    }

    let sections = props.sections.clone().unwrap_or_else(default_sections);
    let backdrop_class = shortcuts_backdrop_class(&props.class, &props.classes);

    rsx! {
        div {
            class: "{backdrop_class}",
            // Focusable so it receives the Escape the close hint advertises.
            tabindex: "0",
            autofocus: true,
            onclick: move |_| close_overlay(props.visible, props.on_close),
            onkeydown: move |event: KeyboardEvent| {
                if is_close_key(&event.key()) {
                    event.prevent_default();
                    event.stop_propagation();
                    close_overlay(props.visible, props.on_close);
                }
            },
            div {
                class: "{props.classes.panel}",
                "data-testid": props.testid.unwrap_or_default(),
                onclick: move |event| event.stop_propagation(),
                div { class: "{props.classes.header}",
                    h4 { "{props.title}" }
                    div {
                        style: "display: flex; align-items: center; gap: 8px;",
                        span { class: "{props.classes.hint}", "{props.close_hint}" }
                        button {
                            class: "{props.classes.close}",
                            onclick: move |_| close_overlay(props.visible, props.on_close),
                            {CLOSE_LABEL}
                        }
                    }
                }
                div { class: "{props.classes.body}",
                    for section in sections {
                        div { class: "{props.classes.section}",
                            h5 { "{section.title}" }
                            for shortcut in section.shortcuts {
                                div { class: "{props.classes.row}",
                                    span { class: "{props.classes.key}", "{shortcut.key}" }
                                    span { class: "{props.classes.description}", "{shortcut.description}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Closes the overlay on the caller's behalf: hides it and tells the caller.
///
/// The component owns its close behaviour, so it hides itself rather than relying on the
/// caller's `on_close` (which defaults to doing nothing) to flip `visible`.
fn close_overlay(mut visible: Signal<bool>, on_close: EventHandler<()>) {
    visible.set(false);
    on_close.call(());
}

/// Whether a key press asks the overlay to close.
fn is_close_key(key: &Key) -> bool {
    matches!(key, Key::Escape)
}

const NAVIGATION_SHORTCUTS: &[(&str, &str)] = &[
    ("Arrow Keys", "Move selection"),
    ("Home/End", "Start/End of row"),
    ("Page Up/Down", "Jump 10 rows"),
    ("Ctrl+Home/End", "First/Last cell"),
];

const SELECTION_SHORTCUTS: &[(&str, &str)] = &[
    ("Enter", "Select cell"),
    ("Shift+Space", "Select column"),
    ("Ctrl+Shift+Space", "Select row"),
    ("Ctrl+A", "Select all"),
    ("Ctrl+Enter", "Add to selection"),
    ("Shift+Enter", "Range selection"),
    ("v", "Enter visual mode"),
    ("Escape", "Exit mode/Clear"),
];

const VISUAL_MODE_SHORTCUTS: &[(&str, &str)] = &[
    ("v", "Enter visual mode"),
    ("Escape", "Exit visual mode"),
    ("x", "Select column"),
    ("X", "Extend line below"),
    ("Alt+x", "Select line"),
    ("w", "Select word/cell"),
    ("0", "Go to line start"),
    ("$", "Go to line end"),
];

const MOUSE_SELECTION_SHORTCUTS: &[(&str, &str)] =
    &[("Ctrl+Click", "Add/remove cell"), ("Shift+Click", "Select range")];

const COPY_SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+C", "Copy cell"),
    ("Ctrl+Shift+C", "Copy column"),
    ("Ctrl+Alt+C", "Copy row"),
];

const SEARCH_SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+F", "Open search"),
    ("F3", "Next result"),
    ("Shift+F3", "Previous result"),
    ("Escape", "Close search"),
];

const COLUMN_NAVIGATION_SHORTCUTS: &[(&str, &str)] = &[
    ("Tab", "Next column"),
    ("Shift+Tab", "Previous column"),
    ("Ctrl+Left", "First column"),
    ("Ctrl+Right", "Last column"),
];

const EXPORT_SHORTCUTS: &[(&str, &str)] = &[("Ctrl+H", "Export shortcuts reference")];

fn shortcuts_backdrop_class(extra_class: &str, classes: &ShortcutsOverlayClasses) -> String {
    join_classes(&[&classes.backdrop, extra_class])
}

fn shortcut_section(title: &str, shortcuts: &[(&str, &str)]) -> ShortcutSection {
    ShortcutSection::new(title, shortcuts.iter().map(|(key, description)| Shortcut::new(*key, *description)).collect())
}

/// Default keyboard shortcuts for data table applications.
pub fn default_sections() -> Vec<ShortcutSection> {
    vec![
        shortcut_section("Navigation", NAVIGATION_SHORTCUTS),
        shortcut_section("Selection", SELECTION_SHORTCUTS),
        shortcut_section("Visual Mode (Helix-style)", VISUAL_MODE_SHORTCUTS),
        shortcut_section("Mouse Selection", MOUSE_SELECTION_SHORTCUTS),
        shortcut_section("Copy (Column-Focused)", COPY_SHORTCUTS),
        shortcut_section("Search", SEARCH_SHORTCUTS),
        shortcut_section("Column Navigation", COLUMN_NAVIGATION_SHORTCUTS),
        shortcut_section("Export", EXPORT_SHORTCUTS),
    ]
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    const EXTRA_CLASS: &str = "consumer-shortcuts";
    const DEFAULT_SECTION_COUNT: usize = 8;
    const NAVIGATION_SHORTCUT_COUNT: usize = 4;

    #[test]
    fn shortcuts_backdrop_class_includes_extra_class() {
        let classes = shortcuts_backdrop_class(EXTRA_CLASS, &ShortcutsOverlayClasses::default());

        assert_eq!(classes, "met-shortcuts-backdrop consumer-shortcuts");
    }

    #[test]
    fn shortcuts_backdrop_class_omits_empty_extra_class() {
        let classes = shortcuts_backdrop_class("", &ShortcutsOverlayClasses::default());

        assert_eq!(classes, "met-shortcuts-backdrop");
    }

    #[test]
    fn default_sections_preserve_data_table_shortcuts() {
        let sections = default_sections();

        assert_eq!(sections.len(), DEFAULT_SECTION_COUNT);
        assert_eq!(sections[0].title, "Navigation");
        assert_eq!(sections[0].shortcuts.len(), NAVIGATION_SHORTCUT_COUNT);
        assert_eq!(sections[0].shortcuts[0].key, "Arrow Keys");
    }

    thread_local! {
        static VISIBLE: RefCell<Option<Signal<bool>>> = const { RefCell::new(None) };
        static CLOSE_CALLS: RefCell<u32> = const { RefCell::new(0) };
    }

    fn open_overlay() -> Element {
        let visible = use_signal(|| true);
        VISIBLE.with(|slot| *slot.borrow_mut() = Some(visible));
        rsx! { ShortcutsOverlay { visible } }
    }

    #[test]
    fn escape_closes_the_overlay_and_other_keys_do_not() {
        assert!(is_close_key(&Key::Escape));
        assert!(!is_close_key(&Key::Enter));
        assert!(!is_close_key(&Key::Character("x".to_string())));
    }

    #[test]
    fn the_overlay_listens_for_keys_so_the_advertised_escape_can_close_it() {
        let mut dom = VirtualDom::new(open_overlay);

        let mutations = dom.rebuild_to_vec();

        assert!(format!("{:?}", mutations.edits).contains("keydown"), "{:?}", mutations.edits);
    }

    #[test]
    fn closing_hides_the_overlay_itself_and_notifies_the_caller() {
        CLOSE_CALLS.with(|calls| *calls.borrow_mut() = 0);
        let mut dom = VirtualDom::new(open_overlay);
        dom.rebuild_in_place();
        let visible = VISIBLE.with(|slot| slot.borrow().expect("overlay mounted"));
        assert!((visible)());

        dom.in_scope(ScopeId::APP, || {
            let on_close = EventHandler::new(|()| CLOSE_CALLS.with(|calls| *calls.borrow_mut() += 1));
            close_overlay(visible, on_close);
        });

        assert!(!(visible)());
        assert_eq!(CLOSE_CALLS.with(|calls| *calls.borrow()), 1);
    }
}
