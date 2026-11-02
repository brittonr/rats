//! Iced elements for the supported fixtures.
//!
//! The native shell and the offscreen capture draw these same functions, so a
//! checked visual snapshot shows what the shell shows. Every function is
//! generic over the caller's message type and publishes only the message the
//! caller supplies. The shell supplies its own message enum, and capture
//! supplies `()`.

use iced::widget::{Column, Row, button, column, container, text};
use iced::{Background, Element, Length, Theme};
use iced_widgets::dialog::IcedDialogEvent;
use iced_widgets::theme::IcedThemeProjection;

use crate::fixtures::{IcedChromeFixture, IcedDialogFixture, IcedThemeFixture};
use crate::replay::IcedReplayArtifact;

/// Title of the `theme.tokens` section.
pub const THEME_TOKENS_TITLE: &str = "theme.tokens";
/// Title of the `chrome.shell` section.
pub const CHROME_SHELL_TITLE: &str = "chrome.shell";
/// Title of the `dialog.basic` section.
pub const DIALOG_BASIC_TITLE: &str = "dialog.basic";
/// Title of the workspace replay section.
pub const WORKSPACE_TITLE: &str = "workspace-shell replay";

/// Iced theme that both the native shell and offscreen capture select.
#[must_use]
pub fn shell_theme() -> Theme {
    Theme::Dark
}

/// Wraps `content` in the projected background, text color, border, and shadow.
pub fn themed_frame<'a, Message: 'a>(
    theme: &IcedThemeProjection,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let background = theme.color("background").unwrap_or_default();
    let text_color = theme.color("text").unwrap_or_default();
    let border = theme.border;
    let shadow = theme.raised_shadow;
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            text_color: Some(text_color),
            background: Some(Background::Color(background)),
            border,
            shadow,
            snap: false,
        })
        .into()
}

/// A titled block, the unit every fixture view is built from.
pub fn section<'a, Message: 'a>(
    title: &'a str,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    container(column![text(title).size(22), content].spacing(6))
        .width(Length::Fill)
        .padding(8)
        .into()
}

/// One card per projected theme, listing the semantic roles in their own colors.
pub fn theme_tokens<'a, Message: 'a>(fixture: &'a IcedThemeFixture) -> Element<'a, Message> {
    let mut themes = Row::new().spacing(12);
    for theme in &fixture.themes {
        let background = theme.color("surface").unwrap_or_default();
        let text_color = theme.color("text").unwrap_or_default();
        let border = theme.border;
        let shadow = theme.raised_shadow;
        let mut roles = Column::new()
            .push(text(format!("{} ({})", theme.name, theme.variant)).size(20))
            .spacing(4);
        for role in [
            "primary",
            "secondary",
            "success",
            "warning",
            "error",
            "text-muted",
        ] {
            let color = theme.color(role).unwrap_or_default();
            roles = roles.push(text(role).color(color));
        }
        roles = roles
            .push(text("focused").color(theme.interactions.focused))
            .push(text("disabled").color(theme.interactions.disabled));
        themes = themes.push(
            container(roles)
                .padding(theme.padding)
                .width(Length::FillPortion(1))
                .style(move |_| container::Style {
                    text_color: Some(text_color),
                    background: Some(Background::Color(background)),
                    border,
                    shadow,
                    snap: false,
                }),
        );
    }
    section(THEME_TOKENS_TITLE, themes.into())
}

/// The title, menu, and status chrome surfaces, with enabled controls publishing `noop`.
pub fn chrome_shell<'a, Message: Clone + 'a>(
    fixture: &'a IcedChromeFixture,
    noop: &Message,
) -> Element<'a, Message> {
    let mut surfaces = Column::new().spacing(6);
    for surface in &fixture.surfaces {
        let mut items = Row::new().spacing(6).push(text(&surface.title));
        for item in &surface.items {
            let control =
                button(text(&item.label)).on_press_maybe(item.enabled.then(|| noop.clone()));
            items = items.push(control);
        }
        surfaces = surfaces.push(items);
    }
    surfaces = surfaces.push(text(format!(
        "caller-slot={} · diagnostics={}",
        fixture.content_slot_id,
        fixture.diagnostics.len()
    )));
    section(CHROME_SHELL_TITLE, surfaces.into())
}

/// The open `dialog.basic` modal on the projected raised surface.
///
/// The Iced dialog adapter draws the title and the controls around the fixture's body copy,
/// and every control publishes the message `on_event` builds from the adapter's event.
pub fn dialog_basic<'a, Message: Clone + 'a>(
    fixture: &'a IcedDialogFixture,
    theme: &IcedThemeProjection,
    on_event: impl Fn(IcedDialogEvent) -> Message,
) -> Element<'a, Message> {
    let surface = theme.color("surface").unwrap_or_default();
    let text_color = theme.color("text").unwrap_or_default();
    let border = theme.border;
    let shadow = theme.raised_shadow;
    let body = container(text(&fixture.body))
        .padding([8, 0])
        .width(Length::Fill);
    let panel = container(fixture.adapter.view_with_body(theme, body, on_event))
        .padding(theme.padding)
        .style(move |_| container::Style {
            text_color: Some(text_color),
            background: Some(Background::Color(surface)),
            border,
            shadow,
            snap: false,
        });
    section(DIALOG_BASIC_TITLE, panel.into())
}

/// One replayed workspace-shell fixture: focus, task rollup, effects, diagnostics, and hash.
pub fn workspace_card<'a, Message: 'a>(replay: &'a IcedReplayArtifact) -> Element<'a, Message> {
    let focus = replay.state.get("focus_pane").map_or("-", String::as_str);
    let status = replay
        .state
        .get("workspace_status")
        .map_or("-", String::as_str);
    container(column![
        text(&replay.fixture_id).size(18),
        text(format!("focus={focus}")),
        text(format!("task-rollup={status}")),
        text(format!("effects={}", replay.effects.join(","))),
        text(format!("diagnostics={}", replay.diagnostics.join(","))),
        text(format!("semantic-blake3={}", replay.blake3)),
    ])
    .padding(8)
    .width(Length::FillPortion(1))
    .into()
}

/// Every replayed workspace-shell card under the shell's accepted-transition count.
pub fn workspace_shell<'a, Message: 'a>(
    accepted_transitions: u64,
    replays: &'a [IcedReplayArtifact],
) -> Element<'a, Message> {
    let mut cards = Row::new().spacing(12);
    for replay in replays {
        cards = cards.push(workspace_card(replay));
    }
    section(
        WORKSPACE_TITLE,
        column![
            text(format!("accepted-transitions={accepted_transitions}")),
            cards,
        ]
        .spacing(6)
        .into(),
    )
}

/// The workspace replay cards stacked in one column for narrow viewports.
pub fn workspace_shell_compact<'a, Message: 'a>(
    accepted_transitions: u64,
    replays: &'a [IcedReplayArtifact],
) -> Element<'a, Message> {
    let mut cards = Column::new().spacing(12);
    for replay in replays {
        cards = cards.push(workspace_card(replay));
    }
    section(
        WORKSPACE_TITLE,
        column![
            text(format!("accepted-transitions={accepted_transitions}")),
            cards,
        ]
        .spacing(6)
        .into(),
    )
}
