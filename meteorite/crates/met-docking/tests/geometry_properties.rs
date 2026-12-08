use met_docking::SplitRatio;
use met_docking::flexible_layout::LayoutRenderer;
use met_docking::flexible_layout::LayoutTree;
use met_docking::flexible_layout::NodeId;
use met_docking::flexible_layout::Rect;
use met_docking::flexible_layout::SplitDirection;
use met_docking::flexible_layout::SplitNodeCreation;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[test]
fn split_geometry_stays_inside_disjoint_and_deterministic() {
    let mut failures = Vec::new();
    for seed in 1..=300u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let mut tree = LayoutTree::new();
        let mut next_id = 0u64;
        for _ in 0..rng.below(6) {
            let zones: Vec<NodeId> = tree.get_all_zone_ids();
            if zones.is_empty() {
                break;
            }
            let target = zones[rng.below(zones.len())].clone();
            let direction = if rng.below(2) == 0 {
                SplitDirection::Horizontal
            } else {
                SplitDirection::Vertical
            };
            let denominator = 2 + rng.below(9) as u32;
            let numerator = 1 + rng.below(denominator as usize - 1) as u32;
            let ratio = SplitRatio::new(numerator, denominator).expect("valid ratio");
            next_id += 1;
            let creation = SplitNodeCreation::new(
                tree.generation(),
                NodeId::generated(format!("zone-{next_id}")),
                NodeId::generated(format!("split-{next_id}")),
            );
            let _ = tree.split_zone(&target, direction, ratio, rng.below(2) == 0, creation);
        }
        let bounds = Rect::new(0.0, 0.0, 1.0 + rng.below(200) as f32, 1.0 + rng.below(120) as f32);
        let layout = LayoutRenderer::new(&tree).render(bounds);
        let again = LayoutRenderer::new(&tree).render(bounds);

        if layout.zone_rects.len() != tree.get_all_zone_ids().len() {
            failures.push(format!(
                "seed {seed}: {} rects for {} zones",
                layout.zone_rects.len(),
                tree.get_all_zone_ids().len()
            ));
        }
        let mut rects: Vec<_> = layout.zone_rects.iter().collect();
        rects.sort_by_key(|(id, _)| id.as_str().to_string());
        for (id, rect) in &rects {
            if rect.x < bounds.x - 0.001
                || rect.y < bounds.y - 0.001
                || rect.x + rect.width > bounds.x + bounds.width + 0.001
                || rect.y + rect.height > bounds.y + bounds.height + 0.001
            {
                failures.push(format!("seed {seed}: zone {id:?} {rect:?} outside {bounds:?}"));
            }
            if rect.width < 0.0 || rect.height < 0.0 {
                failures.push(format!("seed {seed}: zone {id:?} {rect:?} is negative"));
            }
        }
        for (i, (a_id, a)) in rects.iter().enumerate() {
            for (b_id, b) in rects.iter().skip(i + 1) {
                let overlap = a.x < b.x + b.width - 0.001
                    && b.x < a.x + a.width - 0.001
                    && a.y < b.y + b.height - 0.001
                    && b.y < a.y + a.height - 0.001;
                if overlap {
                    failures.push(format!("seed {seed}: {a_id:?} {a:?} overlaps {b_id:?} {b:?}"));
                }
            }
        }
        for handle in &layout.split_handles {
            if handle.rect.x < bounds.x - 0.001
                || handle.rect.y < bounds.y - 0.001
                || handle.rect.x + handle.rect.width > bounds.x + bounds.width + 0.001
                || handle.rect.y + handle.rect.height > bounds.y + bounds.height + 0.001
            {
                failures.push(format!("seed {seed}: handle {:?} {:?} outside {bounds:?}", handle.id, handle.rect));
            }
        }
        if !layout.violations.is_empty() {
            failures.push(format!("seed {seed}: violations {:?}", layout.violations));
        }
        if layout.zone_rects != again.zone_rects || layout.split_handles != again.split_handles {
            failures.push(format!("seed {seed}: rendering is not deterministic"));
        }
    }
    assert!(failures.is_empty());
}
