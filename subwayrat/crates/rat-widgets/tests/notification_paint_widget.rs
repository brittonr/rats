//! Paint-only notification stack widget boundary tests.
//!
//! These tests bind the public paint contract: repeated reference rendering
//! is deterministic and mutation-free, stacked terminal layout stays bounded
//! under Unicode content and hostile viewports, hit-tested input becomes
//! typed notification commands outside paint, and legacy render methods
//! delegate to the same paint core.

use rat_widgets::notification::{Notification, NotificationMoment};
use rat_widgets::notification_paint::{
    LEGACY_NOTIFICATION_PAINT_ID, NotificationStackIntent, NotificationStackOptions,
    NotificationStackWidget, layout_notification_stack, notification_stack_command,
    notification_stack_hit,
};
use rat_widgets::theme::WidgetTheme;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::widgets::Widget as _;
use ratcore::focus::{SemanticPoliteness, SemanticRole};
use ratcore::notification_activity_center::{
    NotificationActionId, NotificationCommand, NotificationId, NotificationSeverity,
    ToastItemProjection,
};

const VIEWPORT_WIDTH: u16 = 80;
const VIEWPORT_HEIGHT: u16 = 12;

fn toast(id: &str, title: &str, severity: NotificationSeverity) -> ToastItemProjection {
    ToastItemProjection {
        notification_id: NotificationId::new(id),
        title: title.to_string(),
        severity,
        action_ids: vec![NotificationActionId::new("open.log")],
    }
}

fn render_stack_to_buffer(widget: &NotificationStackWidget<'_>, area: Rect) -> Buffer {
    let mut buffer = Buffer::empty(area);
    widget.render(area, &mut buffer);
    buffer
}

#[test]
fn reference_rendering_is_deterministic_and_leaves_state_unchanged() {
    let toasts = vec![
        toast("build.failed", "Build failed", NotificationSeverity::Error),
        toast(
            "deploy.finished",
            "Deploy finished",
            NotificationSeverity::Success,
        ),
    ];
    let before = toasts.clone();
    let widget = NotificationStackWidget::new(&toasts).with_theme(WidgetTheme::default());
    let viewport = Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT);

    let first = render_stack_to_buffer(&widget, viewport);
    let second = render_stack_to_buffer(&widget, viewport);

    assert_eq!(first, second, "repeated reference rendering diverged");
    assert_eq!(toasts, before, "rendering mutated shared projection state");
}

#[test]
fn every_visible_toast_projects_a_live_status_node() {
    let toasts = vec![
        toast("build.failed", "Build failed", NotificationSeverity::Error),
        toast(
            "deploy.finished",
            "Deploy finished",
            NotificationSeverity::Success,
        ),
    ];
    let widget = NotificationStackWidget::new(&toasts);

    let nodes = widget.status_nodes();

    assert_eq!(nodes.len(), 2);
    assert!(nodes.iter().all(|node| node.role == SemanticRole::Status));
    assert_eq!(
        nodes[0]
            .announcement
            .as_ref()
            .expect("error announcement")
            .politeness,
        SemanticPoliteness::Assertive
    );
    assert_eq!(
        nodes[1]
            .announcement
            .as_ref()
            .expect("success announcement")
            .politeness,
        SemanticPoliteness::Polite
    );
}

#[test]
fn stacked_layout_is_top_right_bounded_and_identity_bound() {
    let toasts = vec![
        toast("build.failed", "Build failed", NotificationSeverity::Error),
        toast("deploy.done", "Deploy done", NotificationSeverity::Success),
    ];
    let viewport = Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT);

    let layout = layout_notification_stack(&toasts, viewport, options());

    assert_eq!(layout.toasts.len(), 2);
    let first = &layout.toasts[0];
    let second = &layout.toasts[1];
    assert_eq!(first.notification_id, NotificationId::new("build.failed"));
    assert_eq!(second.notification_id, NotificationId::new("deploy.done"));
    assert_eq!(first.outer.y, viewport.y + 1);
    assert_eq!(second.outer.y, first.outer.bottom() + options().gap);
    let viewport_right = viewport.right();
    assert_eq!(first.outer.right(), viewport_right.saturating_sub(2));
    assert!(first.outer.bottom() <= viewport.bottom());
    assert!(second.outer.bottom() <= viewport.bottom());
}

#[test]
fn stacked_toast_without_room_for_title_is_neither_painted_nor_hit_testable() {
    let toasts = vec![
        toast("build.done", "Built", NotificationSeverity::Info),
        toast("deploy.done", "Deployed", NotificationSeverity::Success),
    ];
    let widget = NotificationStackWidget::new(&toasts);
    let short = Rect::new(0, 0, VIEWPORT_WIDTH, 7);

    let layout = widget.layout(short);
    let first = &layout.toasts[0];
    let second = &layout.toasts[1];
    assert_eq!(first.outer.height, 3);
    assert_eq!(second.outer.height, 0);
    let buffer = render_stack_to_buffer(&widget, short);
    assert_eq!(buffer[(first.inner.x, first.inner.y)].symbol(), "B");
    assert_eq!(buffer[(second.outer.x, second.outer.y)].symbol(), " ");
    assert_eq!(
        notification_stack_hit(&layout, Position::new(second.outer.x, second.outer.y)),
        None
    );

    let tall = Rect::new(0, 0, VIEWPORT_WIDTH, 8);
    let layout = widget.layout(tall);
    let second = &layout.toasts[1];
    assert_eq!(second.outer.height, 3);
    let buffer = render_stack_to_buffer(&widget, tall);
    assert_eq!(buffer[(second.inner.x, second.inner.y)].symbol(), "D");
    assert_eq!(
        notification_stack_hit(&layout, Position::new(second.inner.x, second.inner.y)),
        Some(&NotificationId::new("deploy.done"))
    );
}

#[test]
fn toast_without_content_width_is_neither_painted_nor_hit_testable() {
    let toasts = vec![toast("narrow", "A", NotificationSeverity::Info)];
    let widget = NotificationStackWidget::new(&toasts);
    let narrow = Rect::new(0, 0, 6, 8);

    let layout = widget.layout(narrow);
    let toast = &layout.toasts[0];
    assert_eq!(toast.outer.width, 2);
    assert_eq!(toast.outer.height, 0);
    let buffer = render_stack_to_buffer(&widget, narrow);
    assert_eq!(buffer[(toast.outer.x, toast.outer.y)].symbol(), " ");
    assert_eq!(
        notification_stack_hit(&layout, Position::new(toast.outer.x, toast.outer.y)),
        None
    );

    let wide = Rect::new(0, 0, 7, 8);
    let layout = widget.layout(wide);
    let toast = &layout.toasts[0];
    assert_eq!(toast.inner.width, 1);
    assert_eq!(toast.outer.height, 3);
    let buffer = render_stack_to_buffer(&widget, wide);
    assert_eq!(buffer[(toast.inner.x, toast.inner.y)].symbol(), "A");
    assert_eq!(
        notification_stack_hit(&layout, Position::new(toast.inner.x, toast.inner.y)),
        Some(&NotificationId::new("narrow"))
    );
}

#[test]
fn zero_narrow_short_and_unicode_viewports_stay_bounded() {
    let unicode_toasts = vec![
        toast(
            "unicode.family",
            "👨‍💻 deployed 🇺🇸 site",
            NotificationSeverity::Info,
        ),
        toast(
            "unicode.wide",
            "构建完成 たたき台 🎉",
            NotificationSeverity::Warning,
        ),
    ];

    for viewport in [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 1, 1),
        Rect::new(0, 0, 3, 2),
        Rect::new(0, 0, 6, 3),
        Rect::new(0, 0, 12, 4),
    ] {
        let widget =
            NotificationStackWidget::new(&unicode_toasts).with_theme(WidgetTheme::default());
        let mut buffer = Buffer::empty(viewport);

        widget.render(viewport, &mut buffer);

        let layout = layout_notification_stack(&unicode_toasts, viewport, options());
        for laid_out in &layout.toasts {
            assert!(laid_out.outer.right() <= viewport.right());
            assert!(laid_out.outer.bottom() <= viewport.bottom());
        }
    }
}

#[test]
fn wrapped_rows_never_split_graphemes() {
    let title = "👨‍💻 deployed 🇺🇸 site 👩‍💻 done";
    let toasts = vec![toast("unicode.wrap", title, NotificationSeverity::Info)];
    let viewport = Rect::new(0, 0, 20, 12);

    let layout = layout_notification_stack(&toasts, viewport, options());

    // A ZWJ family and a regional-indicator flag are each one extended
    // grapheme cluster; wrapping at 14 cells must keep them whole.
    assert_eq!(
        layout.toasts[0].title_rows,
        vec!["👨‍💻 deployed 🇺🇸".to_string(), "site 👩‍💻 done".to_string()]
    );
}

#[test]
fn hit_tests_route_identity_and_commands_stay_typed() {
    let toasts = vec![
        toast("build.failed", "Build failed", NotificationSeverity::Error),
        toast("deploy.done", "Deploy done", NotificationSeverity::Success),
    ];
    let viewport = Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT);
    let layout = layout_notification_stack(&toasts, viewport, options());
    let first = &layout.toasts[0];

    let hit = notification_stack_hit(&layout, Position::new(first.inner.x, first.inner.y));

    assert_eq!(hit, Some(&NotificationId::new("build.failed")));
    assert_eq!(
        notification_stack_hit(
            &layout,
            Position::new(first.outer.x.saturating_sub(1), first.outer.y)
        ),
        None
    );

    let dismiss = notification_stack_command(
        NotificationId::new("build.failed"),
        NotificationStackIntent::Dismiss,
    );
    let invoke = notification_stack_command(
        NotificationId::new("build.failed"),
        NotificationStackIntent::InvokeAction {
            action_id: NotificationActionId::new("open.log"),
        },
    );

    assert_eq!(
        dismiss,
        NotificationCommand::Dismiss(NotificationId::new("build.failed"))
    );
    assert_eq!(
        invoke,
        NotificationCommand::InvokeAction {
            notification_id: NotificationId::new("build.failed"),
            action_id: NotificationActionId::new("open.log"),
        }
    );
}

#[test]
fn compatibility_wrapper_matches_direct_widget_output() {
    let legacy = Notification::info_at("Saved", NotificationMoment::from_millis(0));
    let viewport = Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT);
    let theme = WidgetTheme::default();

    let backend = TestBackend::new(viewport.width, viewport.height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| legacy.render_themed(frame, frame.area(), &theme))
        .unwrap();
    let wrapper_buffer = terminal.backend().buffer().clone();

    let projection = legacy.to_toast_projection();
    let widget = NotificationStackWidget::new(std::slice::from_ref(&projection)).with_theme(theme);
    let direct_buffer = render_stack_to_buffer(&widget, viewport);

    assert_eq!(
        wrapper_buffer, direct_buffer,
        "compatibility wrapper diverged from the direct paint widget"
    );
}

#[test]
fn legacy_paint_projection_uses_reserved_identity_and_no_actions() {
    let legacy = Notification::warning_at("Heads up", NotificationMoment::from_millis(0));
    let projection = legacy.to_toast_projection();

    assert_eq!(
        projection.notification_id,
        NotificationId::new(LEGACY_NOTIFICATION_PAINT_ID)
    );
    assert_eq!(projection.severity, NotificationSeverity::Warning);
    assert!(projection.action_ids.is_empty());
}

#[test]
fn a_small_margin_never_pushes_a_toast_outside_the_viewport() {
    let toasts = vec![toast("a", "Hello", NotificationSeverity::Info)];
    // A viewport that does not start at the origin, a toast wider than it, and no margin:
    // the toast's right-edge offset used to shift it left of the viewport.
    let viewport = Rect::new(10, 0, 30, 10);
    let options = NotificationStackOptions {
        width: 50,
        gap: 1,
        margin: 0,
        focus_avoid: None,
    };

    let layout = layout_notification_stack(&toasts, viewport, options);

    for placed in &layout.toasts {
        assert!(
            placed.outer.x >= viewport.x && placed.outer.right() <= viewport.right(),
            "{:?} escapes {viewport:?}",
            placed.outer
        );
    }
    // Painting into a buffer covering exactly the viewport must not index outside it.
    let widget = NotificationStackWidget::new(&toasts)
        .with_options(options)
        .with_theme(WidgetTheme::default());
    let _ = render_stack_to_buffer(&widget, viewport);
}

fn options() -> NotificationStackOptions {
    NotificationStackOptions::default()
}

#[test]
fn a_reported_focused_control_is_never_covered() {
    let toasts = vec![toast(
        "build.failed",
        "Build failed",
        NotificationSeverity::Error,
    )];
    let viewport = Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT);
    let focused = Rect::new(40, 0, 38, 3);
    let options = NotificationStackOptions {
        focus_avoid: Some(focused),
        ..NotificationStackOptions::default()
    };

    let layout = layout_notification_stack(&toasts, viewport, options);

    let outer = layout.toasts[0].outer;
    assert_eq!(outer.y, focused.bottom());
    assert!(
        outer.x >= focused.right() || outer.right() <= focused.x || outer.y >= focused.bottom(),
        "toast {outer:?} overlaps focused {focused:?}"
    );
}
