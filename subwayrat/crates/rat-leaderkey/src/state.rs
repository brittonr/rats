//! Leader-menu state over backend-neutral menu input.

use ratcore::action_registry::{KeyModifier, LogicalKey, LogicalKeystroke};
use ratcore::leaderkey::{self, LeaderAction, LeaderMenuDef, MenuInput};

/// Leader key menu state and navigation.
pub struct LeaderMenu<A> {
    pub(crate) inner: leaderkey::LeaderMenu<A>,
}

impl<A> LeaderMenu<A> {
    /// Wraps a Ratcore leader menu.
    pub(crate) fn from_core(inner: leaderkey::LeaderMenu<A>) -> Self {
        Self { inner }
    }

    /// Reports whether the overlay is visible.
    #[must_use]
    pub fn visible(&self) -> bool {
        self.inner.visible
    }

    /// Returns the root menu definition.
    #[must_use]
    pub fn root_def(&self) -> &LeaderMenuDef<A> {
        self.inner.root_def()
    }

    /// Returns all submenu definitions.
    #[must_use]
    pub fn submenu_defs(&self) -> &[LeaderMenuDef<A>] {
        self.inner.submenu_defs()
    }

    /// Returns the currently displayed menu level.
    #[must_use]
    pub fn current(&self) -> Option<&LeaderMenuDef<A>> {
        self.inner.current()
    }

    /// Returns the breadcrumb trail.
    #[must_use]
    pub fn breadcrumb(&self) -> &[String] {
        self.inner.breadcrumb()
    }

    /// Closes the menu.
    pub fn close(&mut self) {
        self.inner.close();
    }
}

impl<A: Clone> LeaderMenu<A> {
    /// Builds a menu from contributors.
    pub fn build(
        contributors: &[&dyn ratcore::leaderkey::MenuContributor<A>],
        hidden: &ratcore::leaderkey::HiddenSet,
    ) -> crate::builder::BuildResult<A> {
        crate::builder::build(contributors, hidden)
    }

    /// Opens the root level.
    pub fn open(&mut self) {
        self.inner.open();
    }

    /// Handles one feature-specific logical menu input.
    pub fn handle_input(&mut self, input: MenuInput) -> Option<LeaderAction<A>> {
        self.inner.handle_input(input)
    }

    /// Handles one accepted Ratcore logical stroke.
    ///
    /// Escape and unmodified/Shift character inputs are representable by the
    /// leader contract. Other modifiers and non-character keys become
    /// [`MenuInput::Other`] and never fabricate a menu character.
    pub fn handle_stroke(&mut self, stroke: &LogicalKeystroke) -> Option<LeaderAction<A>> {
        self.handle_input(menu_input_from_stroke(stroke))
    }
}

/// Projects one accepted logical stroke into the narrower leader-menu input.
#[must_use]
pub fn menu_input_from_stroke(stroke: &LogicalKeystroke) -> MenuInput {
    match (stroke.key(), stroke.modifiers()) {
        (LogicalKey::Escape, []) => MenuInput::Escape,
        (LogicalKey::Character(value), []) => MenuInput::Char(*value),
        (LogicalKey::Character(value), [KeyModifier::Shift]) => {
            MenuInput::Char(shifted_character(*value))
        }
        _ => MenuInput::Other,
    }
}

/// The character a Shift stroke types. Logical strokes keep the base letter
/// (`s` + Shift), but menu items are keyed by the typed character (`S`).
/// Characters whose uppercase is not a single character stay as they are.
fn shifted_character(value: char) -> char {
    let mut upper = value.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(shifted), None) => shifted,
        _ => value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::action_registry::{
        RendererKeyCapabilities, RendererKeyInput, normalize_renderer_key_input,
    };
    use ratcore::leaderkey::{LeaderMenuItem, MenuInput};

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Act {
        Save,
        Open,
    }

    fn make_menu() -> LeaderMenu<Act> {
        let root = LeaderMenuDef {
            label: "Leader".into(),
            items: vec![
                LeaderMenuItem {
                    key: 's',
                    label: "save".into(),
                    action: LeaderAction::Action(Act::Save),
                },
                LeaderMenuItem {
                    key: 'o',
                    label: "open".into(),
                    action: LeaderAction::Action(Act::Open),
                },
                LeaderMenuItem {
                    key: 'x',
                    label: "extra".into(),
                    action: LeaderAction::Submenu("extra".into()),
                },
            ],
        };
        let submenus = vec![LeaderMenuDef {
            label: "extra".into(),
            items: vec![LeaderMenuItem {
                key: 'a',
                label: "alpha".into(),
                action: LeaderAction::Command("/alpha".into()),
            }],
        }];
        LeaderMenu::from_core(ratcore::leaderkey::LeaderMenu::test_from_parts(
            root, submenus,
        ))
    }

    #[test]
    fn explicit_menu_input_preserves_open_close_and_submenu_behavior() {
        let mut menu = make_menu();
        menu.open();
        assert_eq!(
            menu.handle_input(MenuInput::Char('s')),
            Some(LeaderAction::Action(Act::Save))
        );
        assert!(!menu.visible());

        menu.open();
        assert_eq!(menu.handle_input(MenuInput::Char('x')), None);
        assert!(menu.visible());
        assert_eq!(
            menu.handle_input(MenuInput::Char('a')),
            Some(LeaderAction::Command("/alpha".into()))
        );

        menu.open();
        assert_eq!(menu.handle_input(MenuInput::Escape), None);
        assert!(!menu.visible());
    }

    #[test]
    fn equivalent_terminal_and_browser_strokes_drive_identical_menu_state() {
        let facts = RendererKeyInput::new("s", Vec::new());
        let terminal = normalize_renderer_key_input(&facts, &RendererKeyCapabilities::subwayrat())
            .expect("terminal stroke");
        let browser = normalize_renderer_key_input(&facts, &RendererKeyCapabilities::meteorite())
            .expect("browser stroke");
        let mut terminal_menu = make_menu();
        let mut browser_menu = make_menu();
        terminal_menu.open();
        browser_menu.open();

        assert_eq!(terminal, browser);
        assert_eq!(
            terminal_menu.handle_stroke(&terminal),
            browser_menu.handle_stroke(&browser)
        );
        assert_eq!(terminal_menu.visible(), browser_menu.visible());
    }

    #[test]
    fn unsupported_modified_and_non_character_strokes_become_other() {
        let control =
            LogicalKeystroke::try_new(LogicalKey::Character('s'), vec![KeyModifier::Control])
                .expect("valid control stroke");
        let arrow = LogicalKeystroke::try_new(LogicalKey::ArrowDown, Vec::new())
            .expect("valid arrow stroke");

        assert_eq!(menu_input_from_stroke(&control), MenuInput::Other);
        assert_eq!(menu_input_from_stroke(&arrow), MenuInput::Other);
    }

    #[test]
    fn shifted_letter_strokes_select_uppercase_menu_keys() {
        let root = LeaderMenuDef {
            label: "Leader".into(),
            items: vec![
                LeaderMenuItem {
                    key: 's',
                    label: "save".into(),
                    action: LeaderAction::Action(Act::Save),
                },
                LeaderMenuItem {
                    key: 'S',
                    label: "save all".into(),
                    action: LeaderAction::Action(Act::Open),
                },
            ],
        };
        let mut menu = LeaderMenu::from_core(ratcore::leaderkey::LeaderMenu::test_from_parts(
            root,
            Vec::new(),
        ));
        menu.open();
        // Adapters report Shift+S as the canonical stroke `s` + Shift.
        let shifted = normalize_renderer_key_input(
            &RendererKeyInput::new("S", vec!["Shift".to_string()]),
            &RendererKeyCapabilities::subwayrat(),
        )
        .expect("shifted stroke");

        assert_eq!(menu_input_from_stroke(&shifted), MenuInput::Char('S'));
        assert_eq!(
            menu.handle_stroke(&shifted),
            Some(LeaderAction::Action(Act::Open))
        );
    }
}
