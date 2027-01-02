use rat_agenda::{Action as AgendaAction, ViewMode, handle_action as agenda_handle_action};
use rat_datepicker::{
    CalendarAction, TimeAction, calendar::handle_calendar_action, time_input::handle_time_action,
};
use rat_outline::{Action as OutlineAction, handle_action as outline_handle_action};
use rat_spreadsheet::{Action as SheetAction, Spreadsheet, handle_action};
use rat_widgets::Notification;
use ratcore::terminal_ide_kit::{IdeAdapterSet, IdeShellConfig};

use crate::application::{KeyCode, KeyModifiers};
use crate::tab_shell;
use crate::tabs::{sheet_block, tree_pane_height};
use crate::terminal_ide::{
    TERMINAL_IDE_OPEN_ACTION, TERMINAL_IDE_PALETTE_ACTION, TERMINAL_IDE_PREVIEW_ACTION,
    TERMINAL_IDE_SAVE_ACTION, TERMINAL_IDE_TEST_ACTION, TREE_RENAME_ACTION, TerminalIdeInteraction,
    apply_terminal_ide_action, build_terminal_ide_showcase_model, terminal_ide_key_interaction,
};
use crate::tiler;

use super::{App, SHEET_GRID_TARGET_ID};

impl App {
    pub(crate) fn handle_key(
        &mut self,
        code: KeyCode,
        modifiers: KeyModifiers,
        logical_stroke: &ratcore::action_registry::LogicalKeystroke,
        observed_at: std::time::Instant,
    ) {
        self.last_key = format!("{code:?}");

        if self.handle_catalog_stroke(logical_stroke) {
            return;
        }

        // Global: Ctrl+q always quits
        if code == KeyCode::Char('q') && modifiers.contains(KeyModifiers::CONTROL) {
            self.running = false;
            return;
        }

        // Ctrl+Left/Right switch tabs
        if modifiers.contains(KeyModifiers::CONTROL) {
            match code {
                KeyCode::Left => {
                    self.tab_bar.select_prev();
                    self.focus = 0;
                    self.after_tab_change();
                    return;
                }
                KeyCode::Right => {
                    self.tab_bar.select_next();
                    self.focus = 0;
                    self.after_tab_change();
                    return;
                }
                _ => {}
            }
        }

        if self.tab_bar.active_index() == tab_shell::TERMINAL_IDE_TAB_INDEX
            && self.handle_terminal_ide_key(code, modifiers)
        {
            return;
        }

        #[cfg(feature = "typst")]
        if self.tab_bar.active_index() == tab_shell::TYPST_TAB_INDEX && self.handle_typst_key(code)
        {
            return;
        }

        match code {
            // Tab / Shift+Tab cycle focus within the current tab
            KeyCode::Tab if modifiers.contains(KeyModifiers::SHIFT) => {
                let count = self.focusable_count();
                if count > 1 {
                    self.focus = if self.focus == 0 {
                        count - 1
                    } else {
                        self.focus - 1
                    };
                }
            }
            KeyCode::Tab => {
                let count = self.focusable_count();
                if count > 1 {
                    self.focus = (self.focus + 1) % count;
                }
            }
            KeyCode::BackTab => {
                let count = self.focusable_count();
                if count > 1 {
                    self.focus = if self.focus == 0 {
                        count - 1
                    } else {
                        self.focus - 1
                    };
                }
            }
            _ => self.handle_tab_key(code, modifiers, logical_stroke, observed_at),
        }
    }

    fn handle_catalog_stroke(
        &mut self,
        stroke: &ratcore::action_registry::LogicalKeystroke,
    ) -> bool {
        match self.catalog_input.push_stroke(stroke) {
            ratcore::action_registry::CatalogInputOutcome::Invoked { action_id, .. } => {
                self.apply_catalog_action(action_id.as_str());
                true
            }
            ratcore::action_registry::CatalogInputOutcome::Pending(_) => true,
            _ => false,
        }
    }

    fn apply_catalog_action(&mut self, action_id: &str) {
        match action_id {
            TERMINAL_IDE_SAVE_ACTION => {
                self.terminal_ide_state.task_status = "workspace saved".to_string();
            }
            TREE_RENAME_ACTION => {
                self.terminal_ide_state.task_status = "tree rename requested".to_string();
            }
            TERMINAL_IDE_OPEN_ACTION
            | TERMINAL_IDE_PALETTE_ACTION
            | TERMINAL_IDE_TEST_ACTION
            | TERMINAL_IDE_PREVIEW_ACTION => {
                let interaction = match action_id {
                    TERMINAL_IDE_OPEN_ACTION => TerminalIdeInteraction::OpenSelectedFile,
                    TERMINAL_IDE_PALETTE_ACTION => TerminalIdeInteraction::OpenCommandPalette,
                    TERMINAL_IDE_TEST_ACTION => TerminalIdeInteraction::RunFocusedTests,
                    _ => TerminalIdeInteraction::TogglePreview,
                };
                let model = build_terminal_ide_showcase_model(
                    IdeShellConfig::default(),
                    IdeAdapterSet::all_available(),
                );
                self.terminal_ide_state =
                    apply_terminal_ide_action(&self.terminal_ide_state, &model, interaction);
            }
            _ => {}
        }
    }

    fn handle_tab_key(
        &mut self,
        code: KeyCode,
        modifiers: KeyModifiers,
        logical_stroke: &ratcore::action_registry::LogicalKeystroke,
        observed_at: std::time::Instant,
    ) {
        match tab_shell::key_route_for_index(self.tab_bar.active_index()) {
            tab_shell::TabKeyRoute::Widgets => self.handle_widgets_key(code, observed_at),
            tab_shell::TabKeyRoute::Inputs => self.handle_inputs_key(code),
            tab_shell::TabKeyRoute::Table => self.handle_table_key(code),
            tab_shell::TabKeyRoute::Spreadsheet => self.handle_sheet_key(code, modifiers),
            tab_shell::TabKeyRoute::Editor => self.handle_editor_key(code),
            tab_shell::TabKeyRoute::Dialogs => self.handle_dialogs_key(code),
            tab_shell::TabKeyRoute::Tree => self.handle_tree_key(logical_stroke),
            tab_shell::TabKeyRoute::Tiler => tiler::handle_tiler_key(self, code),
            tab_shell::TabKeyRoute::Outline => self.handle_outline_key(code),
            tab_shell::TabKeyRoute::Agenda => self.handle_agenda_key(code),
            tab_shell::TabKeyRoute::DatePicker => self.handle_datepicker_key(code),
            tab_shell::TabKeyRoute::TerminalIde => {
                self.handle_terminal_ide_key(code, modifiers);
            }
            tab_shell::TabKeyRoute::Noop => {}
        }
    }

    fn handle_terminal_ide_key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> bool {
        let model = build_terminal_ide_showcase_model(
            IdeShellConfig::default(),
            IdeAdapterSet::all_available(),
        );
        let interaction =
            terminal_ide_key_interaction(self.terminal_ide_state.focus, code, modifiers);
        let Some(interaction) = interaction else {
            return false;
        };
        self.terminal_ide_state =
            apply_terminal_ide_action(&self.terminal_ide_state, &model, interaction);
        true
    }

    #[cfg(feature = "typst")]
    fn handle_typst_key(&mut self, code: KeyCode) -> bool {
        match code {
            KeyCode::Left | KeyCode::PageUp | KeyCode::Char('p') => self.typst.previous_page(),
            KeyCode::Right | KeyCode::PageDown | KeyCode::Char('n') => self.typst.next_page(),
            KeyCode::Char('r') | KeyCode::Char('R') => self.typst.refresh(),
            KeyCode::Char('1') => self.typst.set_protocol(rat_typst::ImageProtocol::Kitty),
            KeyCode::Char('2') => self.typst.set_protocol(rat_typst::ImageProtocol::Iterm2),
            KeyCode::Char('3') => self.typst.set_protocol(rat_typst::ImageProtocol::Sixel),
            KeyCode::Char('4') => self.typst.set_protocol(rat_typst::ImageProtocol::None),
            _ => return false,
        }
        true
    }

    fn handle_widgets_key(&mut self, code: KeyCode, observed_at: std::time::Instant) {
        let observed_at = self.notification_moment(observed_at);
        match code {
            KeyCode::Char('n') => {
                let msgs = ["File saved", "Build complete", "3 tests passed"];
                let msg = msgs[self.tick as usize % msgs.len()];
                self.notifications
                    .push(Notification::info_at(msg, observed_at));
                return;
            }
            KeyCode::Char('w') => {
                self.notifications.push(Notification::warning_at(
                    "Disk space running low",
                    observed_at,
                ));
                return;
            }
            KeyCode::Char('e') => {
                self.notifications
                    .push(Notification::error_at("Connection refused", observed_at));
                return;
            }
            _ => {}
        }

        match self.focus {
            0 => match code {
                KeyCode::Left => self.slider_val = (self.slider_val - 0.05).max(0.0),
                KeyCode::Right => self.slider_val = (self.slider_val + 0.05).min(1.0),
                _ => {}
            },
            1 => match code {
                KeyCode::Left => self.cycle_loader_preset(false),
                KeyCode::Right => self.cycle_loader_preset(true),
                KeyCode::Up => self.adjust_loader_interval(true),
                KeyCode::Down => self.adjust_loader_interval(false),
                KeyCode::Char('r') => {
                    self.loader_reversed = !self.loader_reversed;
                    self.loader.reset();
                }
                _ => {}
            },
            2 => match code {
                KeyCode::Up => self.scrollable.move_up(),
                KeyCode::Down => self.scrollable.move_down(),
                _ => {}
            },
            3 => match code {
                KeyCode::Up => self.grid.move_up(),
                KeyCode::Down => self.grid.move_down(),
                KeyCode::Left => self.grid.move_left(),
                KeyCode::Right => self.grid.move_right(),
                _ => {}
            },
            _ => {}
        }
    }

    fn handle_inputs_key(&mut self, code: KeyCode) {
        match self.focus {
            0 => match code {
                KeyCode::Char(c) => self.text_input.type_char(c),
                KeyCode::Backspace => self.text_input.backspace(),
                KeyCode::Delete => self.text_input.delete(),
                KeyCode::Left => self.text_input.move_left(),
                KeyCode::Right => self.text_input.move_right(),
                KeyCode::Home => self.text_input.move_home(),
                KeyCode::End => self.text_input.move_end(),
                _ => {}
            },
            1 => match code {
                KeyCode::Up => self.select_list.move_up(),
                KeyCode::Down => self.select_list.move_down(),
                _ => {}
            },
            _ => {}
        }
    }

    fn handle_table_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Up => self.data_table.select_prev(),
            KeyCode::Down => self.data_table.select_next(),
            KeyCode::Left => self.data_table.scroll_left(),
            KeyCode::Right => self.data_table.scroll_right(),
            KeyCode::Home => self.data_table.select_first(),
            KeyCode::End => self.data_table.select_last(),
            _ => {}
        }
    }

    fn handle_sheet_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        let action = match code {
            KeyCode::Up => Some(SheetAction::MoveUp),
            KeyCode::Down => Some(SheetAction::MoveDown),
            KeyCode::Left if !self.sheet_state.edit.editing => Some(SheetAction::MoveLeft),
            KeyCode::Right if !self.sheet_state.edit.editing => Some(SheetAction::MoveRight),
            KeyCode::Left if self.sheet_state.edit.editing => Some(SheetAction::EditCursorLeft),
            KeyCode::Right if self.sheet_state.edit.editing => Some(SheetAction::EditCursorRight),
            KeyCode::Home if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::MoveHomeAll)
            }
            KeyCode::End if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::MoveEndAll)
            }
            KeyCode::Home => Some(SheetAction::MoveHome),
            KeyCode::End => Some(SheetAction::MoveEnd),
            KeyCode::PageUp => Some(SheetAction::PageUp),
            KeyCode::PageDown => Some(SheetAction::PageDown),
            KeyCode::Enter if self.sheet_state.edit.editing => Some(SheetAction::CommitEdit),
            KeyCode::Enter => Some(SheetAction::EnterEdit(None)),
            KeyCode::Esc => Some(SheetAction::CancelEdit),
            KeyCode::Backspace if self.sheet_state.edit.editing => Some(SheetAction::Backspace),
            KeyCode::Delete if self.sheet_state.edit.editing => Some(SheetAction::Delete),
            KeyCode::Delete => Some(SheetAction::DeleteContent),
            KeyCode::Char('z') if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::Undo)
            }
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::Copy)
            }
            KeyCode::Char('v') if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::Paste)
            }
            KeyCode::Char(c) => {
                if self.sheet_state.edit.editing {
                    Some(SheetAction::TypeChar(c))
                } else {
                    Some(SheetAction::EnterEdit(Some(c)))
                }
            }
            _ => None,
        };
        if let Some(a) = action {
            self.report_sheet_viewport();
            handle_action(&mut self.sheet_state, a, &mut self.sheet_clip);
        }
    }

    /// Reports the sheet pane's page extent from the last committed surface, so
    /// page navigation uses the width and height the paint actually had.
    fn report_sheet_viewport(&mut self) {
        let Some(area) = self.interaction.target_bounds(SHEET_GRID_TARGET_ID) else {
            return;
        };
        let widget = Spreadsheet::new().block(sheet_block());
        let (visible_cols, visible_rows) = widget.visible_extent(area, &self.sheet_state);
        self.sheet_state.scroll.visible_cols = visible_cols;
        self.sheet_state.scroll.visible_rows = visible_rows;
    }

    fn handle_editor_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char(c) => self.editor.insert_char(c),
            KeyCode::Enter => self.editor.insert_char('\n'),
            KeyCode::Backspace => self.editor.delete_back(),
            KeyCode::Delete => self.editor.delete_forward(),
            KeyCode::Left => self.editor.move_left(),
            KeyCode::Right => self.editor.move_right(),
            KeyCode::Up => self.editor.history_up(),
            KeyCode::Down => self.editor.history_down(),
            KeyCode::Home => self.editor.move_home(),
            KeyCode::End => self.editor.move_end(),
            _ => {}
        }
    }

    pub(crate) fn handle_tree_key(
        &mut self,
        logical_stroke: &ratcore::action_registry::LogicalKeystroke,
    ) {
        if let Some(action) = self.rat_tree_keymap.resolve(&(), logical_stroke) {
            self.rat_tree_state
                .apply(action, &self.rat_tree_data, tree_pane_height(self.viewport));
        }
    }

    fn handle_dialogs_key(&mut self, code: KeyCode) {
        match self.focus {
            0 => match code {
                KeyCode::Left | KeyCode::Right => self.confirm.toggle(),
                _ => {}
            },
            1 => match code {
                KeyCode::Char(c) => self.input_dialog.type_char(c),
                KeyCode::Backspace => self.input_dialog.backspace(),
                _ => {}
            },
            2 => match code {
                KeyCode::Up => self.tree_view.move_up(),
                KeyCode::Down => self.tree_view.move_down(),
                _ => {}
            },
            _ => {}
        }
    }

    fn handle_outline_key(&mut self, code: KeyCode) {
        let action = match code {
            KeyCode::Char(c) => OutlineAction::InsertChar(c),
            KeyCode::Enter => OutlineAction::InsertChar('\n'),
            KeyCode::Backspace => OutlineAction::DeleteBack,
            KeyCode::Delete => OutlineAction::DeleteForward,
            KeyCode::Left => OutlineAction::MoveLeft,
            KeyCode::Right => OutlineAction::MoveRight,
            KeyCode::Up => OutlineAction::MoveUp,
            KeyCode::Down => OutlineAction::MoveDown,
            KeyCode::Home => OutlineAction::MoveHome,
            KeyCode::End => OutlineAction::MoveEnd,
            KeyCode::F(5) => OutlineAction::CycleVisibility,
            KeyCode::F(6) => OutlineAction::CycleTodo,
            KeyCode::F(7) => OutlineAction::Promote,
            KeyCode::F(8) => OutlineAction::Demote,
            KeyCode::F(9) => OutlineAction::FoldAll,
            KeyCode::F(10) => OutlineAction::UnfoldAll,
            KeyCode::F(11) => OutlineAction::MoveSubtreeUp,
            KeyCode::F(12) => OutlineAction::MoveSubtreeDown,
            _ => return,
        };
        outline_handle_action(&mut self.outline_state, action);
    }

    fn handle_agenda_key(&mut self, code: KeyCode) {
        let action = match code {
            KeyCode::Left => AgendaAction::PrevDay,
            KeyCode::Right => AgendaAction::NextDay,
            KeyCode::Up => AgendaAction::SelectPrevItem,
            KeyCode::Down => AgendaAction::SelectNextItem,
            KeyCode::Char('[') => AgendaAction::PrevWeek,
            KeyCode::Char(']') => AgendaAction::NextWeek,
            KeyCode::Char('{') => AgendaAction::PrevMonth,
            KeyCode::Char('}') => AgendaAction::NextMonth,
            KeyCode::Char('d') => AgendaAction::SwitchView(ViewMode::Day),
            KeyCode::Char('w') => AgendaAction::SwitchView(ViewMode::Week),
            KeyCode::Char('m') => AgendaAction::SwitchView(ViewMode::Month),
            _ => return,
        };
        let result = agenda_handle_action(&mut self.agenda_state, action);
        if result == rat_agenda::ActionResult::NeedsRefresh {
            self.agenda_state
                .refresh(&self.agenda_items)
                .expect("showcase agenda range is valid");
        }
    }

    fn handle_datepicker_key(&mut self, code: KeyCode) {
        match self.focus {
            0 => {
                let action = match code {
                    KeyCode::Left => CalendarAction::PrevDay,
                    KeyCode::Right => CalendarAction::NextDay,
                    KeyCode::Up => CalendarAction::PrevWeek,
                    KeyCode::Down => CalendarAction::NextWeek,
                    KeyCode::Char('[') => CalendarAction::PrevMonth,
                    KeyCode::Char(']') => CalendarAction::NextMonth,
                    _ => return,
                };
                handle_calendar_action(&mut self.calendar_state, action);
            }
            1 => {
                let action = match code {
                    KeyCode::Up => TimeAction::Increment,
                    KeyCode::Down => TimeAction::Decrement,
                    KeyCode::Left | KeyCode::BackTab => TimeAction::PrevField,
                    KeyCode::Right | KeyCode::Tab => TimeAction::NextField,
                    KeyCode::Char(c) if c.is_ascii_digit() => TimeAction::Digit(c as u8 - b'0'),
                    _ => return,
                };
                handle_time_action(&mut self.time_state, action);
            }
            _ => {}
        }
    }
}
