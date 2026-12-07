//! Canonical Workbench command catalog and logical binding table.
//!
//! Shells normalize physical events into [`SurfaceKey`] values and call
//! [`resolve_binding`]. They never select a command or inspect modifiers
//! themselves. Palette rows and shortcut help read this same catalog.

use ratcore::action_registry::ActionId;

use crate::message::{KeyModifier, SurfaceKey, SurfaceKeyCode};

/// A semantic Workbench action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkbenchAction {
    /// Move the focused panel forward.
    PanelNext,
    /// Move the focused panel backward.
    PanelPrevious,
    /// Move the active cursor to the next row.
    MoveNext,
    /// Move the active cursor to the previous row.
    MovePrevious,
    /// Move to the first row.
    MoveFirst,
    /// Move to the last row.
    MoveLast,
    /// Move one page toward the end.
    PageNext,
    /// Move one page toward the start.
    PagePrevious,
    /// Activate the focused row, palette item, or dialog control.
    Activate,
    /// Cancel, close, or clear according to the current focus.
    Cancel,
    /// Toggle an expansion in the tree.
    Toggle,
    /// Begin query input.
    QueryBegin,
    /// Remove one character from the active text input.
    Backspace,
    /// Remove the next character from the active text input.
    Delete,
    /// Open the command palette.
    PaletteOpen,
    /// Cycle the theme.
    ThemeNext,
    /// Toggle the docking orientation.
    DockToggle,
}

impl WorkbenchAction {
    /// Stable action identity.
    #[must_use]
    pub const fn action_id(self) -> &'static str {
        match self {
            Self::PanelNext => "workbench.focus.next",
            Self::PanelPrevious => "workbench.focus.previous",
            Self::MoveNext => "workbench.move.next",
            Self::MovePrevious => "workbench.move.previous",
            Self::MoveFirst => "workbench.move.first",
            Self::MoveLast => "workbench.move.last",
            Self::PageNext => "workbench.page.next",
            Self::PagePrevious => "workbench.page.previous",
            Self::Activate => "workbench.activate",
            Self::Cancel => "workbench.cancel",
            Self::Toggle => "workbench.toggle",
            Self::QueryBegin => "workbench.query.begin",
            Self::Backspace => "workbench.text.backspace",
            Self::Delete => "workbench.text.delete",
            Self::PaletteOpen => "workbench.palette.open",
            Self::ThemeNext => "workbench.theme.next",
            Self::DockToggle => "workbench.dock.toggle",
        }
    }
}

/// A palette command the model executes without shell authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkbenchCommand {
    /// Cycle the theme.
    CycleTheme,
    /// Open the rename dialog for the selected record.
    OpenDialog,
    /// Toggle the docking orientation.
    ToggleDock,
    /// Clear the active query.
    ClearQuery,
    /// Expand every tree area.
    ExpandAll,
    /// Collapse every tree area.
    CollapseAll,
    /// Move the table cursor to the first visible record.
    FirstRecord,
    /// Export the message log through the shell.
    ExportReceipt,
}

impl WorkbenchCommand {
    /// Returns the stable action identity.
    #[must_use]
    pub const fn action_id(self) -> &'static str {
        match self {
            Self::CycleTheme => "workbench.command.theme-cycle",
            Self::OpenDialog => "workbench.command.dialog-open",
            Self::ToggleDock => "workbench.command.dock-toggle",
            Self::ClearQuery => "workbench.command.query-clear",
            Self::ExpandAll => "workbench.command.tree-expand-all",
            Self::CollapseAll => "workbench.command.tree-collapse-all",
            Self::FirstRecord => "workbench.command.table-first",
            Self::ExportReceipt => "workbench.command.export-receipt",
        }
    }

    /// Resolves a palette action identity.
    #[must_use]
    pub fn from_action_id(action_id: &ActionId) -> Option<Self> {
        match action_id.as_str() {
            "workbench.command.theme-cycle" => Some(Self::CycleTheme),
            "workbench.command.dialog-open" => Some(Self::OpenDialog),
            "workbench.command.dock-toggle" => Some(Self::ToggleDock),
            "workbench.command.query-clear" => Some(Self::ClearQuery),
            "workbench.command.tree-expand-all" => Some(Self::ExpandAll),
            "workbench.command.tree-collapse-all" => Some(Self::CollapseAll),
            "workbench.command.table-first" => Some(Self::FirstRecord),
            "workbench.command.export-receipt" => Some(Self::ExportReceipt),
            _ => None,
        }
    }
}

/// One palette command catalog entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandSpec {
    /// Command value.
    pub command: WorkbenchCommand,
    /// Display label.
    pub label: &'static str,
    /// Palette category.
    pub category: &'static str,
}

/// Canonical palette commands in deterministic order.
pub const COMMANDS: [CommandSpec; 8] = [
    CommandSpec {
        command: WorkbenchCommand::CycleTheme,
        label: "Theme: cycle",
        category: "Appearance",
    },
    CommandSpec {
        command: WorkbenchCommand::OpenDialog,
        label: "Record: rename",
        category: "Records",
    },
    CommandSpec {
        command: WorkbenchCommand::ToggleDock,
        label: "Layout: toggle orientation",
        category: "Layout",
    },
    CommandSpec {
        command: WorkbenchCommand::ClearQuery,
        label: "Query: clear",
        category: "Records",
    },
    CommandSpec {
        command: WorkbenchCommand::ExpandAll,
        label: "Tree: expand all",
        category: "Navigator",
    },
    CommandSpec {
        command: WorkbenchCommand::CollapseAll,
        label: "Tree: collapse all",
        category: "Navigator",
    },
    CommandSpec {
        command: WorkbenchCommand::FirstRecord,
        label: "Record: first",
        category: "Records",
    },
    CommandSpec {
        command: WorkbenchCommand::ExportReceipt,
        label: "Session: export receipt",
        category: "Session",
    },
];

/// One logical binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingSpec {
    /// Action bound to the stroke.
    pub action: WorkbenchAction,
    /// Canonical stroke.
    pub key: SurfaceKey,
}

/// Canonical single-stroke bindings.
///
/// The table is the only shortcut authority. UI strings are derived from the
/// same values through [`binding_hint`].
pub fn bindings() -> Vec<BindingSpec> {
    vec![
        BindingSpec {
            action: WorkbenchAction::PanelNext,
            key: SurfaceKey::plain(SurfaceKeyCode::Tab),
        },
        BindingSpec {
            action: WorkbenchAction::PanelPrevious,
            key: SurfaceKey::plain(SurfaceKeyCode::BackTab),
        },
        BindingSpec {
            action: WorkbenchAction::MoveNext,
            key: SurfaceKey::plain(SurfaceKeyCode::Down),
        },
        BindingSpec {
            action: WorkbenchAction::MoveNext,
            key: SurfaceKey::plain(SurfaceKeyCode::Right),
        },
        BindingSpec {
            action: WorkbenchAction::MovePrevious,
            key: SurfaceKey::plain(SurfaceKeyCode::Up),
        },
        BindingSpec {
            action: WorkbenchAction::MovePrevious,
            key: SurfaceKey::plain(SurfaceKeyCode::Left),
        },
        BindingSpec {
            action: WorkbenchAction::MoveFirst,
            key: SurfaceKey::plain(SurfaceKeyCode::Home),
        },
        BindingSpec {
            action: WorkbenchAction::MoveLast,
            key: SurfaceKey::plain(SurfaceKeyCode::End),
        },
        BindingSpec {
            action: WorkbenchAction::PageNext,
            key: SurfaceKey::plain(SurfaceKeyCode::PageDown),
        },
        BindingSpec {
            action: WorkbenchAction::PagePrevious,
            key: SurfaceKey::plain(SurfaceKeyCode::PageUp),
        },
        BindingSpec {
            action: WorkbenchAction::Activate,
            key: SurfaceKey::plain(SurfaceKeyCode::Enter),
        },
        BindingSpec {
            action: WorkbenchAction::Cancel,
            key: SurfaceKey::plain(SurfaceKeyCode::Escape),
        },
        BindingSpec {
            action: WorkbenchAction::Toggle,
            key: SurfaceKey::character(' '),
        },
        BindingSpec {
            action: WorkbenchAction::QueryBegin,
            key: SurfaceKey::character('/'),
        },
        BindingSpec {
            action: WorkbenchAction::Backspace,
            key: SurfaceKey::plain(SurfaceKeyCode::Backspace),
        },
        BindingSpec {
            action: WorkbenchAction::Delete,
            key: SurfaceKey::plain(SurfaceKeyCode::Delete),
        },
        BindingSpec {
            action: WorkbenchAction::PaletteOpen,
            key: SurfaceKey::new(
                SurfaceKeyCode::Character('p'),
                &[KeyModifier::Control],
            ),
        },
        BindingSpec {
            action: WorkbenchAction::ThemeNext,
            key: SurfaceKey::new(
                SurfaceKeyCode::Character('t'),
                &[KeyModifier::Control],
            ),
        },
        BindingSpec {
            action: WorkbenchAction::DockToggle,
            key: SurfaceKey::new(
                SurfaceKeyCode::Character('d'),
                &[KeyModifier::Control],
            ),
        },
    ]
}

/// Resolves one logical stroke to an action.
#[must_use]
pub fn resolve_binding(key: &SurfaceKey) -> Option<WorkbenchAction> {
    bindings()
        .into_iter()
        .find(|binding| &binding.key == key)
        .map(|binding| binding.action)
}

/// Returns the first canonical hint for an action, if bound.
#[must_use]
pub fn binding_hint(action: WorkbenchAction) -> Option<String> {
    bindings()
        .into_iter()
        .find(|binding| binding.action == action)
        .map(|binding| binding.key.encode())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_palette_command_has_a_unique_identity() {
        let mut ids = std::collections::BTreeSet::new();
        for spec in COMMANDS {
            assert!(ids.insert(spec.command.action_id()));
            assert_eq!(
                WorkbenchCommand::from_action_id(&ActionId::new(spec.command.action_id())),
                Some(spec.command)
            );
        }
    }

    #[test]
    fn bindings_resolve_to_exactly_one_action() {
        for key in [
            SurfaceKey::plain(SurfaceKeyCode::Enter),
            SurfaceKey::plain(SurfaceKeyCode::Tab),
            SurfaceKey::character('/'),
            SurfaceKey::new(SurfaceKeyCode::Character('p'), &[KeyModifier::Control]),
        ] {
            assert!(resolve_binding(&key).is_some(), "{}", key.encode());
        }
        assert_eq!(
            resolve_binding(&SurfaceKey::character('q')),
            None
        );
    }

    #[test]
    fn hints_are_derived_from_the_binding_table() {
        assert_eq!(
            binding_hint(WorkbenchAction::PaletteOpen).as_deref(),
            Some("ctrl+p")
        );
        assert_eq!(
            binding_hint(WorkbenchAction::MoveNext).as_deref(),
            Some("down")
        );
    }
}
