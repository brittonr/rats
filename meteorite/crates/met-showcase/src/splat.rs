//! Showcase mount for the `met-splat` Dioxus canvas.
//!
//! The checked scenes are the deterministic `splat-core` fixtures; their
//! digests pin the exact bytes the WebGL2 and Canvas 2D paths receive.

use dioxus::prelude::*;
use splat_core::fixture;
use splat_core::{PrimitiveSet, SplatScene};

#[cfg(target_arch = "wasm32")]
use met_splat::SplatCanvas;
#[cfg(test)]
use met_splat::project_draw_data;
#[cfg(test)]
use splat_core::Camera;

/// Stable identity of the Gaussian scene.
pub const GAUSSIAN_SCENE_ID: &str = "gaussian-cloud-96";
/// Stable identity of the soft-triangle scene.
pub const SOFT_TRIANGLE_SCENE_ID: &str = "soft-triangle-cloud-96";
/// Stable identity of the opaque mesh scene.
pub const MESH_SCENE_ID: &str = "triangle-mesh-12";
/// Stable DOM id of the opt-in one-million-Gaussian canvas.
pub const GAUSSIAN_CLOUD_1M_ID: &str = "met-splat-gaussians-1m";
/// Fixture label of the opt-in one-million-Gaussian canvas.
pub const GAUSSIAN_CLOUD_1M_FIXTURE: &str = "gaussian-cloud-1m";
/// Gaussian count of the opt-in fixture.
pub const GAUSSIAN_CLOUD_1M_COUNT: usize = 1_000_000;
/// Seed shared by every showcase scene.
pub const SCENE_SEED: u64 = 7;
const GAUSSIAN_COUNT: usize = 96;
const SOFT_TRIANGLE_COUNT: usize = 96;
const MESH_GRID: u32 = 12;
/// Canvas backing size shared by both scenes.
pub const CANVAS_SIZE: (u32, u32) = (640, 360);
/// Backing size of the one-million-Gaussian canvas.
///
/// The 1M fixture is fill-bound under software WebGL2: one million overlapping
/// three-sigma quads cover hundreds of millions of fragments per frame at any
/// display resolution. The backing store is deliberately small so the software
/// rasterizer stays inside the runtime probe's budget while still submitting
/// and rasterizing all one million quads. The display-size scenes keep their
/// 640x360 backing store.
pub const GAUSSIAN_CLOUD_1M_SIZE: (u32, u32) = (64, 36);

/// Whether the page query asks for the one-million-Gaussian canvas.
///
/// Only the exact `splat_1m=1` pair enables it; `splat_1m=0`, `splat_1m=10`
/// and any other value keep the page on the small checked scenes.
#[must_use]
pub fn one_million_requested_in(query: Option<&str>) -> bool {
    let Some(query) = query else {
        return false;
    };
    query
        .trim_start_matches('?')
        .split('&')
        .any(|pair| matches!(pair.split_once('='), Some(("splat_1m", "1"))))
}

/// Whether the page query asks for the one-million-Gaussian timing mount.
///
/// The `splat_only=1m` pair suppresses the small Gaussian, soft-triangle and
/// mesh canvases so the runtime probe observes the 1M renderer without three
/// other animation-frame loops in the same page. The default page keeps every
/// canvas.
#[must_use]
pub fn million_only_requested_in(query: Option<&str>) -> bool {
    let Some(query) = query else {
        return false;
    };
    query
        .trim_start_matches('?')
        .split('&')
        .any(|pair| matches!(pair.split_once('='), Some(("splat_only", "1m"))))
}

/// The opt-in one-million-Gaussian fixture.
#[must_use]
pub fn one_million_scene() -> SplatScene {
    fixture::gaussian_cloud(SCENE_SEED, GAUSSIAN_CLOUD_1M_COUNT)
}

#[cfg(target_arch = "wasm32")]
fn page_query() -> Option<String> {
    web_sys::window().map(|window| window.location().search().unwrap_or_default())
}

#[cfg(not(target_arch = "wasm32"))]
fn page_query() -> Option<String> {
    None
}

/// The checked Gaussian scene.
#[must_use]
pub fn gaussian_scene() -> SplatScene {
    fixture::gaussian_cloud(SCENE_SEED, GAUSSIAN_COUNT)
}

/// The checked soft-triangle scene.
#[must_use]
pub fn soft_triangle_scene() -> SplatScene {
    fixture::soft_triangle_cloud(SCENE_SEED, SOFT_TRIANGLE_COUNT)
}

/// The checked opaque mesh scene.
#[must_use]
pub fn mesh_scene() -> SplatScene {
    fixture::triangle_mesh(SCENE_SEED, MESH_GRID)
}

/// Primitive count for a scene.
#[must_use]
pub fn primitive_count(scene: &SplatScene) -> usize {
    scene
        .sets()
        .iter()
        .map(|set| match set {
            PrimitiveSet::Gaussians(items) => items.len(),
            PrimitiveSet::SoftTriangles(items) => items.len(),
            PrimitiveSet::Mesh(mesh) => mesh.faces.len(),
        })
        .sum()
}

/// Blake3 digest over the scene's float and index fields.
///
/// This pins the fixture bytes the GPU and fallback paths receive without
/// depending on a file format or an unstable debug representation.
#[must_use]
pub fn scene_digest(scene: &SplatScene) -> String {
    let mut hasher = blake3::Hasher::new();
    for set in scene.sets() {
        match set {
            PrimitiveSet::Gaussians(items) => {
                hasher.update(b"gaussians");
                for gaussian in items {
                    for value in gaussian
                        .position
                        .into_iter()
                        .chain(gaussian.scale)
                        .chain(gaussian.rotation)
                        .chain([gaussian.opacity])
                        .chain(gaussian.color)
                    {
                        hasher.update(&value.to_le_bytes());
                    }
                }
            }
            PrimitiveSet::SoftTriangles(items) => {
                hasher.update(b"soft-triangles");
                for triangle in items {
                    for value in triangle
                        .vertices
                        .into_iter()
                        .flatten()
                        .chain([triangle.sigma, triangle.opacity])
                        .chain(triangle.color)
                    {
                        hasher.update(&value.to_le_bytes());
                    }
                }
            }
            PrimitiveSet::Mesh(mesh) => {
                hasher.update(b"mesh");
                for vertex in &mesh.vertices {
                    for value in vertex.position.into_iter().chain(vertex.color) {
                        hasher.update(&value.to_le_bytes());
                    }
                }
                for face in &mesh.faces {
                    for index in face {
                        hasher.update(&index.to_le_bytes());
                    }
                }
            }
        }
    }
    hasher.finalize().to_hex().to_string()
}

/// Projects one checked scene exactly as the canvas adapter does.
///
/// # Errors
///
/// Propagates projection errors from `met-splat`.
#[cfg(test)]
pub fn projected_primitives(scene: &SplatScene) -> Result<usize, splat_core::SplatError> {
    let data =
        project_draw_data(scene, &Camera::look_at([0.0, 0.0, 4.0], [0.0, 0.0, 0.0]), CANVAS_SIZE.0, CANVAS_SIZE.1)?;
    Ok(data.gaussian_count() + data.soft_triangle_count() + data.mesh_face_count())
}

#[component]
pub(crate) fn Demo() -> Element {
    let gaussians = gaussian_scene();
    let soft_triangles = soft_triangle_scene();
    let mesh = mesh_scene();
    // Built once per visitor: the one-million-Gaussian scene is only created
    // when the page query asks for it, and never on the host.
    let million = use_signal(|| {
        if one_million_requested_in(page_query().as_deref()) {
            Some(one_million_scene())
        } else {
            None
        }
    });
    // The timing mount carries only the million-Gaussian canvas, so the probe
    // measures that renderer without three other animation-frame loops.
    let million_only = million_only_requested_in(page_query().as_deref());
    let gaussian_digest = scene_digest(&gaussians);
    let soft_triangle_digest = scene_digest(&soft_triangles);
    let mesh_digest = scene_digest(&mesh);
    let gaussian_label = format!("{} ({} primitives)", GAUSSIAN_SCENE_ID, primitive_count(&gaussians));
    let soft_triangle_label = format!("{} ({} primitives)", SOFT_TRIANGLE_SCENE_ID, primitive_count(&soft_triangles));
    let mesh_label = format!("{} ({} faces)", MESH_SCENE_ID, primitive_count(&mesh));
    rsx! {
        section {
            id: "met-section-splat",
            "data-met-splat-scene": GAUSSIAN_SCENE_ID,
            "data-met-splat-digest": "{gaussian_digest}",
            "data-met-splat-soft-scene": SOFT_TRIANGLE_SCENE_ID,
            "data-met-splat-soft-digest": "{soft_triangle_digest}",
            "data-met-splat-mesh-scene": MESH_SCENE_ID,
            "data-met-splat-mesh-digest": "{mesh_digest}",
            style: "margin-top: var(--met-space-xl);",
            h2 { "Splat Canvas" }
            p {
                "WebGL2 instanced quads with a Web Worker depth sort; Canvas 2D is the context-loss fallback. \
                 Arrow keys orbit, +/− zoom, r resets."
            }
            if !million_only {
                h3 { "{gaussian_label}" }
                {gaussian_canvas(gaussians)}
                h3 { "{soft_triangle_label}" }
                {soft_triangle_canvas(soft_triangles)}
                h3 { "{mesh_label}" }
                {mesh_canvas(mesh)}
            }
            {million_canvas(million)}
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn million_canvas(million: Signal<Option<SplatScene>>) -> Element {
    let Some(scene) = million.read().as_ref().cloned() else {
        return rsx! {};
    };
    let count = primitive_count(&scene);
    rsx! {
        h3 { "gaussian-cloud-1m ({count} primitives)" }
        SplatCanvas {
            scene,
            canvas_id: GAUSSIAN_CLOUD_1M_ID,
            width: GAUSSIAN_CLOUD_1M_SIZE.0,
            height: GAUSSIAN_CLOUD_1M_SIZE.1,
            fixture_id: GAUSSIAN_CLOUD_1M_FIXTURE,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn million_canvas(million: Signal<Option<SplatScene>>) -> Element {
    let count = million.read().as_ref().map_or(0, primitive_count);
    if count == 0 {
        return rsx! {};
    }
    rsx! {
        p {
            "data-met-splat-host": GAUSSIAN_CLOUD_1M_FIXTURE,
            "One-million-Gaussian canvas mounts on wasm32; host fixture projects {count} primitives."
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn gaussian_canvas(scene: SplatScene) -> Element {
    rsx! {
        SplatCanvas {
            scene,
            canvas_id: "met-splat-gaussians",
            width: CANVAS_SIZE.0,
            height: CANVAS_SIZE.1,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn gaussian_canvas(scene: SplatScene) -> Element {
    let count = primitive_count(&scene);
    rsx! {
        p {
            "data-met-splat-host": "gaussian-cloud",
            "Gaussian canvas mounts on wasm32; host model projects {count} primitives."
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn soft_triangle_canvas(scene: SplatScene) -> Element {
    rsx! {
        SplatCanvas {
            scene,
            canvas_id: "met-splat-soft-triangles",
            width: CANVAS_SIZE.0,
            height: CANVAS_SIZE.1,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn soft_triangle_canvas(scene: SplatScene) -> Element {
    let count = primitive_count(&scene);
    rsx! {
        p {
            "data-met-splat-host": "soft-triangle-cloud",
            "Soft-triangle canvas mounts on wasm32; host model projects {count} primitives."
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn mesh_canvas(scene: SplatScene) -> Element {
    rsx! {
        SplatCanvas {
            scene,
            canvas_id: "met-splat-mesh",
            width: CANVAS_SIZE.0,
            height: CANVAS_SIZE.1,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn mesh_canvas(scene: SplatScene) -> Element {
    let count = primitive_count(&scene);
    rsx! {
        p {
            "data-met-splat-host": "triangle-mesh",
            "Opaque mesh canvas mounts on wasm32; host model projects {count} faces."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showcase_scenes_are_the_checked_deterministic_fixtures() {
        assert_eq!(gaussian_scene(), fixture::gaussian_cloud(SCENE_SEED, GAUSSIAN_COUNT));
        assert_eq!(soft_triangle_scene(), fixture::soft_triangle_cloud(SCENE_SEED, SOFT_TRIANGLE_COUNT));
        assert_eq!(mesh_scene(), fixture::triangle_mesh(SCENE_SEED, MESH_GRID));
        assert_eq!(primitive_count(&gaussian_scene()), GAUSSIAN_COUNT);
        assert_eq!(primitive_count(&soft_triangle_scene()), SOFT_TRIANGLE_COUNT);
        assert_eq!(primitive_count(&mesh_scene()), 2 * (MESH_GRID as usize - 1).pow(2));
    }

    #[test]
    fn scene_digests_are_stable_across_repeated_construction() {
        assert_eq!(scene_digest(&gaussian_scene()), scene_digest(&gaussian_scene()));
        assert_eq!(scene_digest(&soft_triangle_scene()), scene_digest(&soft_triangle_scene()));
        assert_eq!(scene_digest(&mesh_scene()), scene_digest(&mesh_scene()));
        assert_ne!(scene_digest(&gaussian_scene()), scene_digest(&mesh_scene()));
        assert_ne!(scene_digest(&gaussian_scene()), scene_digest(&soft_triangle_scene()));
    }

    #[test]
    fn both_scenes_project_through_the_canvas_model() {
        assert_eq!(projected_primitives(&gaussian_scene()).expect("gaussians project"), GAUSSIAN_COUNT);
        assert_eq!(projected_primitives(&soft_triangle_scene()).expect("soft triangles project"), SOFT_TRIANGLE_COUNT);
        assert_eq!(projected_primitives(&mesh_scene()).expect("mesh projects"), 2 * (MESH_GRID as usize - 1).pow(2));
    }

    #[test]
    fn one_million_query_flag_is_exact() {
        assert!(one_million_requested_in(Some("?splat_1m=1")));
        assert!(one_million_requested_in(Some("splat_1m=1")));
        assert!(one_million_requested_in(Some("?theme=dark&splat_1m=1")));
        assert!(!one_million_requested_in(Some("?splat_1m=0")));
        assert!(!one_million_requested_in(Some("?splat_1m=10")));
        assert!(!one_million_requested_in(Some("?splat_1m")));
        assert!(!one_million_requested_in(Some("?xsplat_1m=1")));
        assert!(!one_million_requested_in(None));
    }

    #[test]
    fn million_only_query_flag_is_exact() {
        assert!(million_only_requested_in(Some("?splat_only=1m")));
        assert!(million_only_requested_in(Some("splat_only=1m")));
        assert!(million_only_requested_in(Some("?splat_1m=1&splat_only=1m")));
        assert!(million_only_requested_in(Some("?theme=dark&splat_only=1m")));
        assert!(!million_only_requested_in(Some("?splat_only=1")));
        assert!(!million_only_requested_in(Some("?splat_only=1m0")));
        assert!(!million_only_requested_in(Some("?splat_only")));
        assert!(!million_only_requested_in(Some("?xsplat_only=1m")));
        assert!(!million_only_requested_in(Some("?splat_1m=1")));
        assert!(!million_only_requested_in(None));
    }

    #[test]
    fn one_million_fixture_identity_and_projection_are_stable() {
        assert_eq!(GAUSSIAN_CLOUD_1M_ID, "met-splat-gaussians-1m");
        assert_eq!(GAUSSIAN_CLOUD_1M_FIXTURE, "gaussian-cloud-1m");
        assert_eq!(GAUSSIAN_CLOUD_1M_COUNT, 1_000_000);
        let scene = one_million_scene();
        assert_eq!(primitive_count(&scene), GAUSSIAN_CLOUD_1M_COUNT);
        assert_eq!(scene_digest(&scene), scene_digest(&one_million_scene()));
        // Projecting all one million primitives is slow in a debug host test;
        // the first 4096 primitives of the same fixture prove the data path
        // while the count above pins the full fixture.
        let first = scene.sets().first();
        assert!(matches!(first, Some(PrimitiveSet::Gaussians(_))));
        if let Some(PrimitiveSet::Gaussians(items)) = first {
            let subset = SplatScene::new().with_set(PrimitiveSet::Gaussians(
                items.iter().take(4_096).collect(),
            ));
            assert_eq!(projected_primitives(&subset).expect("1M fixture subset projects"), 4_096);
        }
    }
}
