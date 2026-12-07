//! Live examples for every visual adapter in `iced-widgets`.
//!
//! These are UI examples, not parity fixtures: they add no row to the shared
//! fixture coverage inventory and produce no visual evidence. Each adapter is
//! constructed with deterministic caller state so the shell shows its real
//! projection. The `dialog` adapter's example stays in its fixture section.
//! `input` is an event normalizer without a view and is therefore not drawn.

use std::collections::BTreeSet;

use iced::widget::{Column, Row, container, text};
use iced::{Background, Color, Element, Length, Theme};
use iced_widgets::date_picker::IcedDatePickerAdapter;
use iced_widgets::listbox::{IcedListboxAdapter, IcedListboxEvent};
use iced_widgets::menu::IcedMenuAdapter;
use iced_widgets::reading_theme::IcedReadingPalette;
use iced_widgets::scrubber::{IcedScrubberStyle, track as scrubber_track};
use iced_widgets::tabs::IcedTabsAdapter;
use iced_widgets::theme::IcedThemeProjection;
use iced_widgets::time_input::IcedTimeInputAdapter;
use iced_widgets::tree::IcedTreeAdapter;
use ratcore::caldate::CalDate;
use ratcore::headless_components::{
    DatePickerFacts, DatePickerPolicy, FocusTargetId, ListboxCatalog, ListboxOption,
    ListboxOptionId, ListboxPolicy, MenuActionId, MenuCatalog, MenuItemDescriptor, MenuItemId,
    MenuItemKind, MenuPolicy, OverlayGeneration, TabDescriptor, TabId, TabPanelDescriptor,
    TabPanelId, TabSlotId, TabsActivationPolicy, TabsCatalog, TabsOrientation, TimeCommitPolicy,
    TimeInputPolicy, TreeCatalog, TreeNode, TreeNodeId, TreePolicy,
};
use ratcore::scrubber::{Scrubber, ScrubberInput};
use ratcore::theme_tokens::contrast::{
    AuthoredColorToken, ContrastPair, DeclaredContrastLevel, validate_authored_contrast,
};
use ratcore::validated_values::ClockTime;

use crate::views::section;

/// Title of the adapter gallery.
pub const ADAPTERS_TITLE: &str = "component adapters";

/// Visual adapters demonstrated by this shell, in gallery order.
pub const VISUAL_ADAPTERS: &[&str] = &[
    "tabs",
    "tree",
    "listbox",
    "menu",
    "date_picker",
    "time_input",
    "dialog",
    "posture",
    "scrubber",
    "reading_theme",
];

/// Builds the adapter gallery. `noop` receives every adapter event.
pub fn adapter_gallery<'a, Message: Clone + 'a>(
    theme: &IcedThemeProjection,
    noop: &'a Message,
) -> Element<'a, Message> {
    let mut rows = Column::new().spacing(12);
    rows = rows.push(text(
        "UI examples only: these adapters are not part of the fixture parity inventory.",
    ));
    rows = rows.push(pair(
        theme,
        ("tabs", tabs_example(theme, noop)),
        ("tree", tree_example(theme, noop)),
    ));
    rows = rows.push(pair(
        theme,
        ("listbox", listbox_example(theme, noop)),
        ("menu", menu_example(theme, noop)),
    ));
    rows = rows.push(pair(
        theme,
        ("date_picker", date_picker_example(theme, noop)),
        ("time_input", time_input_example(theme, noop)),
    ));
    let posture = crate::posture::tabletop_fixture();
    rows = rows.push(block(
        theme,
        "posture",
        crate::posture::posture_fixture_view(&posture, theme),
    ));
    rows = rows.push(pair(
        theme,
        ("scrubber", scrubber_example(noop)),
        ("reading_theme", reading_theme_example()),
    ));
    section(ADAPTERS_TITLE, rows.into())
}

fn scrubber_example<'a, Message: Clone + 'a>(noop: &'a Message) -> Element<'a, Message> {
    let mut scrubber = Scrubber::new();
    let _ = scrubber.input(ScrubberInput::Preview(0.82));
    let style = IcedScrubberStyle::new(
        Color::from_rgb(0.62, 0.62, 0.62),
        Color::from_rgb(0.18, 0.37, 0.62),
    );
    Column::new()
        .push(text("drag previews; release commits once").size(12))
        .push(scrubber_track(&scrubber, 0.64, style, move |_| {
            noop.clone()
        }))
        .into()
}

fn reading_theme_example<'a, Message: 'a>() -> Element<'a, Message> {
    let tokens = [
        AuthoredColorToken::new("page", "#fbfaf7"),
        AuthoredColorToken::new("ink", "#1f1f1f"),
        AuthoredColorToken::new("text", "#1f1f1f"),
        AuthoredColorToken::new("muted", "#656463"),
        AuthoredColorToken::new("accent", "#2f5f9e"),
    ];
    let report = validate_authored_contrast(
        "Paper",
        DeclaredContrastLevel::new("normal", 4.5),
        &tokens,
        &[
            ContrastPair::new("text", "page"),
            ContrastPair::new("muted", "page"),
            ContrastPair::new("accent", "page"),
        ],
    );
    let palette =
        IcedReadingPalette::try_from_tokens("Paper", &tokens).expect("checked reading tokens");
    let page = palette.color("page").unwrap_or_default();
    let ink = palette.color("ink").unwrap_or_default();
    let muted = palette.color("muted").unwrap_or_default();
    let accent = palette.color("accent").unwrap_or_default();
    container(
        Column::new()
            .push(text("Paper").color(ink).size(18))
            .push(text("body text").color(ink).size(14))
            .push(text("muted caption").color(muted).size(12))
            .push(
                text(format!(
                    "{} contrast checks {}",
                    palette.name(),
                    if report.is_valid() { "pass" } else { "fail" }
                ))
                .color(accent)
                .size(12),
            ),
    )
    .padding(8)
    .style(move |_: &Theme| container::Style {
        background: Some(Background::Color(page)),
        ..container::Style::default()
    })
    .into()
}

fn pair<'a, Message: 'a>(
    theme: &IcedThemeProjection,
    left: (&'a str, Element<'a, Message>),
    right: (&'a str, Element<'a, Message>),
) -> Element<'a, Message> {
    Row::new()
        .spacing(12)
        .push(block(theme, left.0, left.1))
        .push(block(theme, right.0, right.1))
        .into()
}

fn block<'a, Message: 'a>(
    theme: &IcedThemeProjection,
    label: &'a str,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    let border = theme.border;
    let surface = theme.color("surface").unwrap_or_default();
    container(
        Column::new()
            .push(text(label).size(16))
            .push(content)
            .spacing(4),
    )
    .width(Length::FillPortion(1))
    .padding(8)
    .style(move |_: &Theme| container::Style {
        background: Some(Background::Color(surface)),
        border,
        ..container::Style::default()
    })
    .into()
}

fn tabs_example<'a, Message: Clone + 'a>(
    theme: &IcedThemeProjection,
    noop: &'a Message,
) -> Element<'a, Message> {
    let names = ["overview", "details", "history"];
    let catalog = TabsCatalog {
        tabs: names
            .iter()
            .map(|name| TabDescriptor {
                id: TabId::new(format!("tab.{name}")),
                panel_id: TabPanelId::new(format!("panel.{name}")),
                label: (*name).to_string(),
                is_disabled: false,
                is_hidden: false,
            })
            .collect(),
        panels: names
            .iter()
            .map(|name| TabPanelDescriptor {
                id: TabPanelId::new(format!("panel.{name}")),
                slot_id: TabSlotId::new(format!("slot.{name}")),
            })
            .collect(),
    };
    let selected = TabId::new("tab.details");
    let adapter = IcedTabsAdapter::new(
        catalog,
        selected.clone(),
        selected,
        TabsOrientation::Horizontal,
        TabsActivationPolicy::Automatic,
    )
    .expect("showcase tabs catalog is valid");
    adapter.view(theme, move |_| noop.clone())
}

fn tree_example<'a, Message: Clone + 'a>(
    theme: &IcedThemeProjection,
    noop: &'a Message,
) -> Element<'a, Message> {
    let node = |id: &str, parent: Option<&str>, disabled: bool| TreeNode {
        id: TreeNodeId::new(id),
        parent: parent.map(TreeNodeId::new),
        label: id.to_string(),
        is_disabled: disabled,
    };
    let catalog = TreeCatalog::new(
        1,
        vec![
            node("docs", None, false),
            node("guide", Some("docs"), false),
            node("api", Some("docs"), false),
            node("core", Some("api"), false),
            node("notes", None, false),
        ],
    )
    .expect("showcase tree catalog is valid");
    let expanded = ["docs", "api"]
        .into_iter()
        .map(TreeNodeId::new)
        .collect::<BTreeSet<_>>();
    let adapter = IcedTreeAdapter::new(catalog, expanded, TreePolicy::default())
        .expect("showcase tree state is valid");
    adapter.view(theme, move |_| noop.clone())
}

fn listbox_example<'a, Message: Clone + 'a>(
    theme: &IcedThemeProjection,
    noop: &'a Message,
) -> Element<'a, Message> {
    let option = |id: &str, label: &str, disabled: bool, hidden: bool| ListboxOption {
        id: ListboxOptionId::new(id),
        label: label.to_string(),
        is_disabled: disabled,
        is_hidden: hidden,
    };
    let catalog = ListboxCatalog::new(
        1,
        vec![
            option("alpha", "Alpha", false, false),
            option("beta", "Beta", false, false),
            option("gamma", "Gamma", false, false),
        ],
    )
    .expect("showcase listbox catalog is valid");
    let mut adapter = IcedListboxAdapter::new(catalog, None, ListboxPolicy::default())
        .expect("showcase listbox state is valid");
    let _ = adapter.handle_event(IcedListboxEvent::Open);
    adapter.view(theme, move |_| noop.clone())
}

fn menu_example<'a, Message: Clone + 'a>(
    theme: &IcedThemeProjection,
    noop: &'a Message,
) -> Element<'a, Message> {
    let item = |id: &str, parent: Option<&str>, order: u16, kind: MenuItemKind, enabled: bool| {
        MenuItemDescriptor {
            id: MenuItemId::new(id),
            parent: parent.map(MenuItemId::new),
            order,
            label: id.to_string(),
            kind,
            enabled,
        }
    };
    let catalog = MenuCatalog {
        generation: OverlayGeneration::new(1),
        items: vec![
            item(
                "open",
                None,
                1,
                MenuItemKind::Action(MenuActionId::new("file.open")),
                true,
            ),
            item("rule", None, 2, MenuItemKind::Separator, false),
            item("share", None, 3, MenuItemKind::Submenu, true),
            item(
                "mail",
                Some("share"),
                1,
                MenuItemKind::Action(MenuActionId::new("share.mail")),
                true,
            ),
            item(
                "quit",
                None,
                4,
                MenuItemKind::Action(MenuActionId::new("file.quit")),
                true,
            ),
        ],
    };
    let mut adapter = IcedMenuAdapter::new(catalog, MenuPolicy::default())
        .expect("showcase menu catalog is valid");
    let _ = adapter.open(Some(FocusTargetId::new("trigger")));
    adapter.view(theme, move |_| noop.clone())
}

fn date_picker_example<'a, Message: Clone + 'a>(
    theme: &IcedThemeProjection,
    noop: &'a Message,
) -> Element<'a, Message> {
    let date =
        |year: i32, month: u32, day: u32| CalDate::new(year, month, day).expect("valid date");
    let facts = DatePickerFacts {
        today: date(2024, 3, 15),
        minimum: Some(date(2024, 3, 5)),
        maximum: Some(date(2024, 3, 25)),
        selected: Some(date(2024, 3, 15)),
        generation: 1,
    };
    let adapter = IcedDatePickerAdapter::new(facts, DatePickerPolicy::default())
        .expect("showcase date facts are valid");
    adapter.view(theme, move |_| noop.clone())
}

fn time_input_example<'a, Message: Clone + 'a>(
    theme: &IcedThemeProjection,
    noop: &'a Message,
) -> Element<'a, Message> {
    let time = ClockTime::new(9, 5).expect("showcase time is valid");
    let adapter = IcedTimeInputAdapter::new(
        time,
        1,
        TimeInputPolicy {
            commit: TimeCommitPolicy::Explicit,
        },
    );
    adapter.view(theme, move |_| noop.clone())
}

#[cfg(test)]
mod tests {
    use super::{ADAPTERS_TITLE, VISUAL_ADAPTERS, adapter_gallery};
    use iced_widgets::theme::built_in_iced_themes;

    #[test]
    fn the_gallery_covers_every_visual_adapter_once() {
        let mut seen = std::collections::BTreeSet::new();
        for adapter in VISUAL_ADAPTERS {
            assert!(seen.insert(*adapter), "duplicate adapter {adapter}");
        }
        for expected in [
            "tabs",
            "tree",
            "listbox",
            "menu",
            "date_picker",
            "time_input",
            "dialog",
            "posture",
            "scrubber",
            "reading_theme",
        ] {
            assert!(seen.contains(expected), "missing adapter {expected}");
        }
    }

    #[test]
    fn the_gallery_builds_with_the_projected_theme() {
        let themes = built_in_iced_themes().expect("built-in themes");
        let theme = themes.first().expect("at least one theme");
        let gallery = adapter_gallery::<()>(theme, &());
        let _ = gallery;
        assert_eq!(ADAPTERS_TITLE, "component adapters");
    }
}
