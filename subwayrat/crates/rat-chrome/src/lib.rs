//! Structural chrome primitives for ratatui.
//!
//! `rat-chrome` provides small pure models plus rendering shells for OS-style
//! chrome: overlay frames, title bars, and shared menu item navigation. Overlay
//! frames compute popup rects and return inner content rects for caller-owned
//! body widgets.
//!
//! # Example
//!
//! ```rust,ignore
//! use rat_chrome::{
//!     OverlayAnchor, OverlayModel, OverlaySize, OverlayStyle, overlay_frame,
//! };
//!
//! # use ratatui::{Frame, layout::Rect, widgets::Paragraph};
//! # fn draw(frame: &mut Frame, area: Rect) {
//! let model = OverlayModel::default()
//!     .with_anchor(OverlayAnchor::Center)
//!     .with_width(OverlaySize::Fixed(40))
//!     .with_height(OverlaySize::Fixed(8))
//!     .with_title(" Overlay ")
//!     .with_backdrop(true);
//!
//! let layout = overlay_frame(frame, area, &model, &OverlayStyle::default());
//! frame.render_widget(Paragraph::new("Body content"), layout.inner);
//! # }
//! ```
//!
//! Intended migration targets in this workspace include duplicated popup code
//! in `rat-widgets`, `rat-branches`, `rat-leaderkey`, `rat-streaming`, and
//! `rat-capture`.
//!
//! Deferred for follow-up changes: animation, hit testing, and broader popup
//! refactors.

pub mod breadcrumb;
pub mod context_menu;
pub mod dialog;
pub mod menu_bar;
pub mod menu_item;
pub mod overlay;
pub mod split_pane;
pub mod status_bar;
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
pub use overlay::{
    OverlayAnchor, OverlayLayout, OverlayModel, OverlaySize, OverlayStyle, compute_overlay_layout,
    overlay_frame,
};
pub use split_pane::{
    DividerPos, SplitOrientation, SplitPaneModel, SplitPaneStyle, SplitRegions,
    compute_split_regions, render_split_pane,
};
pub use status_bar::{StatusBar, StatusBarLayout, compute_status_bar_layout, render_status_bar};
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
