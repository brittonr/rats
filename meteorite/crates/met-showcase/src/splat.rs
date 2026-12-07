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
/// Stable identity of the opaque mesh scene.
pub const MESH_SCENE_ID: &str = "triangle-mesh-12";
const SCENE_SEED: u64 = 7;
const GAUSSIAN_COUNT: usize = 96;
const MESH_GRID: u32 = 12;
/// Canvas backing size shared by both scenes.
pub const CANVAS_SIZE: (u32, u32) = (640, 360);

/// The checked Gaussian scene.
#[must_use]
pub fn gaussian_scene() -> SplatScene {
    fixture::gaussian_cloud(SCENE_SEED, GAUSSIAN_COUNT)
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
    Ok(data.gaussian_count() + data.mesh_face_count())
}

#[component]
pub(crate) fn Demo() -> Element {
    let gaussians = gaussian_scene();
    let mesh = mesh_scene();
    let gaussian_digest = scene_digest(&gaussians);
    let mesh_digest = scene_digest(&mesh);
    let gaussian_label = format!("{} ({} primitives)", GAUSSIAN_SCENE_ID, primitive_count(&gaussians));
    let mesh_label = format!("{} ({} faces)", MESH_SCENE_ID, primitive_count(&mesh));
    rsx! {
        section {
            id: "met-section-splat",
            "data-met-splat-scene": GAUSSIAN_SCENE_ID,
            "data-met-splat-digest": "{gaussian_digest}",
            "data-met-splat-mesh-scene": MESH_SCENE_ID,
            "data-met-splat-mesh-digest": "{mesh_digest}",
            style: "margin-top: var(--met-space-xl);",
            h2 { "Splat Canvas" }
            p {
                "WebGL2 instanced quads with a Web Worker depth sort; Canvas 2D is the context-loss fallback. \
                 Arrow keys orbit, +/− zoom, r resets."
            }
            h3 { "{gaussian_label}" }
            {gaussian_canvas(gaussians)}
            h3 { "{mesh_label}" }
            {mesh_canvas(mesh)}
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
        assert_eq!(mesh_scene(), fixture::triangle_mesh(SCENE_SEED, MESH_GRID));
        assert_eq!(primitive_count(&gaussian_scene()), GAUSSIAN_COUNT);
        assert_eq!(primitive_count(&mesh_scene()), 2 * (MESH_GRID as usize - 1).pow(2));
    }

    #[test]
    fn scene_digests_are_stable_across_repeated_construction() {
        assert_eq!(scene_digest(&gaussian_scene()), scene_digest(&gaussian_scene()));
        assert_eq!(scene_digest(&mesh_scene()), scene_digest(&mesh_scene()));
        assert_ne!(scene_digest(&gaussian_scene()), scene_digest(&mesh_scene()));
    }

    #[test]
    fn both_scenes_project_through_the_canvas_model() {
        assert_eq!(projected_primitives(&gaussian_scene()).expect("gaussians project"), GAUSSIAN_COUNT);
        assert_eq!(projected_primitives(&mesh_scene()).expect("mesh projects"), 2 * (MESH_GRID as usize - 1).pow(2));
    }
}
