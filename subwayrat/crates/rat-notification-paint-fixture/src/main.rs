//! External-style consumer for the notification paint widget.
//!
//! This fixture compiles and exercises the public projection, deadline,
//! paint-widget, and command APIs the way a third-party application would:
//! no private imports, no copied source, no component runtime, and no
//! terminal backend feature. Ratatui is used with default features
//! disabled; rendering targets a `Buffer` directly.

use rat_widgets::notification_paint::{
    NotificationStackIntent, NotificationStackOptions, NotificationStackWidget,
    layout_notification_stack, notification_stack_command, notification_stack_hit,
};
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::widgets::Widget as _;
use ratcore::notification_activity_center::{
    NotificationActivityState, NotificationCommand, NotificationId, NotificationRecord,
    NotificationSeverity, NotificationTime, next_notification_deadline,
    project_notification_surfaces,
};

fn main() {
    let created = NotificationTime::from_timeline_tick(10);
    let now = NotificationTime::from_timeline_tick(20);
    let state = NotificationActivityState::new(
        vec![
            NotificationRecord::new(
                "build.failed",
                "Build failed",
                NotificationSeverity::Error,
                created,
            )
            .with_expires_at(NotificationTime::from_timeline_tick(30)),
        ],
        Vec::new(),
    );

    let surfaces = project_notification_surfaces(&state, now);
    let deadline = next_notification_deadline(&state, now);
    assert_eq!(deadline.map(NotificationTime::timeline_tick), Some(30));

    let viewport = Rect::new(0, 0, 80, 12);
    let widget = NotificationStackWidget::new(&surfaces.toast_stack)
        .with_options(NotificationStackOptions::default());
    let first = {
        let mut buffer = Buffer::empty(viewport);
        widget.render(viewport, &mut buffer);
        buffer
    };
    let second = {
        let mut buffer = Buffer::empty(viewport);
        widget.render(viewport, &mut buffer);
        buffer
    };
    assert_eq!(first, second, "repeated reference rendering diverged");

    let layout = layout_notification_stack(
        &surfaces.toast_stack,
        viewport,
        NotificationStackOptions::default(),
    );
    let hit = notification_stack_hit(
        &layout,
        Position::new(layout.toasts[0].inner.x, layout.toasts[0].inner.y),
    );
    assert_eq!(hit, Some(&NotificationId::new("build.failed")));

    let command = notification_stack_command(
        NotificationId::new("build.failed"),
        NotificationStackIntent::Dismiss,
    );
    assert_eq!(
        command,
        NotificationCommand::Dismiss(NotificationId::new("build.failed"))
    );

    println!(
        "notification paint consumer passed: toasts={} deadline={:?}",
        surfaces.toast_stack.len(),
        deadline.map(NotificationTime::timeline_tick)
    );
}
