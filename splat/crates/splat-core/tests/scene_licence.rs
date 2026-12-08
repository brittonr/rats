//! Mechanical check of the scene-licence note in `docs/splat-rendering.md`.
//!
//! Every scene and image in the splat tree must be generated in-repo. This
//! test pins the four checked-in golden PNGs, refuses any other binary asset
//! under the splat crates, and requires the note to name every fixture
//! generator and the licence exclusion.

use std::fs;
use std::path::{Path, PathBuf};

const DOC: &str = include_str!("../../../../docs/splat-rendering.md");
const FIXTURE_SOURCE: &str = include_str!("../src/fixture.rs");

/// `(file name, fixture call, producing test)` for every checked-in golden.
const GOLDENS: &[(&str, &str, &str)] = &[
    (
        "mesh-grid-48x48.png",
        "fixture::triangle_mesh(3, 4)",
        "opaque_mesh_golden",
    ),
    (
        "pixel-art-gaussians-48x48.png",
        "fixture::pixel_art_grid(7)",
        "blended_pixel_art_golden",
    ),
    (
        "shaded-gaussians-32x32.png",
        "fixture::shaded_gaussians",
        "shaded_gaussian_golden",
    ),
    (
        "soft-triangles-32x32.png",
        "fixture::tiny_triangles",
        "soft_triangle_golden",
    ),
];

/// Every public fixture generator the note claims is in-repo.
const GENERATORS: &[&str] = &[
    "tiny_gaussians",
    "tiny_triangles",
    "shaded_gaussians",
    "pixel_art_grid",
    "gaussian_cloud",
    "soft_triangle_cloud",
    "triangle_mesh",
];

/// Asset extensions that would indicate a downloaded scene or capture.
const SCENE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "gif", "ply", "splat", "spz", "off", "coff", "glb", "gltf",
    "obj", "bin", "gz",
];

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("splat-core sits three levels below the repository root")
        .to_path_buf()
}

fn walk_files(root: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_files(&path, files);
        } else {
            files.push(path);
        }
    }
}

#[test]
fn every_checked_in_golden_is_documented_with_its_generator() {
    let goldens = repository_root().join("splat/crates/splat-core/tests/goldens");
    let mut on_disk: Vec<String> = fs::read_dir(&goldens)
        .expect("golden directory")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    on_disk.sort();
    let mut documented: Vec<String> = GOLDENS
        .iter()
        .map(|(file, ..)| (*file).to_string())
        .collect();
    documented.sort();
    assert_eq!(
        on_disk, documented,
        "checked-in goldens and the licence table disagree"
    );

    for (file, fixture, producer) in GOLDENS {
        for expected in [
            format!("`{file}`"),
            format!("`{fixture}`"),
            format!("::{producer}"),
        ] {
            assert!(
                DOC.contains(&expected),
                "the scene-licence note does not mention {expected}"
            );
        }
    }
}

#[test]
fn no_downloaded_scene_assets_exist_in_the_splat_crates() {
    let root = repository_root();
    let roots = [
        "splat",
        "subwayrat/crates/rat-splat",
        "iced/crates/iced-splat",
        "meteorite/crates/met-splat",
    ];
    let mut files = Vec::new();
    for relative in roots {
        walk_files(&root.join(relative), &mut files);
    }
    let goldens: Vec<&str> = GOLDENS.iter().map(|(file, ..)| *file).collect();
    for file in files {
        let extension = file
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !SCENE_EXTENSIONS.contains(&extension.as_str()) {
            continue;
        }
        let name = file
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        assert!(
            goldens.contains(&name),
            "unexpected scene asset {}; only the documented in-repo goldens are allowed",
            file.display()
        );
        assert!(
            file.to_string_lossy().contains("splat-core/tests/goldens/"),
            "golden {} moved outside the documented directory",
            file.display()
        );
    }
}

#[test]
fn the_note_records_every_generator_and_the_licence_exclusion() {
    for generator in GENERATORS {
        assert!(
            FIXTURE_SOURCE.contains(&format!("pub fn {generator}")),
            "fixture.rs no longer defines {generator}"
        );
        assert!(
            DOC.contains(&format!("`{generator}")),
            "the scene-licence note does not name the {generator} fixture"
        );
    }
    for phrase in [
        "MIT",
        "LICENSE_GS",
        "No scene asset is downloaded",
        "synthetic",
    ] {
        assert!(
            DOC.contains(phrase),
            "the scene-licence note is missing the phrase {phrase:?}"
        );
    }
}
