use std::collections::BTreeSet;

pub const MAX_ITEMS: usize = 64;
pub const MAX_POLYLINE_POINTS: usize = 32;
pub const MAX_ABSOLUTE_COORDINATE: f64 = 1_000_000.0;

#[derive(Debug, Clone, PartialEq)]
pub struct CandidateScene {
    pub id: String,
    pub generation: u64,
    pub semantic_ids: BTreeSet<u64>,
    pub hit_target_ids: BTreeSet<u64>,
    pub items: Vec<CandidateItem>,
    pub expected_hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CandidateItem {
    pub id: String,
    pub generation: u64,
    pub parent: Option<String>,
    pub z: i16,
    pub order: u16,
    pub transform: Affine,
    pub clip: Option<Rectangle>,
    pub visible: bool,
    pub paint: PaintIntent,
    pub geometry: Geometry,
    pub semantic_id: Option<u64>,
    pub hit: Option<HitMetadata>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine {
    pub xx: f64,
    pub yx: f64,
    pub xy: f64,
    pub yy: f64,
    pub dx: f64,
    pub dy: f64,
}

impl Affine {
    pub const IDENTITY: Self = Self {
        xx: 1.0,
        yx: 0.0,
        xy: 0.0,
        yy: 1.0,
        dx: 0.0,
        dy: 0.0,
    };

    pub const fn translation(dx: f64, dy: f64) -> Self {
        Self {
            dx,
            dy,
            ..Self::IDENTITY
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Geometry {
    Group,
    Rectangle(Rectangle),
    Line { start: Point, end: Point },
    Polyline(Vec<Point>),
    Circle { center: Point, radius: f64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaintIntent {
    pub fill_role: Option<String>,
    pub stroke_role: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitMetadata {
    pub target_id: u64,
    pub sense: InteractionSense,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractionSense {
    Activate,
    Disabled,
    PassThrough,
    Decorative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExcludedOperation {
    Text,
    Font,
    Image,
    Path,
    Gradient,
    Opacity,
    Blend,
    Filter,
    Shadow,
    Animation,
    Resource,
    Damage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagnostic {
    InvalidIdentity,
    DuplicateItemIdentity,
    InvalidGeneration,
    StaleGeneration,
    ExcessiveItems,
    ExcessivePolylinePoints,
    NonFiniteGeometry,
    CoordinateOverflow,
    InvalidGeometry,
    InvalidClip,
    InvalidOrder,
    UnknownParent,
    ParentIsNotGroup,
    InvalidParentOrder,
    UnknownThemeRole,
    DanglingSemanticReference,
    DanglingHitReference,
    StaleHash,
    UnsupportedOperation(ExcludedOperation),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedScene {
    pub canonical: String,
    pub hash: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitRegion {
    pub item_order: u16,
    pub z: i16,
    pub target_id: u64,
    pub sense: InteractionSense,
    pub bounds: Rectangle,
}

pub fn accepted_scene() -> CandidateScene {
    let mut semantic_ids = BTreeSet::new();
    semantic_ids.extend([10, 11, 12]);
    let mut hit_target_ids = BTreeSet::new();
    hit_target_ids.extend([20, 21, 22, 23]);

    CandidateScene {
        id: "scene.nodegraph.fixture".to_owned(),
        generation: 7,
        semantic_ids,
        hit_target_ids,
        items: vec![
            item("root", 0, Geometry::Group),
            CandidateItem {
                id: "node.back".to_owned(),
                parent: Some("root".to_owned()),
                order: 1,
                geometry: Geometry::Rectangle(Rectangle {
                    x: 0.0,
                    y: 0.0,
                    width: 20.0,
                    height: 10.0,
                }),
                semantic_id: Some(10),
                hit: Some(HitMetadata {
                    target_id: 20,
                    sense: InteractionSense::Activate,
                }),
                ..item("unused", 1, Geometry::Group)
            },
            CandidateItem {
                id: "node.front".to_owned(),
                parent: Some("root".to_owned()),
                z: 2,
                order: 2,
                transform: Affine::translation(4.0, 3.0),
                clip: Some(Rectangle {
                    x: 0.0,
                    y: 0.0,
                    width: 5.0,
                    height: 4.0,
                }),
                geometry: Geometry::Circle {
                    center: Point { x: 3.0, y: 2.0 },
                    radius: 3.0,
                },
                semantic_id: Some(11),
                hit: Some(HitMetadata {
                    target_id: 21,
                    sense: InteractionSense::Disabled,
                }),
                ..item("unused", 2, Geometry::Group)
            },
            CandidateItem {
                id: "edge".to_owned(),
                parent: Some("root".to_owned()),
                z: 1,
                order: 3,
                geometry: Geometry::Polyline(vec![
                    Point { x: 1.0, y: 1.0 },
                    Point { x: 5.0, y: 1.0 },
                    Point { x: 5.0, y: 8.0 },
                ]),
                semantic_id: Some(12),
                hit: Some(HitMetadata {
                    target_id: 22,
                    sense: InteractionSense::PassThrough,
                }),
                ..item("unused", 3, Geometry::Group)
            },
            CandidateItem {
                id: "hidden".to_owned(),
                parent: Some("root".to_owned()),
                order: 4,
                visible: false,
                geometry: Geometry::Line {
                    start: Point { x: 1.0, y: 2.0 },
                    end: Point { x: 8.0, y: 2.0 },
                },
                hit: Some(HitMetadata {
                    target_id: 23,
                    sense: InteractionSense::Decorative,
                }),
                ..item("unused", 4, Geometry::Group)
            },
        ],
        expected_hash: None,
    }
}

fn item(id: &str, order: u16, geometry: Geometry) -> CandidateItem {
    CandidateItem {
        id: id.to_owned(),
        generation: 7,
        parent: None,
        z: 0,
        order,
        transform: Affine::IDENTITY,
        clip: None,
        visible: true,
        paint: PaintIntent {
            fill_role: Some("canvas.foreground".to_owned()),
            stroke_role: None,
        },
        geometry,
        semantic_id: None,
        hit: None,
    }
}
