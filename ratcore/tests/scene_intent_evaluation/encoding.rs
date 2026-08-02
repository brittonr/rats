use std::collections::BTreeSet;

use super::model::{Affine, CandidateItem, CandidateScene, Geometry, InteractionSense, Rectangle};

pub(super) fn canonical_scene(scene: &CandidateScene) -> String {
    let mut output = format!("scene|{}|{}", scene.id, scene.generation);
    append_set(&mut output, "semantic", &scene.semantic_ids);
    append_set(&mut output, "hit", &scene.hit_target_ids);
    let mut items = scene.items.iter().collect::<Vec<_>>();
    items.sort_by_key(|item| (item.z, item.order, item.id.as_str()));
    for item in items {
        append_item(&mut output, item);
    }
    output
}

fn append_set(output: &mut String, label: &str, values: &BTreeSet<u64>) {
    output.push('|');
    output.push_str(label);
    for value in values {
        output.push(':');
        output.push_str(&value.to_string());
    }
}

fn append_item(output: &mut String, item: &CandidateItem) {
    use std::fmt::Write as _;
    let parent = item.parent.as_deref().unwrap_or("-");
    let fill = item.paint.fill_role.as_deref().unwrap_or("-");
    let stroke = item.paint.stroke_role.as_deref().unwrap_or("-");
    let sense = match item.hit.map(|hit| hit.sense) {
        Some(InteractionSense::Activate) => "activate",
        Some(InteractionSense::Disabled) => "disabled",
        Some(InteractionSense::PassThrough) => "pass-through",
        Some(InteractionSense::Decorative) => "decorative",
        None => "-",
    };
    let _ = write!(
        output,
        "|item:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}",
        item.id,
        item.generation,
        parent,
        item.z,
        item.order,
        item.visible,
        fill,
        stroke,
        item.semantic_id.unwrap_or_default(),
        item.hit.map_or(0, |hit| hit.target_id),
        sense
    );
    append_affine(output, item.transform);
    if let Some(clip) = item.clip {
        output.push_str("|clip");
        append_rectangle(output, clip);
    }
    append_geometry(output, &item.geometry);
}

fn append_affine(output: &mut String, transform: Affine) {
    use std::fmt::Write as _;
    for value in [
        transform.xx,
        transform.yx,
        transform.xy,
        transform.yy,
        transform.dx,
        transform.dy,
    ] {
        let _ = write!(output, ":{:016x}", value.to_bits());
    }
}

fn append_geometry(output: &mut String, geometry: &Geometry) {
    use std::fmt::Write as _;
    match geometry {
        Geometry::Group => output.push_str("|group"),
        Geometry::Rectangle(rectangle) => {
            output.push_str("|rect");
            append_rectangle(output, *rectangle);
        }
        Geometry::Line { start, end } => {
            let _ = write!(
                output,
                "|line:{:016x}:{:016x}:{:016x}:{:016x}",
                start.x.to_bits(),
                start.y.to_bits(),
                end.x.to_bits(),
                end.y.to_bits()
            );
        }
        Geometry::Polyline(points) => {
            output.push_str("|poly");
            for point in points {
                let _ = write!(
                    output,
                    ":{:016x}:{:016x}",
                    point.x.to_bits(),
                    point.y.to_bits()
                );
            }
        }
        Geometry::Circle { center, radius } => {
            let _ = write!(
                output,
                "|circle:{:016x}:{:016x}:{:016x}",
                center.x.to_bits(),
                center.y.to_bits(),
                radius.to_bits()
            );
        }
    }
}

fn append_rectangle(output: &mut String, rectangle: Rectangle) {
    use std::fmt::Write as _;
    let _ = write!(
        output,
        ":{:016x}:{:016x}:{:016x}:{:016x}",
        rectangle.x.to_bits(),
        rectangle.y.to_bits(),
        rectangle.width.to_bits(),
        rectangle.height.to_bits()
    );
}
