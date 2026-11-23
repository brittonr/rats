//! Reading presets and sources, with a live page preview when a book is open.

use folio_engine::library::{DarkModeTheme, FontChoice, PageMode, TapZones, TextContrast, Theme};
#[cfg(target_os = "android")]
use folio_engine::library::TurnAnimation;
use folio_engine::sync::SourceKind;
use iced::alignment::Vertical;
use iced::widget::{button, column, container, row, rule, space, text};
use iced::{Border, Element, Length};

use crate::appearance::{self as ui, Control, Palette, SANS, TOUCH, caption, chip, control, heading};
use crate::{FolioReader, Message, reader_font_for};

impl FolioReader {
    pub(super) fn settings_view<'a>(&'a self, colors: Palette) -> Element<'a, Message> {
        let settings = &self.library.settings;
        let options = |label, items: Vec<Element<'a, Message>>| {
            setting(label, row(items).spacing(6).wrap(), colors)
        };
        let choose = |label, selected, message| chip(colors, label, selected, message).into();
        let toggle = |label: &str, on, message| {
            chip(colors, format!("{label}: {}", if on { "On" } else { "Off" }), on, message).into()
        };
        let themes = Theme::ALL.into_iter().map(|theme| {
            theme_chip(theme, settings.theme == theme, Message::Theme(theme), colors)
        }).collect();
        let fonts = FontChoice::ALL.into_iter().map(|font| {
            let kind = if settings.font == font { Control::Selected } else { Control::Outline };
            button(container(text(font.label()).font(reader_font_for(font)).size(15)).center_y(Length::Fill))
                .height(TOUCH).padding([0, 12]).style(move |_, state| colors.button(kind, state))
                .on_press(Message::SetFont(font)).into()
        }).collect();
        let mut settings_body = column![
            heading("Appearance", 19.0, colors),
            options("Page colour", themes),
            options("In system dark mode", DarkModeTheme::ALL.into_iter().map(|choice| {
                choose(choice.label(), settings.dark_mode_theme == choice, Message::SetDarkMode(choice))
            }).collect()),
            rule::horizontal(1).style(move |_| colors.divider()),
            heading("Typography", 19.0, colors),
            options("Typeface", fonts),
            row![
                setting("Text size", stepper(format!("{:.0}", settings.font_size),
                    Message::FontSize(-1), Message::FontSize(1), colors), colors),
                setting("Line spacing", stepper(format!("{:.1}", settings.line_spacing),
                    Message::LineSpacing(-1), Message::LineSpacing(1), colors), colors),
                setting("Margins", stepper(format!("{:.0}", settings.margin),
                    Message::Margin(-1), Message::Margin(1), colors), colors),
            ].spacing(12).wrap(),
            options("Paragraphs", vec![
                toggle("Justify", settings.justify, Message::ToggleJustify),
                toggle("Hyphenate", settings.hyphenate, Message::ToggleHyphenate),
                toggle("Indent", settings.indent_paragraphs, Message::ToggleIndent),
            ]),
            options("Text contrast", TextContrast::ALL.into_iter().map(|choice| {
                choose(choice.label(), settings.text_contrast == choice, Message::SetContrast(choice))
            }).collect()),
            rule::horizontal(1).style(move |_| colors.divider()),
            heading("Reading", 19.0, colors),
            options("Pages", PageMode::ALL.into_iter().map(|choice| {
                choose(choice.label(), settings.page_mode == choice, Message::SetPageMode(choice))
            }).collect()),
        ].spacing(14).width(Length::Fill);
        #[cfg(target_os = "android")]
        {
            settings_body = settings_body.push(options("Turn animation", TurnAnimation::ALL.into_iter().map(|choice| {
                choose(choice.label(), settings.turn_animation == choice, Message::SetTurnAnimation(choice))
            }).collect()));
        }
        settings_body = settings_body
            .push(options("Rendering", vec![
                toggle("Book styles", settings.book_styles, Message::ToggleBookStyles),
                toggle("Images", settings.images, Message::ToggleImages),
            ]))
            .push(options("Page turning", vec![
                toggle("Swipe", settings.swipe, Message::ToggleSwipe),
                choose("Tap edges", settings.tap_zones == TapZones::Edges, Message::SetTapZones(TapZones::Edges)),
                choose("Both forward", settings.tap_zones == TapZones::BothForward, Message::SetTapZones(TapZones::BothForward)),
                choose("Reverse edges", settings.tap_zones == TapZones::Reversed, Message::SetTapZones(TapZones::Reversed)),
                choose("No edge taps", settings.tap_zones == TapZones::Off, Message::SetTapZones(TapZones::Off)),
            ]))
            .push(options("Volume keys", vec![
                choose("Off", !settings.volume_keys, Message::SetVolumeKeys(false, false)),
                choose("Down = next", settings.volume_keys && !settings.volume_keys_reversed, Message::SetVolumeKeys(true, false)),
                choose("Up = next", settings.volume_keys && settings.volume_keys_reversed, Message::SetVolumeKeys(true, true)),
            ]))
            .push(options("Device", vec![
                toggle("Clock & battery", settings.status_line, Message::ToggleStatusLine),
                toggle("Keep screen on", settings.keep_awake, Message::ToggleKeepAwake),
            ]));
        if self.open.is_some() {
            settings_body = settings_body
                .push(rule::horizontal(1).style(move |_| colors.divider()))
                .push(heading("Book details", 19.0, colors))
                .push(row![control(colors, Control::Outline, "Edit title").on_press(Message::PromptTitle),
                    control(colors, Control::Outline, "Edit author").on_press(Message::PromptAuthor)]
                    .spacing(8).wrap());
        }
        settings_body = settings_body
            .push(rule::horizontal(1).style(move |_| colors.divider()))
            .push(self.sources_section(colors));
        #[cfg(target_os = "android")]
        {
            settings_body = settings_body
                .push(rule::horizontal(1).style(move |_| colors.divider()))
                .push(control(colors, Control::Quiet, "About Folio  ›").on_press(Message::OpenAbout));
        }
        column![
            ui::panel_header(if self.open.is_some() { "Display" } else { "Settings" }, "Done", Message::ToggleSettings, colors),
            rule::horizontal(1).style(move |_| colors.divider()),
            ui::scroll(container(settings_body).padding(16), colors),
        ].height(Length::Fill).width(Length::Fill).into()
    }

    fn sources_section(&self, colors: Palette) -> Element<'_, Message> {
        let mut sources = column![heading("Library sources", 19.0, colors),
            caption("Sync books and reading positions from a folder or catalog.", colors),
        ].spacing(8).width(Length::Fill);
        #[cfg(not(target_os = "android"))]
        let address = iced::widget::text_input("Bookshelf or calibre address", &self.source_input)
            .on_input(Message::SourceInput).font(SANS).size(15).padding(12)
            .style(move |_, status| ui::input_style(colors, status));
        #[cfg(target_os = "android")]
        let address = caption(if self.source_input.is_empty() {
            "Enter a Bookshelf or calibre address"
        } else {
            self.source_input.as_str()
        }, colors);
        let actions = row![control(colors, Control::Primary, if self.syncing { "Syncing…" } else { "Add & sync" })
            .on_press_maybe((!self.syncing && !self.source_input.trim().is_empty()).then_some(Message::AddCatalog))].spacing(8);
        #[cfg(target_os = "android")]
        let actions = row![control(colors, Control::Outline, "Set address").on_press(Message::PromptSource),
            control(colors, Control::Outline, "Add folder").on_press(Message::PromptFolder), actions].spacing(8);
        sources = sources.push(address).push(actions.wrap());
        if !self.sync_status.is_empty() {
            sources = sources.push(caption(self.sync_status.as_str(), colors));
        }
        if let Some((_, confirmation)) = &self.pending_confirmation {
            sources = sources.push(container(column![
                text(format!("First sync: download {} book(s), {:.1} MB?", confirmation.books,
                    confirmation.bytes as f64 / (1024.0 * 1024.0))).font(SANS).size(15),
                row![control(colors, Control::Primary, "Download").on_press(Message::ConfirmSync),
                    control(colors, Control::Quiet, "Not now").on_press(Message::CancelSync)].spacing(8).wrap(),
            ].spacing(7)).width(Length::Fill).padding(12).style(move |_| colors.card(12.0)));
        }
        for source in &self.library.sources {
            let kind = match source.kind {
                SourceKind::Folder => "Folder",
                SourceKind::Bookshelf => "Bookshelf",
                SourceKind::Calibre => "calibre",
            };
            let mut detail = column![text(format!("{} · {kind}", source.name)).font(SANS).size(15)].spacing(5);
            if !source.last_outcome.is_empty() {
                detail = detail.push(caption(source.last_outcome.as_str(), colors));
            }
            sources = sources.push(container(detail.push(row![
                control(colors, Control::Outline, "Sync now").on_press_maybe((!self.syncing)
                    .then(|| Message::SyncSource(source.tree.clone()))),
                control(colors, Control::Quiet, "Remove source").on_press(Message::ForgetSource(source.tree.clone())),
            ].spacing(8).wrap())).padding(12).width(Length::Fill).style(move |_| colors.card(12.0)));
        }
        sources.into()
    }
}

fn setting<'a>(label: &'static str, contents: impl Into<Element<'a, Message>>, colors: Palette) -> Element<'a, Message> {
    column![caption(label, colors), contents.into()].spacing(5).into()
}

fn stepper<'a>(value: String, down: Message, up: Message, colors: Palette) -> Element<'a, Message> {
    row![control(colors, Control::Outline, "−").on_press(down).width(TOUCH).padding(0),
        container(text(value).font(SANS).size(15).color(colors.text)).center_x(32),
        control(colors, Control::Outline, "+").on_press(up).width(TOUCH).padding(0),
    ].align_y(Vertical::Center).spacing(3).into()
}

fn theme_chip<'a>(theme: Theme, selected: bool, message: Message, colors: Palette) -> Element<'a, Message> {
    let sample = Palette::for_theme(theme);
    let name = if selected { format!("✓ {}", theme.label()) } else { theme.label().to_string() };
    button(row![
        container(space().width(16).height(16)).style(move |_| container::Style::default()
            .background(sample.page).border(Border { radius: 8.0.into(), width: 1.0, color: sample.muted })),
        text(name).font(SANS).size(14),
    ].align_y(Vertical::Center).height(Length::Fill).spacing(7))
        .height(TOUCH).padding([0, 11]).on_press(message)
        .style(move |_, status| colors.button(if selected { Control::Selected } else { Control::Outline }, status))
        .into()
}
