use std::collections::{BTreeMap, BTreeSet};

use super::encoding::canonical_scene;
use super::model::{
    Affine, CandidateItem, CandidateScene, Diagnostic, ExcludedOperation, Geometry,
    MAX_ABSOLUTE_COORDINATE, MAX_ITEMS, MAX_POLYLINE_POINTS, Point, Rectangle, ValidatedScene,
};

const THEME_ROLES: [&str; 5] = [
    "canvas.background",
    "canvas.foreground",
    "canvas.accent",
    "canvas.warning",
    "canvas.disabled",
];

pub fn validate_scene(scene: &CandidateScene) -> Result<ValidatedScene, Diagnostic> {
    validate_identity(&scene.id)?;
    if scene.generation == 0 {
        return Err(Diagnostic::InvalidGeneration);
    }
    if scene.items.len() > MAX_ITEMS {
        return Err(Diagnostic::ExcessiveItems);
    }

    let mut identities = BTreeSet::new();
    let mut orders = BTreeSet::new();
    let mut prior_items = BTreeMap::new();
    for item in &scene.items {
        validate_identity(&item.id)?;
        if !identities.insert(item.id.as_str()) {
            return Err(Diagnostic::DuplicateItemIdentity);
        }
        if !orders.insert(item.order) {
            return Err(Diagnostic::InvalidOrder);
        }
        if item.generation != scene.generation {
            return Err(Diagnostic::StaleGeneration);
        }
        validate_affine(item.transform)?;
        if let Some(clip) = item.clip {
            validate_rectangle(clip).map_err(|_| Diagnostic::InvalidClip)?;
        }
        validate_geometry(&item.geometry)?;
        validate_paint(item)?;
        validate_references(scene, item)?;
        validate_parent(item, &prior_items)?;
        prior_items.insert(item.id.as_str(), item);
    }

    super::hit::validate_projected_geometry(scene)?;
    let canonical = canonical_scene(scene);
    let hash = blake3::hash(canonical.as_bytes()).to_hex().to_string();
    if scene
        .expected_hash
        .as_ref()
        .is_some_and(|value| value != &hash)
    {
        return Err(Diagnostic::StaleHash);
    }
    Ok(ValidatedScene { canonical, hash })
}

pub const fn reject_excluded(operation: ExcludedOperation) -> Diagnostic {
    Diagnostic::UnsupportedOperation(operation)
}

fn validate_identity(value: &str) -> Result<(), Diagnostic> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
    {
        return Err(Diagnostic::InvalidIdentity);
    }
    Ok(())
}

fn validate_parent<'a>(
    item: &'a CandidateItem,
    prior_items: &BTreeMap<&'a str, &'a CandidateItem>,
) -> Result<(), Diagnostic> {
    let Some(parent_id) = item.parent.as_deref() else {
        return Ok(());
    };
    let parent = prior_items
        .get(parent_id)
        .ok_or(Diagnostic::UnknownParent)?;
    if !matches!(parent.geometry, Geometry::Group) {
        return Err(Diagnostic::ParentIsNotGroup);
    }
    if parent.order >= item.order {
        return Err(Diagnostic::InvalidParentOrder);
    }
    Ok(())
}

fn validate_references(scene: &CandidateScene, item: &CandidateItem) -> Result<(), Diagnostic> {
    if item
        .semantic_id
        .is_some_and(|id| !scene.semantic_ids.contains(&id))
    {
        return Err(Diagnostic::DanglingSemanticReference);
    }
    if item
        .hit
        .is_some_and(|hit| !scene.hit_target_ids.contains(&hit.target_id))
    {
        return Err(Diagnostic::DanglingHitReference);
    }
    Ok(())
}

fn validate_paint(item: &CandidateItem) -> Result<(), Diagnostic> {
    for role in [
        item.paint.fill_role.as_deref(),
        item.paint.stroke_role.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if !THEME_ROLES.contains(&role) {
            return Err(Diagnostic::UnknownThemeRole);
        }
    }
    Ok(())
}

fn validate_affine(transform: Affine) -> Result<(), Diagnostic> {
    let values = [
        transform.xx,
        transform.yx,
        transform.xy,
        transform.yy,
        transform.dx,
        transform.dy,
    ];
    validate_numbers(&values)
}

fn validate_geometry(geometry: &Geometry) -> Result<(), Diagnostic> {
    match geometry {
        Geometry::Group => Ok(()),
        Geometry::Rectangle(rectangle) => validate_rectangle(*rectangle),
        Geometry::Line { start, end } => {
            validate_points(&[*start, *end])?;
            if start == end {
                return Err(Diagnostic::InvalidGeometry);
            }
            Ok(())
        }
        Geometry::Polyline(points) => {
            if points.len() < 2 {
                return Err(Diagnostic::InvalidGeometry);
            }
            if points.len() > MAX_POLYLINE_POINTS {
                return Err(Diagnostic::ExcessivePolylinePoints);
            }
            validate_points(points)
        }
        Geometry::Circle { center, radius } => {
            validate_points(&[*center])?;
            validate_numbers(&[*radius])?;
            if *radius <= 0.0 {
                return Err(Diagnostic::InvalidGeometry);
            }
            Ok(())
        }
    }
}

fn validate_rectangle(rectangle: Rectangle) -> Result<(), Diagnostic> {
    validate_numbers(&[rectangle.x, rectangle.y, rectangle.width, rectangle.height])?;
    if rectangle.width <= 0.0 || rectangle.height <= 0.0 {
        return Err(Diagnostic::InvalidGeometry);
    }
    validate_numbers(&[
        rectangle.x + rectangle.width,
        rectangle.y + rectangle.height,
    ])
}

pub(super) fn validate_points(points: &[Point]) -> Result<(), Diagnostic> {
    for point in points {
        validate_numbers(&[point.x, point.y])?;
    }
    Ok(())
}

fn validate_numbers(values: &[f64]) -> Result<(), Diagnostic> {
    if values.iter().any(|value| !value.is_finite()) {
        return Err(Diagnostic::NonFiniteGeometry);
    }
    if values
        .iter()
        .any(|value| value.abs() > MAX_ABSOLUTE_COORDINATE)
    {
        return Err(Diagnostic::CoordinateOverflow);
    }
    Ok(())
}
