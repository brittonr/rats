use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use met_docking::PanelId;
use met_docking::SplitRatio;
use met_docking::flexible_layout::ContainerLayout;
use met_docking::flexible_layout::ContainerNodeCreation;
use met_docking::flexible_layout::LayoutGeneration;
use met_docking::flexible_layout::LayoutNode;
use met_docking::flexible_layout::LayoutTree;
use met_docking::flexible_layout::NodeId;
use met_docking::flexible_layout::SplitDirection;
use met_docking::flexible_layout::SplitNodeCreation;
use met_docking::flexible_layout::ZoneContent;

fn panel(value: &str) -> PanelId {
    PanelId::new(value)
}

fn ratio(value: f32) -> SplitRatio {
    SplitRatio::try_from_legacy_f32(value).expect("test ratio must be finite and non-collapsing")
}

fn split_creation(generation: LayoutGeneration) -> SplitNodeCreation {
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    let value = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    SplitNodeCreation::new(
        generation,
        NodeId::new(format!("test.zone.{value}")),
        NodeId::new(format!("test.split.{value}")),
    )
}

#[test]
fn new_tree_has_single_root_zone() {
    let tree = LayoutTree::new();
    let zones = tree.get_all_zone_ids();
    assert_eq!(zones.len(), 1, "new tree should have exactly one zone");
    assert!(tree.root().is_zone(), "root should be a zone node");
}

#[test]
fn split_zone_creates_two_children() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();

    let new_zone_id = tree
        .split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()))
        .expect("split should succeed");

    let zones = tree.get_all_zone_ids();
    assert_eq!(zones.len(), 2, "split should produce two zones");
    assert!(tree.root().is_split(), "root should become a split node");
    // Both the original and new zone should exist
    assert!(tree.find_zone(&root_id).is_some(), "original zone should still exist");
    assert!(tree.find_zone(&new_zone_id).is_some(), "new zone should exist");
}

#[test]
fn split_creation_rejects_duplicate_and_stale_ids_atomically() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();
    let generation = tree.generation();
    let duplicate = SplitNodeCreation::new(generation, root_id.clone(), NodeId::new("test.duplicate.split"));
    let result = tree.split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, duplicate);
    assert!(matches!(result, Err(met_docking::flexible_layout::TreeError::DuplicateNodeId(_))));
    assert_eq!(tree.get_all_zone_ids(), vec![root_id.clone()]);
    assert_eq!(tree.generation(), generation);

    let accepted = split_creation(tree.generation());
    tree.split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, accepted)
        .expect("current supplied IDs");
    let zones_before = tree.get_all_zone_ids();
    let stale = SplitNodeCreation::new(generation, NodeId::new("test.stale.zone"), NodeId::new("test.stale.split"));
    let result = tree.split_zone(&zones_before[0], SplitDirection::Horizontal, ratio(0.5), false, stale);
    assert!(matches!(result, Err(met_docking::flexible_layout::TreeError::StaleGeneration { .. })));
    assert_eq!(tree.get_all_zone_ids(), zones_before);
}

#[test]
fn splitting_past_the_depth_limit_is_an_error_that_leaves_the_tree_unchanged() {
    let mut tree = LayoutTree::new();
    let mut target = tree.get_all_zone_ids()[0].clone();

    for _ in 0..200 {
        let zones_before = tree.get_all_zone_ids();
        let split =
            tree.split_zone(&target, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()));
        match split {
            Ok(new_zone) => target = new_zone,
            Err(error) => {
                assert!(matches!(error, met_docking::flexible_layout::TreeError::MaxDepthExceeded(_)), "{error:?}");
                assert_eq!(tree.get_all_zone_ids(), zones_before);
                return;
            }
        }
    }
    panic!("the depth limit was never reported");
}

#[test]
fn split_zone_invalid_ratio_errors() {
    assert!(SplitRatio::try_from_legacy_f32(0.0).is_err());
    assert!(SplitRatio::try_from_legacy_f32(1.0).is_err());
    assert!(SplitRatio::try_from_legacy_f32(f32::NAN).is_err());

    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();
    let result =
        tree.split_zone(&root_id, SplitDirection::Horizontal, ratio(0.1), false, split_creation(tree.generation()));
    assert!(result.is_ok(), "non-collapsing ratio should succeed");
}

#[test]
fn extreme_valid_split_ratios_survive_v1_json_round_trip() {
    for ratio in [
        SplitRatio::new(1_u32, u32::MAX).unwrap(),
        SplitRatio::new(u32::MAX - 1, u32::MAX).unwrap(),
    ] {
        let mut tree = LayoutTree::new();
        let root_id = tree.get_all_zone_ids()[0].clone();
        tree.split_zone(&root_id, SplitDirection::Horizontal, ratio, false, split_creation(tree.generation()))
            .expect("valid split");

        let json = serde_json::to_string(&tree).expect("v1 JSON");
        let restored: LayoutTree = serde_json::from_str(&json).expect("valid v1 split");
        assert_eq!(restored.get_all_zone_ids(), tree.get_all_zone_ids());
        assert!(restored.root().is_split());
    }
}

#[test]
fn merge_zones_restores_single_zone() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();

    // Split
    let new_zone_id = tree
        .split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()))
        .expect("split should succeed");
    assert_eq!(tree.get_all_zone_ids().len(), 2);

    // Merge
    let merged_id = tree.merge_zones(&root_id, &new_zone_id).expect("merge should succeed");

    let zones = tree.get_all_zone_ids();
    assert_eq!(zones.len(), 1, "merge should leave one zone");
    assert!(tree.root().is_zone(), "root should be a zone after merge");
    assert!(tree.find_zone(&merged_id).is_some(), "merged zone should exist");
}

#[test]
fn merging_a_zone_with_itself_is_rejected_and_loses_nothing() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();
    let other = tree
        .split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()))
        .unwrap();
    tree.add_panel_to_zone(&other, panel("keep")).unwrap();

    let result = tree.merge_zones(&root_id, &root_id);

    assert!(result.is_err());
    assert_eq!(tree.get_all_zone_ids().len(), 2);
    assert_eq!(tree.find_panel_zone(&panel("keep")), Some(other));
}

#[test]
fn merging_two_children_of_a_container_keeps_the_other_children() {
    let zone = |id: &str, panel_id: &str| {
        let mut content = ZoneContent::new();
        content.add_panel(panel(panel_id));
        LayoutNode::Zone {
            id: NodeId::new(id),
            content,
            constraints: None,
        }
    };
    let mut tree = LayoutTree::from_root(LayoutNode::Container {
        id: NodeId::new("c"),
        layout: ContainerLayout::Tabs,
        children: vec![zone("a", "pa"), zone("b", "pb"), zone("x", "px")],
        active_child: Some(0),
    });

    let merged = tree.merge_zones(&NodeId::new("a"), &NodeId::new("b")).expect("siblings merge");

    assert_eq!(merged, NodeId::new("a"));
    assert_eq!(tree.get_all_zone_ids().len(), 2);
    assert_eq!(tree.find_panel_zone(&panel("pa")), Some(NodeId::new("a")));
    assert_eq!(tree.find_panel_zone(&panel("pb")), Some(NodeId::new("a")));
    assert_eq!(tree.find_panel_zone(&panel("px")), Some(NodeId::new("x")));
}

#[test]
fn moving_a_panel_to_a_missing_or_non_zone_node_leaves_it_in_place() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();
    tree.add_panel_to_zone(&root_id, panel("p")).unwrap();
    tree.split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()))
        .unwrap();
    let split_id = tree.root().id().clone();

    assert!(tree.move_panel(&panel("p"), &NodeId::new("missing"), None).is_err());
    assert!(tree.move_panel(&panel("p"), &split_id, None).is_err());

    assert_eq!(tree.find_panel_zone(&panel("p")), Some(root_id));
}

fn container_creation(tree: &LayoutTree, id: &str) -> ContainerNodeCreation {
    ContainerNodeCreation::new(tree.generation(), NodeId::new(id))
}

#[test]
fn grouping_sibling_zones_in_a_container_leaves_each_zone_once() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();
    let other = tree
        .split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()))
        .unwrap();
    tree.add_panel_to_zone(&other, panel("p")).unwrap();

    tree.create_container(&[root_id.clone(), other.clone()], ContainerLayout::Tabs, container_creation(&tree, "c"))
        .expect("siblings can be grouped");

    let mut zones = tree.get_all_zone_ids();
    zones.sort();
    let mut expected = vec![root_id, other.clone()];
    expected.sort();
    assert_eq!(zones, expected, "each zone must appear exactly once");
    assert_eq!(tree.find_panel_zone(&panel("p")), Some(other));
    let json = serde_json::to_string(&tree).expect("serializes");
    serde_json::from_str::<LayoutTree>(&json).expect("a grouped layout reloads");
}

#[test]
fn zones_that_are_not_siblings_cannot_be_grouped() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();
    let other = tree
        .split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()))
        .unwrap();
    let third = tree
        .split_zone(&other, SplitDirection::Vertical, ratio(0.5), false, split_creation(tree.generation()))
        .unwrap();
    let zones_before = tree.get_all_zone_ids();

    let result =
        tree.create_container(&[root_id.clone(), third.clone()], ContainerLayout::Tabs, container_creation(&tree, "c"));
    let duplicate =
        tree.create_container(&[other.clone(), other], ContainerLayout::Tabs, container_creation(&tree, "d"));

    assert!(result.is_err());
    assert!(duplicate.is_err());
    assert_eq!(tree.get_all_zone_ids(), zones_before);
}

#[test]
fn swap_zones_exchanges_content() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();

    // Add panels to root zone
    tree.add_panel_to_zone(&root_id, panel("panel_a")).unwrap();
    tree.add_panel_to_zone(&root_id, panel("panel_b")).unwrap();

    // Split to create second zone
    let new_zone_id = tree
        .split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()))
        .expect("split should succeed");

    // Add panels to new zone
    tree.add_panel_to_zone(&new_zone_id, panel("panel_c")).unwrap();

    // Use the operation executor to swap
    use met_docking::flexible_layout::LayoutOperation;
    use met_docking::flexible_layout::LayoutOperationExecutor;
    let mut executor = LayoutOperationExecutor::new();
    executor
        .execute(
            LayoutOperation::SwapZones {
                zone1_id: root_id.clone(),
                zone2_id: new_zone_id.clone(),
            },
            &mut tree,
        )
        .expect("swap should succeed");

    // After swap, root zone should have panel_c, new zone should have panel_a and panel_b
    let root_panels = tree.find_zone(&root_id).unwrap().zone_content().unwrap().panels.clone();
    let new_panels = tree.find_zone(&new_zone_id).unwrap().zone_content().unwrap().panels.clone();

    assert_eq!(root_panels, vec!["panel_c"]);
    assert!(new_panels.contains(&panel("panel_a")));
    assert!(new_panels.contains(&panel("panel_b")));
}

#[test]
fn add_panel_to_zone() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();

    tree.add_panel_to_zone(&root_id, panel("test_panel")).expect("add panel should succeed");

    let content = tree.find_zone(&root_id).unwrap().zone_content().unwrap();
    assert!(content.panels.contains(&panel("test_panel")));

    // Panel cache should be updated
    assert_eq!(tree.find_panel_zone(&panel("test_panel")), Some(root_id));
}

#[test]
fn remove_panel_from_zone() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();

    tree.add_panel_to_zone(&root_id, panel("panel_x")).unwrap();
    assert!(tree.find_panel_zone(&panel("panel_x")).is_some());

    tree.remove_panel(&panel("panel_x")).expect("remove should succeed");

    let content = tree.find_zone(&root_id).unwrap().zone_content().unwrap();
    assert!(!content.panels.contains(&panel("panel_x")));
    assert!(tree.find_panel_zone(&panel("panel_x")).is_none());
}

#[test]
fn move_panel_between_zones() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();

    tree.add_panel_to_zone(&root_id, panel("movable")).unwrap();

    let new_zone_id = tree
        .split_zone(&root_id, SplitDirection::Vertical, ratio(0.5), false, split_creation(tree.generation()))
        .expect("split should succeed");

    tree.move_panel(&panel("movable"), &new_zone_id, None).expect("move should succeed");

    // Panel should be in new zone, not old zone
    let root_content = tree.find_zone(&root_id).unwrap().zone_content().unwrap();
    assert!(!root_content.panels.contains(&panel("movable")));

    let new_content = tree.find_zone(&new_zone_id).unwrap().zone_content().unwrap();
    assert!(new_content.panels.contains(&panel("movable")));

    assert_eq!(tree.find_panel_zone(&panel("movable")), Some(new_zone_id));
}

#[test]
fn find_zone_by_panel() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();

    tree.add_panel_to_zone(&root_id, panel("findme")).unwrap();

    let found = tree.find_panel_zone(&panel("findme"));
    assert_eq!(found, Some(root_id));

    let not_found = tree.find_panel_zone(&panel("nonexistent"));
    assert_eq!(not_found, None);
}

#[test]
fn deeply_nested_split_up_to_depth_limit() {
    let mut tree = LayoutTree::new();

    // Split repeatedly to build depth. Each split increases depth by 1.
    // The limit is 100. We should be able to get to depth ~90 safely.
    for i in 0..20 {
        let zones = tree.get_all_zone_ids();
        // Always split the last zone to increase depth linearly
        let target = zones.last().unwrap().clone();
        let result =
            tree.split_zone(&target, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()));
        assert!(result.is_ok(), "split at depth {} should succeed, got {:?}", i, result.err());
    }

    // Tree should have 21 zones (1 initial + 20 splits, each adding 1)
    assert_eq!(tree.get_all_zone_ids().len(), 21);
}

#[test]
fn remove_last_panel_does_not_crash() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();

    tree.add_panel_to_zone(&root_id, panel("only_panel")).unwrap();
    tree.remove_panel(&panel("only_panel")).expect("remove should succeed");

    // Zone should still exist with no panels
    let content = tree.find_zone(&root_id).unwrap().zone_content().unwrap();
    assert!(content.panels.is_empty());
    assert!(content.active_panel.is_none());
}

#[test]
fn cache_consistency_after_operations() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();

    // Add panels
    tree.add_panel_to_zone(&root_id, panel("p1")).unwrap();
    tree.add_panel_to_zone(&root_id, panel("p2")).unwrap();

    // Split
    let zone2 = tree
        .split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()))
        .unwrap();

    // Move panel
    tree.move_panel(&panel("p2"), &zone2, None).unwrap();

    // Add another panel
    tree.add_panel_to_zone(&zone2, panel("p3")).unwrap();

    // Verify caches match actual tree state
    assert_eq!(tree.find_panel_zone(&panel("p1")), Some(root_id.clone()));
    assert_eq!(tree.find_panel_zone(&panel("p2")), Some(zone2.clone()));
    assert_eq!(tree.find_panel_zone(&panel("p3")), Some(zone2.clone()));

    // Zone IDs in cache should match tree traversal
    let zone_ids = tree.get_all_zone_ids();
    assert_eq!(zone_ids.len(), 2);
    assert!(zone_ids.contains(&root_id));
    assert!(zone_ids.contains(&zone2));

    // Panels should be in the right zones
    let root_panels = tree.find_zone(&root_id).unwrap().zone_content().unwrap();
    assert_eq!(root_panels.panels, vec!["p1"]);

    let zone2_panels = tree.find_zone(&zone2).unwrap().zone_content().unwrap();
    assert!(zone2_panels.panels.contains(&panel("p2")));
    assert!(zone2_panels.panels.contains(&panel("p3")));
}

#[test]
fn adding_a_panel_docked_elsewhere_moves_it_so_each_panel_has_one_zone() {
    let mut tree = LayoutTree::new();
    let root_id = tree.get_all_zone_ids()[0].clone();
    let other = tree
        .split_zone(&root_id, SplitDirection::Horizontal, ratio(0.5), false, split_creation(tree.generation()))
        .unwrap();
    tree.add_panel_to_zone(&root_id, panel("p")).unwrap();
    tree.add_panel_to_zone(&root_id, panel("q")).unwrap();

    tree.add_panel_to_zone(&other, panel("p")).unwrap();
    tree.add_panel_to_zone_at(&other, panel("q"), met_docking::DockInsertionIndex::new(0)).unwrap();

    let panels_of = |zone: &NodeId| tree.find_zone(zone).unwrap().zone_content().unwrap().panels.clone();
    assert_eq!(panels_of(&root_id), Vec::<PanelId>::new());
    assert_eq!(panels_of(&other), vec![panel("q"), panel("p")]);
    assert_eq!(tree.find_panel_zone(&panel("p")), Some(other.clone()));
    let json = serde_json::to_string(&tree).expect("serializes");
    serde_json::from_str::<LayoutTree>(&json).expect("each panel has one owning zone");
}
