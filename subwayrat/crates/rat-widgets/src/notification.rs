//! Toast notification overlay.

use std::time::Duration;

use ratatui::Frame;
use ratatui::layout::Rect;
use ratcore::notification_activity_center::{
    NotificationId, NotificationSeverity, ToastItemProjection,
};

use crate::notification_paint::{
    LEGACY_NOTIFICATION_PAINT_ID, NotificationStackOptions, NotificationStackWidget,
};
use crate::theme::WidgetTheme;

const INFO_TTL_SECS: u64 = 3;
const WARNING_TTL_SECS: u64 = 5;
const ERROR_TTL_SECS: u64 = 8;

pub enum NotificationLevel {
    Info,
    Warning,
    Error,
}

/// Caller-owned monotonic observation in milliseconds from an application epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NotificationMoment(u64);

impl NotificationMoment {
    pub const fn from_millis(milliseconds: u64) -> Self {
        Self(milliseconds)
    }

    pub const fn as_millis(self) -> u64 {
        self.0
    }
}

/// Legacy single-toast notification with compatibility render methods.
///
/// New code should project shared notification state with Ratcore and paint
/// it through [`crate::notification_paint::NotificationStackWidget`]. The
/// constructors and render methods below remain available as documented
/// compatibility wrappers; removal has a separate migration.
pub struct Notification {
    pub message: String,
    pub level: NotificationLevel,
    pub created: NotificationMoment,
    pub ttl: Duration,
}

impl Notification {
    pub fn info_at(message: impl Into<String>, created: NotificationMoment) -> Self {
        Self {
            message: message.into(),
            level: NotificationLevel::Info,
            created,
            ttl: Duration::from_secs(INFO_TTL_SECS),
        }
    }

    pub fn warning_at(message: impl Into<String>, created: NotificationMoment) -> Self {
        Self {
            message: message.into(),
            level: NotificationLevel::Warning,
            created,
            ttl: Duration::from_secs(WARNING_TTL_SECS),
        }
    }

    pub fn error_at(message: impl Into<String>, created: NotificationMoment) -> Self {
        Self {
            message: message.into(),
            level: NotificationLevel::Error,
            created,
            ttl: Duration::from_secs(ERROR_TTL_SECS),
        }
    }

    /// Expiry follows the caller's timeline: an observation before creation
    /// is never expired, even when the TTL is zero.
    pub fn is_expired_at(&self, observed: NotificationMoment) -> bool {
        if observed < self.created {
            return false;
        }
        let elapsed = observed.as_millis() - self.created.as_millis();
        Duration::from_millis(elapsed) >= self.ttl
    }

    /// Builds shared paint input under the reserved compatibility identity.
    ///
    /// Legacy notifications carry no shared lifecycle identity and no
    /// actions. The reserved [`LEGACY_NOTIFICATION_PAINT_ID`] keeps paint
    /// geometry identical to shared projections; adapters MUST NOT route
    /// commands from legacy-path hit tests because the reserved id
    /// addresses no notification record.
    #[must_use]
    pub fn to_toast_projection(&self) -> ToastItemProjection {
        ToastItemProjection {
            notification_id: NotificationId::new(LEGACY_NOTIFICATION_PAINT_ID),
            title: self.message.clone(),
            severity: shared_severity(&self.level),
            action_ids: Vec::new(),
        }
    }

    /// Renders through the shared paint widget (compatibility wrapper).
    ///
    /// Documented differences from the removed legacy paint: the toast
    /// grows to wrapped content rows instead of a fixed one-line height,
    /// and wrapping is grapheme-safe.
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        self.render_themed(frame, area, &WidgetTheme::default());
    }

    /// Renders through the shared paint widget with an explicit theme.
    pub fn render_themed(&self, frame: &mut Frame, area: Rect, theme: &WidgetTheme) {
        let projection = self.to_toast_projection();
        let widget = NotificationStackWidget::new(std::slice::from_ref(&projection))
            .with_options(NotificationStackOptions::default())
            .with_theme(theme.clone());
        frame.render_widget(&widget, area);
    }
}

fn shared_severity(level: &NotificationLevel) -> NotificationSeverity {
    match level {
        NotificationLevel::Info => NotificationSeverity::Info,
        NotificationLevel::Warning => NotificationSeverity::Warning,
        NotificationLevel::Error => NotificationSeverity::Error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notification_paint::layout_notification_stack;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::style::Color;

    const VIEWPORT_WIDTH: u16 = 80;
    const VIEWPORT_HEIGHT: u16 = 12;
    const TINY_VIEWPORT_WIDTH: u16 = 1;
    const TINY_VIEWPORT_HEIGHT: u16 = 1;
    const MESSAGE: &str = "Saved";

    #[test]
    fn warning_notification_uses_top_right_chrome() {
        let notification = Notification::warning_at(MESSAGE, moment(0));
        let layout = layout_notification_stack(
            &[notification.to_toast_projection()],
            viewport(),
            NotificationStackOptions::default(),
        );
        let buffer = render_notification(&notification, viewport());

        assert_eq!(
            buffer[(layout.toasts[0].outer.x, layout.toasts[0].outer.y)].fg,
            Color::Yellow
        );
        assert_eq!(
            buffer[(layout.toasts[0].inner.x, layout.toasts[0].inner.y)].symbol(),
            "S"
        );
    }

    #[test]
    fn error_notification_uses_error_border() {
        let notification = Notification::error_at(MESSAGE, moment(0));
        let layout = layout_notification_stack(
            &[notification.to_toast_projection()],
            viewport(),
            NotificationStackOptions::default(),
        );
        let buffer = render_notification(&notification, viewport());

        assert_eq!(
            buffer[(layout.toasts[0].outer.x, layout.toasts[0].outer.y)].fg,
            Color::Red
        );
    }

    #[test]
    fn tiny_notification_area_does_not_panic() {
        let notification = Notification::info_at(MESSAGE, moment(0));

        let buffer = render_notification(&notification, tiny_viewport());

        assert_eq!(buffer.area.width, TINY_VIEWPORT_WIDTH);
        assert_eq!(buffer.area.height, TINY_VIEWPORT_HEIGHT);
    }

    #[test]
    fn explicit_time_controls_expiry_without_an_ambient_read() {
        let created = moment(10_000);
        let notification = Notification::info_at(MESSAGE, created);

        assert!(!notification.is_expired_at(created));
        assert!(!notification.is_expired_at(moment(9_000)));
        assert!(notification.is_expired_at(moment(13_000)));
    }

    #[test]
    fn zero_ttl_expires_at_creation_but_not_before_it() {
        let created = moment(10_000);
        let mut notification = Notification::info_at(MESSAGE, created);
        notification.ttl = Duration::ZERO;

        assert!(!notification.is_expired_at(moment(9_999)));
        assert!(notification.is_expired_at(created));
        assert!(notification.is_expired_at(moment(10_001)));
    }

    const fn moment(milliseconds: u64) -> NotificationMoment {
        NotificationMoment::from_millis(milliseconds)
    }

    fn render_notification(notification: &Notification, viewport: Rect) -> Buffer {
        let backend = TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| notification.render_themed(frame, frame.area(), &WidgetTheme::default()))
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn viewport() -> Rect {
        Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
    }

    fn tiny_viewport() -> Rect {
        Rect::new(0, 0, TINY_VIEWPORT_WIDTH, TINY_VIEWPORT_HEIGHT)
    }
}
