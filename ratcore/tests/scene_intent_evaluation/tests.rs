use super::hit::derive_hit_regions;
use super::model::{
    Diagnostic, ExcludedOperation, Geometry, InteractionSense, MAX_ABSOLUTE_COORDINATE, MAX_ITEMS,
    MAX_POLYLINE_POINTS, Point, Rectangle, accepted_scene,
};
use super::validation::{reject_excluded, validate_scene};

#[test]
fn canonical_encoding_and_hash_are_order_independent_and_fresh() {
    let scene = accepted_scene();
    let accepted = validate_scene(&scene).expect("bounded fixture should validate");
    let mut reordered = scene.clone();
    reordered.items.swap(1, 2);
    let reordered = validate_scene(&reordered).expect("canonical order should validate");
    assert_eq!(accepted.canonical, reordered.canonical);
    assert_eq!(accepted.hash, reordered.hash);
    assert_eq!(
        accepted.hash,
        "297aea6258bb3ddfb048e47b567347c0868f7ae5a386695a7600f11f87848b4e"
    );

    let mut fresh = scene.clone();
    fresh.expected_hash = Some(accepted.hash);
    assert!(validate_scene(&fresh).is_ok());
    fresh.expected_hash = Some("stale".to_owned());
    assert_eq!(validate_scene(&fresh), Err(Diagnostic::StaleHash));
}

#[test]
fn malformed_identity_generation_and_order_fail_closed() {
    let mut scene = accepted_scene();
    scene.id.clear();
    assert_eq!(validate_scene(&scene), Err(Diagnostic::InvalidIdentity));

    let mut scene = accepted_scene();
    scene.generation = 0;
    assert_eq!(validate_scene(&scene), Err(Diagnostic::InvalidGeneration));

    let mut scene = accepted_scene();
    scene.items[1].id = scene.items[0].id.clone();
    assert_eq!(
        validate_scene(&scene),
        Err(Diagnostic::DuplicateItemIdentity)
    );

    let mut scene = accepted_scene();
    scene.items[1].generation += 1;
    assert_eq!(validate_scene(&scene), Err(Diagnostic::StaleGeneration));

    let mut scene = accepted_scene();
    scene.items[3].order = scene.items[2].order;
    assert_eq!(validate_scene(&scene), Err(Diagnostic::InvalidOrder));
}

#[test]
fn geometry_clip_and_limit_failures_are_deterministic() {
    let mut scene = accepted_scene();
    scene.items[1].transform.dx = f64::NAN;
    assert_eq!(validate_scene(&scene), Err(Diagnostic::NonFiniteGeometry));

    let mut scene = accepted_scene();
    scene.items[1].transform.dx = MAX_ABSOLUTE_COORDINATE + 1.0;
    assert_eq!(validate_scene(&scene), Err(Diagnostic::CoordinateOverflow));

    let mut scene = accepted_scene();
    scene.items[1].transform.xx = MAX_ABSOLUTE_COORDINATE;
    assert_eq!(validate_scene(&scene), Err(Diagnostic::CoordinateOverflow));

    let mut scene = accepted_scene();
    scene.items[2].clip = Some(Rectangle {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 1.0,
    });
    assert_eq!(validate_scene(&scene), Err(Diagnostic::InvalidClip));

    let mut scene = accepted_scene();
    scene.items[4].geometry = Geometry::Line {
        start: Point { x: 1.0, y: 1.0 },
        end: Point { x: 1.0, y: 1.0 },
    };
    assert_eq!(validate_scene(&scene), Err(Diagnostic::InvalidGeometry));

    let mut scene = accepted_scene();
    scene.items[3].geometry =
        Geometry::Polyline(vec![Point { x: 1.0, y: 1.0 }; MAX_POLYLINE_POINTS + 1]);
    assert_eq!(
        validate_scene(&scene),
        Err(Diagnostic::ExcessivePolylinePoints)
    );

    let mut scene = accepted_scene();
    while scene.items.len() <= MAX_ITEMS {
        scene.items.push(scene.items[0].clone());
    }
    assert_eq!(validate_scene(&scene), Err(Diagnostic::ExcessiveItems));
}

#[test]
fn parent_role_and_reference_failures_are_visible() {
    let mut scene = accepted_scene();
    scene.items[2].parent = Some("missing".to_owned());
    assert_eq!(validate_scene(&scene), Err(Diagnostic::UnknownParent));

    let mut scene = accepted_scene();
    scene.items[3].parent = Some("node.back".to_owned());
    assert_eq!(validate_scene(&scene), Err(Diagnostic::ParentIsNotGroup));

    let mut scene = accepted_scene();
    scene.items[0].order = 5;
    assert_eq!(validate_scene(&scene), Err(Diagnostic::InvalidParentOrder));

    let mut scene = accepted_scene();
    scene.items[1].paint.fill_role = Some("renderer.literal-red".to_owned());
    assert_eq!(validate_scene(&scene), Err(Diagnostic::UnknownThemeRole));

    let mut scene = accepted_scene();
    scene.items[1].semantic_id = Some(999);
    assert_eq!(
        validate_scene(&scene),
        Err(Diagnostic::DanglingSemanticReference)
    );

    let mut scene = accepted_scene();
    scene.items[1]
        .hit
        .as_mut()
        .expect("fixture has hit metadata")
        .target_id = 999;
    assert_eq!(
        validate_scene(&scene),
        Err(Diagnostic::DanglingHitReference)
    );
}

#[test]
fn excluded_graphics_families_have_no_escape_hatch() {
    let operations = [
        ExcludedOperation::Text,
        ExcludedOperation::Font,
        ExcludedOperation::Image,
        ExcludedOperation::Path,
        ExcludedOperation::Gradient,
        ExcludedOperation::Opacity,
        ExcludedOperation::Blend,
        ExcludedOperation::Filter,
        ExcludedOperation::Shadow,
        ExcludedOperation::Animation,
        ExcludedOperation::Resource,
        ExcludedOperation::Damage,
    ];
    for operation in operations {
        assert_eq!(
            reject_excluded(operation),
            Diagnostic::UnsupportedOperation(operation)
        );
    }
}

#[test]
fn hit_regions_reuse_transforms_clips_visibility_and_layer_order() {
    let mut scene = accepted_scene();
    scene.items[0].transform = super::model::Affine::translation(10.0, 20.0);
    scene.items[0].clip = Some(Rectangle {
        x: 0.0,
        y: 0.0,
        width: 12.0,
        height: 8.0,
    });
    scene.items[4].visible = true;

    let regions = derive_hit_regions(&scene).expect("accepted geometry should derive hit regions");
    assert_eq!(regions.len(), 3);
    assert_eq!(regions[0].target_id, 21);
    assert_eq!(regions[0].sense, InteractionSense::Disabled);
    assert_eq!(
        regions[0].bounds,
        Rectangle {
            x: 14.0,
            y: 23.0,
            width: 5.0,
            height: 4.0,
        }
    );
    assert_eq!(regions[1].target_id, 22);
    assert_eq!(regions[1].sense, InteractionSense::PassThrough);
    assert_eq!(regions[2].target_id, 20);
    assert_eq!(regions[2].sense, InteractionSense::Activate);
    assert!(regions.iter().all(|region| region.target_id != 23));
}

#[test]
fn stale_or_fully_clipped_hits_emit_no_route_input() {
    let mut stale = accepted_scene();
    stale.items[1]
        .hit
        .as_mut()
        .expect("fixture has hit metadata")
        .target_id = 999;
    assert_eq!(
        derive_hit_regions(&stale),
        Err(Diagnostic::DanglingHitReference)
    );

    let mut clipped = accepted_scene();
    clipped.items[1].clip = Some(Rectangle {
        x: 100.0,
        y: 100.0,
        width: 2.0,
        height: 2.0,
    });
    let regions = derive_hit_regions(&clipped).expect("valid empty clip result should be accepted");
    assert!(regions.iter().all(|region| region.target_id != 20));
    assert!(regions.iter().all(|region| region.target_id != 23));
}
