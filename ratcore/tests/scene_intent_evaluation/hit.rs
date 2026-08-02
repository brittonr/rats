use std::collections::BTreeMap;

use super::model::{
    Affine, CandidateItem, CandidateScene, Diagnostic, Geometry, HitRegion, InteractionSense,
    Point, Rectangle,
};
use super::validation::{validate_points, validate_scene};

pub(super) fn validate_projected_geometry(scene: &CandidateScene) -> Result<(), Diagnostic> {
    let item_map = scene
        .items
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect::<BTreeMap<_, _>>();
    for item in &scene.items {
        let transform = world_affine(item, &item_map);
        if geometry_bounds(&item.geometry)
            .is_some_and(|bounds| transformed_rectangle(bounds, transform).is_none())
        {
            return Err(Diagnostic::CoordinateOverflow);
        }
        if item
            .clip
            .is_some_and(|clip| transformed_rectangle(clip, transform).is_none())
        {
            return Err(Diagnostic::CoordinateOverflow);
        }
    }
    Ok(())
}

pub fn derive_hit_regions(scene: &CandidateScene) -> Result<Vec<HitRegion>, Diagnostic> {
    validate_scene(scene)?;
    let item_map = scene
        .items
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect::<BTreeMap<_, _>>();
    let mut regions = Vec::new();

    for item in &scene.items {
        let Some(hit) = item.hit else {
            continue;
        };
        if hit.sense == InteractionSense::Decorative || !ancestors_visible(item, &item_map) {
            continue;
        }
        let Some(local_bounds) = geometry_bounds(&item.geometry) else {
            continue;
        };
        let world_transform = world_affine(item, &item_map);
        let Some(mut world_bounds) = transformed_rectangle(local_bounds, world_transform) else {
            return Err(Diagnostic::CoordinateOverflow);
        };

        for ancestor in ancestor_chain(item, &item_map) {
            if let Some(clip) = ancestor.clip {
                let transform = world_affine(ancestor, &item_map);
                let Some(world_clip) = transformed_rectangle(clip, transform) else {
                    return Err(Diagnostic::CoordinateOverflow);
                };
                let Some(clipped) = intersection(world_bounds, world_clip) else {
                    world_bounds.width = 0.0;
                    world_bounds.height = 0.0;
                    break;
                };
                world_bounds = clipped;
            }
        }
        if world_bounds.width == 0.0 || world_bounds.height == 0.0 {
            continue;
        }
        regions.push(HitRegion {
            item_order: item.order,
            z: item.z,
            target_id: hit.target_id,
            sense: hit.sense,
            bounds: world_bounds,
        });
    }

    regions.sort_by(|left, right| {
        right
            .z
            .cmp(&left.z)
            .then_with(|| right.item_order.cmp(&left.item_order))
            .then_with(|| left.target_id.cmp(&right.target_id))
    });
    Ok(regions)
}

fn ancestors_visible<'a>(
    item: &'a CandidateItem,
    items: &BTreeMap<&'a str, &'a CandidateItem>,
) -> bool {
    ancestor_chain(item, items)
        .into_iter()
        .all(|ancestor| ancestor.visible)
}

fn ancestor_chain<'a>(
    item: &'a CandidateItem,
    items: &BTreeMap<&'a str, &'a CandidateItem>,
) -> Vec<&'a CandidateItem> {
    let mut chain = vec![item];
    let mut next = item.parent.as_deref();
    while let Some(parent_id) = next {
        let Some(parent) = items.get(parent_id).copied() else {
            break;
        };
        chain.push(parent);
        next = parent.parent.as_deref();
    }
    chain.reverse();
    chain
}

fn world_affine<'a>(
    item: &'a CandidateItem,
    items: &BTreeMap<&'a str, &'a CandidateItem>,
) -> Affine {
    ancestor_chain(item, items)
        .into_iter()
        .fold(Affine::IDENTITY, |parent, child| {
            compose(parent, child.transform)
        })
}

fn compose(parent: Affine, child: Affine) -> Affine {
    Affine {
        xx: parent.xx * child.xx + parent.xy * child.yx,
        yx: parent.yx * child.xx + parent.yy * child.yx,
        xy: parent.xx * child.xy + parent.xy * child.yy,
        yy: parent.yx * child.xy + parent.yy * child.yy,
        dx: parent.xx * child.dx + parent.xy * child.dy + parent.dx,
        dy: parent.yx * child.dx + parent.yy * child.dy + parent.dy,
    }
}

fn geometry_bounds(geometry: &Geometry) -> Option<Rectangle> {
    match geometry {
        Geometry::Group => None,
        Geometry::Rectangle(rectangle) => Some(*rectangle),
        Geometry::Line { start, end } => Some(bounds_for_points(&[*start, *end])),
        Geometry::Polyline(points) => Some(bounds_for_points(points)),
        Geometry::Circle { center, radius } => Some(Rectangle {
            x: center.x - radius,
            y: center.y - radius,
            width: radius * 2.0,
            height: radius * 2.0,
        }),
    }
}

fn bounds_for_points(points: &[Point]) -> Rectangle {
    let min_x = points
        .iter()
        .map(|point| point.x)
        .fold(f64::INFINITY, f64::min);
    let max_x = points
        .iter()
        .map(|point| point.x)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = points
        .iter()
        .map(|point| point.y)
        .fold(f64::INFINITY, f64::min);
    let max_y = points
        .iter()
        .map(|point| point.y)
        .fold(f64::NEG_INFINITY, f64::max);
    Rectangle {
        x: min_x,
        y: min_y,
        width: max_x - min_x,
        height: max_y - min_y,
    }
}

fn transformed_rectangle(rectangle: Rectangle, transform: Affine) -> Option<Rectangle> {
    let points = [
        Point {
            x: rectangle.x,
            y: rectangle.y,
        },
        Point {
            x: rectangle.x + rectangle.width,
            y: rectangle.y,
        },
        Point {
            x: rectangle.x,
            y: rectangle.y + rectangle.height,
        },
        Point {
            x: rectangle.x + rectangle.width,
            y: rectangle.y + rectangle.height,
        },
    ]
    .map(|point| Point {
        x: transform.xx * point.x + transform.xy * point.y + transform.dx,
        y: transform.yx * point.x + transform.yy * point.y + transform.dy,
    });
    if validate_points(&points).is_err() {
        return None;
    }
    Some(bounds_for_points(&points))
}

fn intersection(left: Rectangle, right: Rectangle) -> Option<Rectangle> {
    let x = left.x.max(right.x);
    let y = left.y.max(right.y);
    let far_x = (left.x + left.width).min(right.x + right.width);
    let far_y = (left.y + left.height).min(right.y + right.height);
    (far_x > x && far_y > y).then_some(Rectangle {
        x,
        y,
        width: far_x - x,
        height: far_y - y,
    })
}
