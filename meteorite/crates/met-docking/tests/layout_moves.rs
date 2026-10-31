use met_docking::DockInsertionIndex;
use met_docking::DockingLayout;
use met_docking::LegacyZoneName;
use met_docking::PanelId;
use met_docking::flexible_layout::FlexibleLayoutAdapter;

fn zone(name: &str) -> LegacyZoneName {
    LegacyZoneName::new(name)
}

#[test]
fn moving_to_a_missing_zone_leaves_the_panel_where_it_was() {
    let mut layout = DockingLayout::new();
    let nodes = PanelId::new("nodes_panel");

    let result = layout.move_panel(&nodes, &zone("nowhere"), None);

    assert!(result.is_err());
    assert_eq!(layout.find_panel_zone(&nodes), Some(zone("left")));
}

#[test]
fn docking_to_a_missing_zone_keeps_the_panel_floating() {
    let mut layout = DockingLayout::new();
    let flow = PanelId::new("flow_view");
    layout.float_panel(&flow, 10.0, 10.0).unwrap();

    assert!(layout.dock_floating_panel(&flow, &zone("nowhere")).is_err());
    assert!(layout.move_panel(&flow, &zone("nowhere"), None).is_err());

    assert!(layout.is_panel_floating(&flow));
    assert_eq!(layout.find_panel_zone(&flow), None);
}

#[test]
fn moving_a_floating_panel_into_a_zone_honors_the_insertion_index() {
    let mut layout = DockingLayout::new();
    let flow = PanelId::new("flow_view");
    layout.float_panel(&flow, 10.0, 10.0).unwrap();

    layout.move_panel(&flow, &zone("left"), Some(DockInsertionIndex::new(0))).unwrap();

    let left = layout.get_zone(&zone("left")).unwrap();
    assert_eq!(left.panels, vec![flow, PanelId::new("nodes_panel")]);
}

#[test]
fn flexible_adapter_docking_to_a_missing_zone_keeps_the_panel_floating() {
    let mut adapter = FlexibleLayoutAdapter::new().unwrap();
    let nodes = PanelId::new("nodes_panel");
    adapter.float_panel(&nodes, 10.0, 20.0).unwrap();

    assert!(adapter.move_panel(&nodes, &zone("nowhere"), None).is_err());

    assert!(adapter.is_panel_floating(&nodes));
    assert_eq!(adapter.find_panel_zone(&nodes), None);
}

#[test]
fn flexible_adapter_adding_a_floating_panel_to_a_zone_docks_it() {
    let mut adapter = FlexibleLayoutAdapter::new().unwrap();
    let nodes = PanelId::new("nodes_panel");
    adapter.float_panel(&nodes, 10.0, 20.0).unwrap();

    adapter.add_panel_to_zone(&zone("left_top"), nodes.clone()).unwrap();

    assert_eq!(adapter.find_panel_zone(&nodes), Some(zone("left_top")));
    assert!(!adapter.is_panel_floating(&nodes), "a docked panel is not also floating");
}
