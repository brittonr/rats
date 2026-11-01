//! Paint-only notification stack widget.
//!
//! This module renders immutable shared toast projections through the
//! terminal-cell helpers from `rat-chrome`. It owns stacking geometry,
//! grapheme-safe wrapping, borders, and styles only. Dismissal, action
//! invocation, time observation, scheduling, focus, and effects stay in
//! typed adapters or application shells outside paint: hit-tested input is
//! converted into [`NotificationCommand`] values by the caller, never by
//! the widget. The widget stores no callback, clock, timer, executor,
//! payload, focus owner, application state, or authorization state.
//!
//! Legacy callers use [`crate::notification::Notification`]; its render
//! methods delegate to this widget through a compatibility projection with
//! a reserved paint identity that carries no lifecycle authority.

use rat_chrome::terminal_text::wrap_bounded;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Widget};
use ratcore::focus::SemanticNode;
use ratcore::notification_activity_center::project_toast_status_nodes;
use ratcore::notification_activity_center::{
    NotificationActionId, NotificationCommand, NotificationId, NotificationSeverity,
    ToastItemProjection,
};

use crate::popup_chrome::{POPUP_MARGIN, TOAST_OFFSET_X, TOAST_OFFSET_Y, clamped_axis};
use crate::theme::WidgetTheme;

/// Preferred toast width from the accepted showcase chrome policy.
pub const DEFAULT_TOAST_WIDTH: u16 = 50;
/// Rows of separation between stacked toasts.
pub const DEFAULT_TOAST_GAP: u16 = 1;
/// Cells consumed by the toast border.
const TOAST_BORDER_CELLS: u16 = 2;
/// Reserved identity for legacy compatibility paint input.
///
/// Legacy `Notification` values carry no shared lifecycle identity. The
/// compatibility projection paints under this reserved id so geometry stays
/// identical to shared projections; adapters MUST NOT route commands from
/// legacy-path hit tests because this id addresses no notification record.
pub const LEGACY_NOTIFICATION_PAINT_ID: &str = "rat-widgets.legacy-notification";

const INFO_TITLE: &str = " Info ";
const SUCCESS_TITLE: &str = " Success ";
const WARNING_TITLE: &str = " Warning ";
const ERROR_TITLE: &str = " Error ";
const UNSUPPORTED_TITLE: &str = " Notification ";

/// Renderer options for the notification stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotificationStackOptions {
    /// Preferred toast width in terminal cells.
    pub width: u16,
    /// Blank rows between stacked toasts.
    pub gap: u16,
    /// Viewport margin the toast width is clamped against.
    pub margin: u16,
    /// Region the caller reserves for the focused control.
    ///
    /// A toast whose horizontal span overlaps this rect starts below it, so a
    /// toast never covers the control the caller reports as focused.
    pub focus_avoid: Option<Rect>,
}

impl Default for NotificationStackOptions {
    fn default() -> Self {
        Self {
            width: DEFAULT_TOAST_WIDTH,
            gap: DEFAULT_TOAST_GAP,
            margin: POPUP_MARGIN,
            focus_avoid: None,
        }
    }
}

/// One laid-out toast: shared identity, geometry, and wrapped title rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationToastLayout {
    /// Shared notification identity from the source projection.
    pub notification_id: NotificationId,
    /// Severity from the source projection.
    pub severity: NotificationSeverity,
    /// Full toast rect including the border.
    pub outer: Rect,
    /// Content rect inside the border.
    pub inner: Rect,
    /// Grapheme-safe wrapped title rows; paint draws only rows inside `inner`.
    pub title_rows: Vec<String>,
}

/// Computed stack layout for one viewport.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotificationStackLayout {
    /// Laid-out toasts in projection order, newest visual layer last.
    pub toasts: Vec<NotificationToastLayout>,
}

/// Computes the bounded stack layout without rendering.
///
/// Toasts anchor at the viewport's top right and stack downward with the
/// configured gap. Every rect is clamped inside the viewport; toasts without
/// a content column or enough rows for their border and full wrapped title
/// collapse to zero height instead of painting partial chrome.
#[must_use]
pub fn layout_notification_stack(
    toasts: &[ToastItemProjection],
    viewport: Rect,
    options: NotificationStackOptions,
) -> NotificationStackLayout {
    // The toast sits `TOAST_OFFSET_X` cells in from the viewport's right edge, so the width
    // must leave at least that much room whatever margin was asked for: a margin of 0 or 1
    // pushed the toast's left edge outside the viewport.
    let margin = options.margin.max(TOAST_OFFSET_X.unsigned_abs());
    let width = clamped_axis(viewport.width, options.width, margin);
    let inner_width = width.saturating_sub(TOAST_BORDER_CELLS);
    let stack_bottom = viewport.bottom();
    let mut next_top = viewport.y.saturating_add(TOAST_OFFSET_Y.unsigned_abs());
    let mut laid_out = Vec::with_capacity(toasts.len());

    for toast in toasts {
        let title_rows = if inner_width == 0 {
            Vec::new()
        } else {
            wrap_bounded(&toast.title, inner_width)
        };
        let wanted_height = title_rows
            .len()
            .saturating_add(usize::from(TOAST_BORDER_CELLS));
        let mut top = next_top.min(stack_bottom);
        let left = viewport
            .right()
            .saturating_sub(TOAST_OFFSET_X.unsigned_abs())
            .saturating_sub(width);
        if let Some(avoid) = options.focus_avoid
            && overlaps_horizontally(left, width, avoid)
            && overlaps_vertically(top, 1, avoid)
        {
            top = top.max(avoid.bottom()).min(stack_bottom);
        }
        let available_height = stack_bottom.saturating_sub(top);
        let height = if inner_width == 0 {
            0
        } else {
            u16::try_from(wanted_height)
                .ok()
                .filter(|&height| height <= available_height)
                .unwrap_or(0)
        };
        let outer = Rect::new(left, top, width, height);
        let inner = toast_border().inner(outer);
        laid_out.push(NotificationToastLayout {
            notification_id: toast.notification_id.clone(),
            severity: toast.severity.clone(),
            outer,
            inner,
            title_rows,
        });
        next_top = next_top
            .min(stack_bottom)
            .saturating_add(height.saturating_add(options.gap));
    }

    NotificationStackLayout { toasts: laid_out }
}

fn overlaps_horizontally(left: u16, width: u16, avoid: Rect) -> bool {
    left < avoid.right() && avoid.x < left.saturating_add(width)
}

fn overlaps_vertically(top: u16, height: u16, avoid: Rect) -> bool {
    top < avoid.bottom() && avoid.y < top.saturating_add(height)
}

/// Paint-only notification stack widget over immutable shared projections.
///
/// `impl Widget for &NotificationStackWidget` supports repeated rendering
/// of one reference without consuming it and without mutating projection,
/// application, or renderer state.
#[derive(Debug, Clone)]
pub struct NotificationStackWidget<'a> {
    toasts: &'a [ToastItemProjection],
    options: NotificationStackOptions,
    theme: WidgetTheme,
}

impl<'a> NotificationStackWidget<'a> {
    /// Creates a widget over an immutable toast projection slice.
    #[must_use]
    pub fn new(toasts: &'a [ToastItemProjection]) -> Self {
        Self {
            toasts,
            options: NotificationStackOptions::default(),
            theme: WidgetTheme::default(),
        }
    }

    /// Replaces the renderer options.
    #[must_use]
    pub const fn with_options(mut self, options: NotificationStackOptions) -> Self {
        self.options = options;
        self
    }

    /// Replaces the theme.
    #[must_use]
    pub const fn with_theme(mut self, theme: WidgetTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Computes the bounded layout for a viewport without rendering.
    #[must_use]
    pub fn layout(&self, viewport: Rect) -> NotificationStackLayout {
        layout_notification_stack(self.toasts, viewport, self.options)
    }

    /// Projects the visible toasts as live-region status nodes.
    ///
    /// Paint stays unchanged; adapters consume these nodes when they publish a
    /// semantic snapshot, so a toast is never only a visual stack.
    #[must_use]
    pub fn status_nodes(&self) -> Vec<SemanticNode> {
        project_toast_status_nodes(self.toasts)
    }
}

impl Widget for &NotificationStackWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let layout = self.layout(area);
        for toast in &layout.toasts {
            paint_toast(buf, toast, &self.theme);
        }
    }
}

/// Typed intent for hit-tested notification input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotificationStackIntent {
    /// Dismiss the hit notification.
    Dismiss,
    /// Invoke one of the hit notification's actions.
    InvokeAction {
        /// Notification-local action identifier.
        action_id: NotificationActionId,
    },
}

/// Converts a hit-tested notification target plus intent into a typed command.
///
/// The command carries no effect; the application validates current state
/// before any message or effect leaves its shell.
#[must_use]
pub fn notification_stack_command(
    notification_id: NotificationId,
    intent: NotificationStackIntent,
) -> NotificationCommand {
    match intent {
        NotificationStackIntent::Dismiss => NotificationCommand::Dismiss(notification_id),
        NotificationStackIntent::InvokeAction { action_id } => NotificationCommand::InvokeAction {
            notification_id,
            action_id,
        },
    }
}

/// Returns the shared identity of the toast containing `position`.
///
/// Hit testing is geometry only: it authorizes nothing and executes
/// nothing. Stacked toasts never overlap, so the first containing toast is
/// deterministic.
#[must_use]
pub fn notification_stack_hit(
    layout: &NotificationStackLayout,
    position: Position,
) -> Option<&NotificationId> {
    layout
        .toasts
        .iter()
        .find(|toast| toast.outer.contains(position))
        .map(|toast| &toast.notification_id)
}

struct ToastChrome {
    border_color: Color,
    title: &'static str,
}

fn toast_chrome(severity: &NotificationSeverity, theme: &WidgetTheme) -> ToastChrome {
    match severity {
        NotificationSeverity::Info => ToastChrome {
            border_color: theme.primary,
            title: INFO_TITLE,
        },
        NotificationSeverity::Success => ToastChrome {
            border_color: theme.success,
            title: SUCCESS_TITLE,
        },
        NotificationSeverity::Warning => ToastChrome {
            border_color: theme.warning,
            title: WARNING_TITLE,
        },
        NotificationSeverity::Error => ToastChrome {
            border_color: theme.error,
            title: ERROR_TITLE,
        },
        NotificationSeverity::Unsupported(_) => ToastChrome {
            border_color: theme.border_normal,
            title: UNSUPPORTED_TITLE,
        },
    }
}

fn toast_border() -> Block<'static> {
    Block::new().borders(Borders::ALL)
}

fn paint_toast(buf: &mut Buffer, toast: &NotificationToastLayout, theme: &WidgetTheme) {
    if toast.outer.width == 0 || toast.outer.height == 0 {
        return;
    }

    Clear.render(toast.outer, buf);
    buf.set_style(
        toast.inner,
        Style::default().bg(theme.background).fg(theme.text),
    );

    let chrome = toast_chrome(&toast.severity, theme);
    let border_style = Style::default().fg(chrome.border_color);
    toast_border()
        .border_style(border_style)
        .title(Line::from(Span::styled(chrome.title, border_style)))
        .render(toast.outer, buf);

    if toast.inner.width == 0 || toast.inner.height == 0 {
        return;
    }
    let row_style = Style::default().fg(theme.text).bg(theme.background);
    for (row_index, row) in toast
        .title_rows
        .iter()
        .take(usize::from(toast.inner.height))
        .enumerate()
    {
        buf.set_stringn(
            toast.inner.x,
            toast
                .inner
                .y
                .saturating_add(u16::try_from(row_index).unwrap_or(u16::MAX)),
            row,
            toast.inner.width.into(),
            row_style,
        );
    }
}
