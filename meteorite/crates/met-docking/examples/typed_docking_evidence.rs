use std::collections::HashMap;

use met_docking::DockInsertionIndex;
use met_docking::DockNodeId;
use met_docking::DockingLayout;
use met_docking::LegacyZoneName;
use met_docking::PanelId;
use met_docking::SplitRatio;
use met_docking::flexible_layout::LayoutBuilder;

fn main() {
    let panel = PanelId::new("editor");
    let legacy = LegacyZoneName::new("center");
    let node = DockNodeId::from_legacy_name(&legacy);
    let ratio = SplitRatio::new(7_u16, 20_u16).expect("evidence ratio is non-collapsing");
    let insertion = DockInsertionIndex::new(9);
    let tree = LayoutBuilder::simple_zone("center", vec!["editor"]).expect("evidence tree is valid");
    let empty_legacy = DockingLayout {
        zones: HashMap::new(),
        floating_panels: HashMap::new(),
        panel_configs: HashMap::new(),
    };

    println!("schema=typed-docking-evidence-v1");
    println!("identity.panel={panel}");
    println!("identity.legacy-zone={legacy}");
    println!("identity.migrated-node={node}");
    println!(
        "ratio.exact={}/{} ratio.legacy={:.6}",
        ratio.numerator(),
        ratio.denominator(),
        ratio.as_legacy_f32()
    );
    println!(
        "insertion.requested={} insertion.checked={:?} insertion.clamped={}",
        insertion.get(),
        insertion.checked_for_len(2),
        insertion.clamped_for_len(2)
    );
    println!("flexible-layout-v1={}", serde_json::to_string(&tree).expect("tree evidence serializes"));
    println!("legacy-layout-v1={}", serde_json::to_string(&empty_legacy).expect("legacy evidence serializes"));
}
