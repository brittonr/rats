//! Seeded property test: the layout keeps windows disjoint inside the strip and reports
//! exactly what the viewport shows.

use rat_scrolltile::{Axis, SizeConstraint, Strip, StripConfig, compute_layout};
use ratatui_core::layout::Rect;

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
fn rects_stay_disjoint_inside_the_strip_and_the_viewport_agrees() {
    let mut failures = Vec::new();
    for seed in 1..=2000u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let mut strip = Strip::new(StripConfig {
            axis: if rng.below(2) == 0 {
                Axis::Horizontal
            } else {
                Axis::Vertical
            },
            column_gap: rng.below(4) as u16,
            window_gap: rng.below(4) as u16,
            ..Default::default()
        });
        let columns = rng.below(6);
        for column in 0..columns {
            let windows = rng.below(4);
            for stack in 0..windows {
                let width = match rng.below(3) {
                    0 => SizeConstraint::Fixed(rng.below(120) as u16),
                    _ => SizeConstraint::Proportion(1.0),
                };
                let height = match rng.below(3) {
                    0 => SizeConstraint::Fixed(rng.below(40) as u16),
                    _ => SizeConstraint::Proportion(1.0),
                };
                strip.insert_window(column, stack, width, height);
            }
            if rng.below(2) == 0 {
                strip.resize_column(column, SizeConstraint::Fixed(rng.below(120) as u16));
            }
        }
        let viewport_width = rng.below(100) as u16;
        let viewport_height = rng.below(50) as u16;
        let result = compute_layout(&strip, viewport_width, viewport_height);

        // Every strip rect stays inside the reported strip extent on the primary axis.
        let primary_extent = result.strip_extent;
        for (id, rect) in &result.window_rects {
            let (start, size) = match strip.config().axis {
                Axis::Horizontal => (rect.x, rect.width),
                Axis::Vertical => (rect.y, rect.height),
            };
            if start.saturating_add(size) > primary_extent {
                failures.push(format!(
                    "seed {seed}: window {id:?} {rect:?} past extent {primary_extent}"
                ));
            }
        }
        // Distinct windows never overlap.
        let rects: Vec<_> = result.window_rects.iter().collect();
        for (i, (a_id, a)) in rects.iter().enumerate() {
            for (b_id, b) in rects.iter().skip(i + 1) {
                let overlap = a.x < b.x.saturating_add(b.width)
                    && b.x < a.x.saturating_add(a.width)
                    && a.y < b.y.saturating_add(b.height)
                    && b.y < a.y.saturating_add(a.height);
                if overlap {
                    failures.push(format!(
                        "seed {seed}: {a_id:?} {a:?} overlaps {b_id:?} {b:?}"
                    ));
                }
            }
        }
        // The visible list is exactly the windows whose strip rect meets the viewport, with
        // viewport-local rects and no clipping outside the viewport.
        let (vp_primary, vp_cross) = match strip.config().axis {
            Axis::Horizontal => (viewport_width, viewport_height),
            Axis::Vertical => (viewport_height, viewport_width),
        };
        let offset = result.scroll_offset;
        let mut expected: Vec<_> = result
            .window_rects
            .iter()
            .filter(|(_, rect)| {
                let (start, size) = match strip.config().axis {
                    Axis::Horizontal => (rect.x, rect.width),
                    Axis::Vertical => (rect.y, rect.height),
                };
                start < offset.saturating_add(vp_primary) && offset < start.saturating_add(size)
            })
            .map(|(id, _)| *id)
            .collect();
        expected.sort_by_key(|id| format!("{id:?}"));
        let mut actual: Vec<_> = result.visible.iter().map(|window| window.id).collect();
        actual.sort_by_key(|id| format!("{id:?}"));
        if expected != actual {
            failures.push(format!("seed {seed}: visible {actual:?}, expected {expected:?} (offset {offset}, extent {primary_extent}, vp {vp_primary}x{vp_cross})"));
        }
        for window in &result.visible {
            // The visible rect clips only the primary axis (the axis the viewport scrolls) and
            // `fully_visible` reports exactly whether that axis needed no clipping.
            let strip_rect = result.window_rects[&window.id];
            let (strip_start, strip_size, cross_start, cross_size) = match strip.config().axis {
                Axis::Horizontal => (
                    strip_rect.x,
                    strip_rect.width,
                    strip_rect.y,
                    strip_rect.height,
                ),
                Axis::Vertical => (
                    strip_rect.y,
                    strip_rect.height,
                    strip_rect.x,
                    strip_rect.width,
                ),
            };
            let shifted_start = strip_start as i32 - offset as i32;
            let shifted_end = shifted_start + strip_size as i32;
            let clip_start = shifted_start.max(0);
            let clip_end = shifted_end.min(vp_primary as i32);
            let expected = match strip.config().axis {
                Axis::Horizontal => Rect {
                    x: clip_start as u16,
                    y: cross_start,
                    width: (clip_end - clip_start).max(0) as u16,
                    height: cross_size,
                },
                Axis::Vertical => Rect {
                    x: cross_start,
                    y: clip_start as u16,
                    width: cross_size,
                    height: (clip_end - clip_start).max(0) as u16,
                },
            };
            if window.rect != expected {
                failures.push(format!(
                    "seed {seed}: visible {:?} {:?}, expected {expected:?} (offset {offset})",
                    window.id, window.rect
                ));
            }
            let fully = shifted_start >= 0 && shifted_end <= vp_primary as i32;
            if window.fully_visible != fully {
                failures.push(format!(
                    "seed {seed}: visible {:?} fully_visible {} but primary containment is {}",
                    window.id, window.fully_visible, fully
                ));
            }
        }
        if offset > primary_extent.saturating_sub(vp_primary) {
            failures.push(format!(
                "seed {seed}: offset {offset} past the last page ({primary_extent}, {vp_primary})"
            ));
        }
    }
    assert!(failures.is_empty());
}
