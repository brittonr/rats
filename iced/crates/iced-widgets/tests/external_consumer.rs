//! An application that depends only on `iced-widgets` and Ratcore.
//!
//! This test lives outside the crate, so it can use nothing but the public API:
//! no showcase, no evidence files, and no native window. It runs a complete
//! Iced application loop (view, pointer press, message, update, view) against
//! the headless surface and proves the caller-controlled selection contract.

use iced::{Color, Element, Event, Point, mouse};
use iced_widgets::headless::HeadlessSurface;
use iced_widgets::tabs::{IcedTabsAdapter, IcedTabsEvent};
use iced_widgets::theme::{IcedThemeProjection, built_in_iced_themes};
use ratcore::headless_components::{
    TabDescriptor, TabId, TabPanelDescriptor, TabPanelId, TabSlotId, TabsActivationPolicy,
    TabsCatalog, TabsIntent, TabsOrientation,
};

const WIDTH: u32 = 480;
const HEIGHT: u32 = 48;

#[derive(Debug, Clone)]
enum Message {
    Tabs(IcedTabsEvent),
}

struct App {
    tabs: IcedTabsAdapter,
    theme: IcedThemeProjection,
}

impl App {
    fn new() -> Self {
        let names = ["inbox", "drafts", "sent"];
        let catalog = TabsCatalog {
            tabs: names
                .iter()
                .map(|name| TabDescriptor {
                    id: TabId::new(format!("tab.{name}")),
                    panel_id: TabPanelId::new(format!("panel.{name}")),
                    label: name.to_string(),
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
        Self {
            tabs: IcedTabsAdapter::new(
                catalog,
                TabId::new("tab.inbox"),
                TabId::new("tab.inbox"),
                TabsOrientation::Horizontal,
                TabsActivationPolicy::Automatic,
            )
            .expect("valid catalog"),
            theme: built_in_iced_themes().expect("built-in themes")[0].clone(),
        }
    }

    /// The caller owns selection: it accepts every proposal the adapter makes.
    fn update(&mut self, message: Message) {
        let Message::Tabs(event) = message;
        for intent in self.tabs.handle_event(event).intents {
            let TabsIntent::SelectionProposed { tab_id, .. } = intent;
            let _ = self.tabs.commit_selection(tab_id);
        }
    }

    fn view(&self) -> Element<'_, Message> {
        self.tabs.view(&self.theme, Message::Tabs)
    }

    fn selected(&self) -> String {
        self.tabs
            .projection()
            .tabs
            .iter()
            .find(|trigger| trigger.is_selected())
            .map(|trigger| trigger.id.as_str().to_string())
            .expect("exactly one selected tab")
    }
}

/// Presses at each x across the bar and returns the first message that
/// activates `target`.
fn click_for(app: &App, target: &str) -> Message {
    let press = [
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ];
    let mut surface = HeadlessSurface::new(WIDTH, HEIGHT, Color::WHITE).expect("surface");
    for x in (0..WIDTH).step_by(4) {
        let cursor = mouse::Cursor::Available(Point::new(x as f32, app.theme.padding + 2.0));
        for message in surface.dispatch(app.view(), &press, cursor) {
            let Message::Tabs(IcedTabsEvent::Activate(id)) = &message;
            if id.as_str() == target {
                return message;
            }
        }
    }
    panic!("no pointer position activates {target}");
}

#[test]
fn a_consumer_drives_selection_through_view_pointer_message_and_update() {
    let mut app = App::new();
    assert_eq!(app.selected(), "tab.inbox");

    let message = click_for(&app, "tab.sent");
    app.update(message);
    assert_eq!(app.selected(), "tab.sent");

    let message = click_for(&app, "tab.drafts");
    app.update(message);
    assert_eq!(app.selected(), "tab.drafts");
}

#[test]
fn the_same_loop_renders_a_different_frame_after_each_accepted_selection() {
    let mut app = App::new();
    let render = |app: &App| {
        HeadlessSurface::new(WIDTH, HEIGHT, Color::WHITE)
            .expect("surface")
            .render(app.view(), &iced::Theme::Light)
            .blake3()
    };
    let before = render(&app);
    let message = click_for(&app, "tab.drafts");
    app.update(message);

    assert_ne!(before, render(&app));
}
