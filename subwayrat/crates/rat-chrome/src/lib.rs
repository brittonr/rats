//! Structural chrome primitives for ratatui.
//!
//! `rat-chrome` provides pure state models plus thin rendering shells for
//! OS-style and IDE-style application chrome. Components compute layout data
//! first, render second, and return child/content `Rect`s when callers need to
//! draw their own body widgets.
//!
//! # Components
//!
//! - [`overlay`]: centered/anchored popup frames with optional backdrop dimming.
//! - [`title_bar`]: label alignment plus right-aligned indicator focus.
//! - [`menu_item`], [`menu_bar`], [`context_menu`]: shared menu items,
//!   keyboard navigation, top menu bars, dropdowns, and context popups.
//! - [`toolbar`]: button/toggle toolbars with overflow scrolling.
//! - [`status_bar`]: left/center/right non-interactive status segments.
//! - [`breadcrumb`]: path segments with active selection and left truncation.
//! - [`tooltip`]: wrapped floating help text with vertical flipping.
//! - [`split_pane`]: left/right or top/bottom child-region computation.
//! - [`dialog`]: modal frame composition returning a content rect.
//!
//! # Overlay frame
//!
//! ```rust,ignore
//! use rat_chrome::{OverlayAnchor, OverlayModel, OverlaySize, OverlayStyle, overlay_frame};
//! # use ratatui::{Frame, layout::Rect, widgets::Paragraph};
//! # fn draw(frame: &mut Frame, area: Rect) {
//! let model = OverlayModel::default()
//!     .with_anchor(OverlayAnchor::Center)
//!     .with_width(OverlaySize::Fixed(40))
//!     .with_height(OverlaySize::Fixed(8))
//!     .with_title(" Overlay ")
//!     .with_backdrop(true);
//! let layout = overlay_frame(frame, area, &model, &OverlayStyle::default());
//! frame.render_widget(Paragraph::new("Body content"), layout.inner);
//! # }
//! ```
//!
//! # Menu bar and context menu
//!
//! ```rust,ignore
//! use rat_chrome::{MenuBarModel, MenuItem, MenuBarStyle, render_menu_bar};
//! # use ratatui::{Frame, layout::Rect};
//! # fn draw(frame: &mut Frame, area: Rect) {
//! let mut menu = MenuBarModel::from_menus([("File", vec![MenuItem::action("Open")])]);
//! menu.open();
//! render_menu_bar(frame, area, &menu, &MenuBarStyle::default());
//! # }
//! ```
//!
//! # Split pane and dialog content
//!
//! ```rust,ignore
//! use rat_chrome::{DialogModel, DialogSize, DialogStyle, render_dialog_frame};
//! # use ratatui::{Frame, layout::Rect, widgets::Paragraph};
//! # fn draw(frame: &mut Frame, area: Rect) {
//! let dialog = DialogModel::new("Confirm", ["Ok", "Cancel"])
//!     .with_size(DialogSize::Fixed { width: 40, height: 10 })
//!     .with_dim(true);
//! let layout = render_dialog_frame(frame, area, &dialog, &DialogStyle::default());
//! frame.render_widget(Paragraph::new("Dialog body"), layout.content);
//! # }
//! ```
//!
//! Intended migration targets in this workspace include duplicated popup code
//! in `rat-widgets`, `rat-branches`, `rat-leaderkey`, `rat-streaming`, and
//! `rat-capture`. Deferred follow-ups: animation, hit testing, mouse routing,
//! and broader popup refactors.

pub mod breadcrumb;
pub mod context_menu;
pub mod dialog;
pub mod menu_bar;
pub mod menu_item;
pub mod overlay;
mod segments;
pub mod split_pane;
pub mod status_bar {
    pub use crate::segments::{
        StatusBar, StatusBarLayout, compute_status_bar_layout, render_status_bar,
    };
}
pub mod title_bar;
pub mod toolbar;
pub mod tooltip;

pub use breadcrumb::{
    BreadcrumbLayout, BreadcrumbModel, BreadcrumbSegmentLayout, BreadcrumbStyle,
    compute_breadcrumb_layout, render_breadcrumb,
};
pub use context_menu::{
    ContextMenuAnchor, ContextMenuModel, compute_context_menu_area, render_context_menu,
    render_context_menu_with_min_width,
};
pub use dialog::{
    DialogLayout, DialogModel, DialogSize, DialogStyle, compute_dialog_layout, render_dialog_frame,
};
pub use menu_bar::{
    DropdownLayout, DropdownRowLayout, DropdownStyle, MenuBarLayout, MenuBarModel, MenuBarStyle,
    MenuLabelLayout, compute_dropdown_layout, compute_dropdown_width, compute_menu_bar_layout,
    dropdown_area_below, render_dropdown, render_menu_bar,
};
pub use menu_item::{MenuItem, MenuNav};
pub use overlay::{OverlayAnchor, OverlayLayout, OverlayModel, OverlaySize, OverlayStyle};
pub use segments::{StatusBar, StatusBarLayout, compute_status_bar_layout, render_status_bar};
pub use split_pane::{
    DividerPos, SplitOrientation, SplitPaneModel, SplitPaneStyle, SplitRegions,
    compute_split_regions, render_split_pane,
};
pub use title_bar::{
    TitleAlignment, TitleBarIndicatorLayout, TitleBarLayout, TitleBarModel, TitleBarStyle,
    compute_title_bar_layout, render_title_bar,
};
pub use toolbar::{
    ToolbarActivation, ToolbarItem, ToolbarItemLayout, ToolbarLayout, ToolbarModel,
    ToolbarOrientation, ToolbarStyle, render_toolbar,
};
pub use tooltip::{
    Tooltip, TooltipAnchor, TooltipBorder, TooltipLayout, TooltipStyle, compute_tooltip_layout,
    render_tooltip,
};

/// Compute the overlay layout for a viewport without rendering it.
pub fn compute_overlay_layout(
    viewport: ratatui::layout::Rect,
    model: &OverlayModel,
) -> OverlayLayout {
    overlay::layout(viewport, model)
}

/// Render an overlay frame and return its computed layout.
pub fn overlay_frame(
    frame: &mut ratatui::Frame,
    viewport: ratatui::layout::Rect,
    model: &OverlayModel,
    style: &OverlayStyle,
) -> OverlayLayout {
    overlay::frame(frame, viewport, model, style)
}

/// Render an overlay frame into a raw buffer and return its computed layout.
pub fn render_overlay_frame(
    buf: &mut ratatui::buffer::Buffer,
    viewport: ratatui::layout::Rect,
    model: &OverlayModel,
    style: &OverlayStyle,
) -> OverlayLayout {
    overlay::render_frame(buf, viewport, model, style)
}
