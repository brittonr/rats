use rat_spreadsheet::{Action as SheetAction, Spreadsheet, handle_action};
use ratatui::layout::Rect;

use crate::interaction_surface;
use crate::tabs::sheet_block;

use super::App;

/// Target identity of the tab bar region.
pub(crate) const TAB_BAR_TARGET_ID: &str = "tabs.bar";
pub(crate) const SHEET_GRID_TARGET_ID: &str = "sheet.grid";

/// Pointer-routable widget targets for one tab in draw order.
///
/// This is the current-authority view the application validates routed
/// proposals against; keyboard focusability can be wider than pointer
/// targeting because some widgets own their own key handling.
fn active_tab_pointer_targets(tab_index: usize) -> Option<&'static [&'static str]> {
    let targets: &[&str] = match tab_index {
        0 => &[
            "widgets.slider",
            "widgets.loader",
            "widgets.list",
            "widgets.grid",
        ],
        1 => &["inputs.text", "inputs.select"],
        2 => &["table.data"],
        3 => &["sheet.grid"],
        9 => &["outline.tree"],
        10 => &["agenda.view"],
        11 => &["datepicker.calendar", "datepicker.time"],
        _ => &[],
    };
    Some(targets)
}

fn rect_from_bounds(bounds: ratcore::pointer_input_routing::PointerRect) -> Rect {
    Rect::new(
        u16::try_from(bounds.x.max(0)).unwrap_or(0),
        u16::try_from(bounds.y.max(0)).unwrap_or(0),
        u16::try_from(bounds.width.max(0)).unwrap_or(0),
        u16::try_from(bounds.height.max(0)).unwrap_or(0),
    )
}

impl App {
    /// Routes one click through the committed surface. Returns whether the
    /// application accepted a target.
    pub(crate) fn handle_mouse_click(&mut self, x: u16, y: u16) -> bool {
        // Pointer input routes through the last committed interaction
        // surface; the application then revalidates current authority.
        match self.interaction.route_activation(x, y) {
            interaction_surface::SurfaceRouteOutcome::Routed(proposal) => {
                self.apply_routed_activation(&proposal, x, y)
            }
            interaction_surface::SurfaceRouteOutcome::Unavailable
            | interaction_surface::SurfaceRouteOutcome::SwallowedAfterCaptureCancel
            | interaction_surface::SurfaceRouteOutcome::Diagnosed(_) => false,
        }
    }

    pub(crate) fn handle_pointer_drag(&mut self, x: u16, y: u16) -> bool {
        if let interaction_surface::SurfaceRouteOutcome::Routed(proposal) =
            self.interaction.route_drag_update(x, y)
        {
            // The showcase has no drag-activated actions; validation only.
            return self.interaction.validate_proposal(&proposal).is_ok();
        }
        false
    }

    pub(crate) fn handle_pointer_release(&mut self, x: u16, y: u16) -> bool {
        if let interaction_surface::SurfaceRouteOutcome::Routed(proposal) =
            self.interaction.route_release(x, y)
        {
            // The showcase has no release-activated actions; validation only.
            return self.interaction.validate_proposal(&proposal).is_ok();
        }
        false
    }

    /// Applies a routed activation after revalidating current authority.
    ///
    /// The last visible frame only selects a geometric target; current
    /// application state still decides whether that target is addressable.
    pub(crate) fn apply_routed_activation(
        &mut self,
        proposal: &interaction_surface::RoutedProposal,
        column: u16,
        row: u16,
    ) -> bool {
        if self.interaction.validate_proposal(proposal).is_err() {
            return false;
        }
        let tab_index = self.tab_bar.active_index();
        if proposal.target_id.as_str() == TAB_BAR_TARGET_ID {
            // The bar paints labels of different widths, centred, and only a window of them on
            // narrow terminals: ask it which tab is under the click instead of dividing the
            // bar's width evenly among all tabs.
            let area = rect_from_bounds(proposal.bounds);
            if let Some(index) = self.tab_bar.tab_at(area, None, column) {
                self.switch_tab(index);
                return true;
            }
            return false;
        }
        let Some(targets) = active_tab_pointer_targets(tab_index) else {
            return false;
        };
        let Some(index) = targets
            .iter()
            .position(|target| *target == proposal.target_id.as_str())
        else {
            // Old geometry named a target the current tab no longer owns.
            return false;
        };
        self.focus = index;
        if tab_index == 3 {
            self.handle_sheet_click(column, row, rect_from_bounds(proposal.bounds));
        }
        true
    }

    fn handle_sheet_click(&mut self, x: u16, y: u16, area: Rect) {
        // The widget answers from the layout it paints (block, chrome rows, headers and each
        // column's own width); the old arithmetic assumed equal columns and no border.
        let widget = Spreadsheet::new().block(sheet_block());
        if let Some(addr) = widget.cell_at(area, &self.sheet_state, x, y) {
            handle_action(
                &mut self.sheet_state,
                SheetAction::ClickCell(addr),
                &mut self.sheet_clip,
            );
        }
    }

    pub(crate) fn handle_scroll(&mut self, down: bool) -> bool {
        match self.tab_bar.active_index() {
            0 if self.focus == 2 => {
                if down {
                    self.scrollable.move_down();
                } else {
                    self.scrollable.move_up();
                }
                true
            }
            2 => {
                if down {
                    self.data_table.select_next();
                } else {
                    self.data_table.select_prev();
                }
                true
            }
            3 => {
                let action = if down {
                    SheetAction::MoveDown
                } else {
                    SheetAction::MoveUp
                };
                handle_action(&mut self.sheet_state, action, &mut self.sheet_clip);
                true
            }
            _ => false,
        }
    }
}
