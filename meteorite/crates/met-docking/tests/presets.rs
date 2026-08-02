use met_docking::DockingLayout;
use met_docking::flexible_layout::LayoutPreset;
use met_docking::flexible_layout::LayoutRenderer;
use met_docking::flexible_layout::LayoutTree;
use met_docking::flexible_layout::Rect;

fn validate_preset_renders_cleanly(preset: LayoutPreset) {
    let tree = preset.build().expect("preset should build successfully");
    let renderer = LayoutRenderer::new(&tree);
    let bounds = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    let layout = renderer.render(bounds);

    // Should produce at least one zone
    assert!(!layout.zone_rects.is_empty(), "preset should produce at least one zone rect");

    // No constraint violations
    assert!(layout.violations.is_empty(), "preset should render without violations: {:?}", layout.violations);

    // All rects within bounds
    for (zone_id, rect) in &layout.zone_rects {
        assert!(
            rect.x >= 0.0 && rect.y >= 0.0,
            "zone {:?}: position ({}, {}) should be non-negative",
            zone_id,
            rect.x,
            rect.y
        );
        assert!(rect.x + rect.width <= bounds.width + 0.01, "zone {:?}: right edge exceeds bounds", zone_id);
        assert!(rect.y + rect.height <= bounds.height + 0.01, "zone {:?}: bottom edge exceeds bounds", zone_id);
    }
}

#[test]
fn preset_default_builds_valid_tree() {
    validate_preset_renders_cleanly(LayoutPreset::Default);
}

#[test]
fn preset_focus_builds_valid_tree() {
    validate_preset_renders_cleanly(LayoutPreset::Focus);
}

#[test]
fn preset_split_view_builds_valid_tree() {
    validate_preset_renders_cleanly(LayoutPreset::SplitView);
}

#[test]
fn preset_debug_builds_valid_tree() {
    validate_preset_renders_cleanly(LayoutPreset::Debug);
}

#[test]
fn preset_serialize_deserialize_roundtrip() {
    let tree = LayoutPreset::Default.build().expect("default preset should build");

    let json = serde_json::to_string(&tree).expect("tree should serialize");
    let deserialized: met_docking::flexible_layout::LayoutTree =
        serde_json::from_str(&json).expect("tree should deserialize");

    // Re-render both and compare zone counts (PartialEq on LayoutTree
    // skips serde(skip) cache fields, so compare zone IDs instead)
    let original_zones = tree.get_all_zone_ids();
    let roundtrip_zones = deserialized.get_all_zone_ids();
    assert_eq!(original_zones.len(), roundtrip_zones.len(), "zone count should be preserved across serialization");

    // Rendering should produce equivalent layouts
    let bounds = Rect::new(0.0, 0.0, 1920.0, 1080.0);

    let layout1 = LayoutRenderer::new(&tree).render(bounds);
    let layout2 = LayoutRenderer::new(&deserialized).render(bounds);

    assert_eq!(
        layout1.zone_rects.len(),
        layout2.zone_rects.len(),
        "rendered zone count should match after round-trip"
    );
}

#[test]
fn version_one_tree_payload_round_trips_without_wire_shape_drift() {
    let payload = r#"{"root":{"Zone":{"id":"root","content":{"panels":["editor"],"active_panel":"editor","metadata":{}},"constraints":null}}}"#;
    let tree: LayoutTree = serde_json::from_str(payload).expect("maintained v1 fixture should load");
    let rendered = serde_json::to_value(&tree).expect("maintained v1 fixture should save");
    let expected: serde_json::Value = serde_json::from_str(payload).unwrap();

    assert_eq!(rendered, expected);
}

#[test]
fn malformed_version_one_tree_payloads_fail_closed() {
    let empty_id =
        r#"{"root":{"Zone":{"id":"","content":{"panels":[],"active_panel":null,"metadata":{}},"constraints":null}}}"#;
    let missing_active = r#"{"root":{"Zone":{"id":"root","content":{"panels":["editor"],"active_panel":"missing","metadata":{}},"constraints":null}}}"#;

    assert!(serde_json::from_str::<LayoutTree>(empty_id).is_err());
    assert!(serde_json::from_str::<LayoutTree>(missing_active).is_err());

    let tree = LayoutPreset::Default.build().unwrap();
    let mut malformed_ratio = serde_json::to_value(&tree).unwrap();
    malformed_ratio["root"]["Split"]["ratio"] = serde_json::json!(1.0);
    assert!(serde_json::from_value::<LayoutTree>(malformed_ratio).is_err());
}

#[test]
fn legacy_layout_v1_map_keys_remain_strings_and_validate_identity_relations() {
    let empty_payload = r#"{"zones":{},"floating_panels":{},"panel_configs":{}}"#;
    let layout: DockingLayout = serde_json::from_str(empty_payload).expect("empty v1 layout should load");
    assert_eq!(
        serde_json::to_value(&layout).unwrap(),
        serde_json::from_str::<serde_json::Value>(empty_payload).unwrap()
    );

    let default_layout = DockingLayout::new();
    let mut malformed = serde_json::to_value(default_layout).unwrap();
    let zones = malformed["zones"].as_object_mut().unwrap();
    let first_zone = zones.values_mut().next().unwrap();
    first_zone["active_panel"] = serde_json::Value::String("missing".to_string());
    assert!(serde_json::from_value::<DockingLayout>(malformed).is_err());
}

#[test]
fn preset_by_name_returns_correct_variant() {
    assert!(matches!(LayoutPreset::by_name("default"), Some(LayoutPreset::Default)));
    assert!(matches!(LayoutPreset::by_name("focus"), Some(LayoutPreset::Focus)));
    assert!(matches!(LayoutPreset::by_name("split"), Some(LayoutPreset::SplitView)));
    assert!(matches!(LayoutPreset::by_name("debug"), Some(LayoutPreset::Debug)));
    // Unknown names return Custom variant
    assert!(matches!(LayoutPreset::by_name("something_else"), Some(LayoutPreset::Custom(_))));
}
