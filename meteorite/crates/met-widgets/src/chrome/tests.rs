use super::*;

const WIDE: u16 = 80;

fn model() -> ratcore::chrome_primitives::MeteoriteChromeModel {
    ratcore::chrome_primitives::MeteoriteChromeModel::new(
        "title",
        ratcore::chrome_primitives::ChromeSurfaceKind::TitleBar,
        "Title",
        WIDE,
    )
    .with_content_slot("body")
    .with_items(vec![
        ratcore::chrome_primitives::ChromeItem::control("save", "Save", "file.save"),
        ratcore::chrome_primitives::ChromeItem::control("disabled", "Disabled", "file.disabled").with_enabled(false),
    ])
}

#[test]
fn component_projection_classes_include_kind_and_extra_class() {
    let projection = ratcore::chrome_primitives::validate_meteorite_chrome_model(&model());

    assert_eq!(surface_classes(&projection, "consumer"), "met-chrome met-chrome-title-bar consumer");
}

#[test]
fn disabled_controls_do_not_emit_intents() {
    let intents = emitted_intents(&model());

    assert_eq!(intents, vec!["file.save".to_string()]);
}

#[test]
fn item_classes_show_disabled_and_truncated_state() {
    let item = ratcore::chrome_primitives::ChromeItemProjection {
        id: "tiny".to_string(),
        label: "Tiny".to_string(),
        kind: ratcore::chrome_primitives::ChromeItemKind::Control,
        action_id: Some("tiny.open".to_string()),
        enabled: false,
        active: false,
        truncated: true,
        diagnostic: None,
    };

    assert_eq!(item_classes(&item), "met-chrome-item met-chrome-control met-chrome-disabled met-chrome-truncated");
}
