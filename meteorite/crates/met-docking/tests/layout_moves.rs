use met_docking::DockInsertionIndex;
use met_docking::DockingLayout;
use met_docking::LegacyZoneName;
use met_docking::PanelId;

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
