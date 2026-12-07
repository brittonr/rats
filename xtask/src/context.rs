//! Shared execution context for xtask commands.

use std::path::{Path, PathBuf};

/// Repository root and stable paths available to every command.
#[derive(Debug, Clone)]
pub struct Context {
    root: PathBuf,
}

impl Context {
    /// Discovers the repository root from `RATS_ROOT`, the current directory,
    /// or the compiled manifest directory.
    #[must_use]
    pub fn discover() -> Option<Self> {
        if let Ok(value) = std::env::var("RATS_ROOT") {
            let root = PathBuf::from(value);
            if is_workspace_root(&root) {
                return Some(Self { root });
            }
        }
        if let Ok(current) = std::env::current_dir() {
            if let Some(root) = find_ancestor(&current) {
                return Some(Self { root });
            }
        }
        let manifest_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()?
            .to_path_buf();
        if is_workspace_root(&manifest_root) {
            return Some(Self {
                root: manifest_root,
            });
        }
        None
    }

    /// Repository root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }
}

fn find_ancestor(start: &Path) -> Option<PathBuf> {
    for candidate in start.ancestors() {
        if is_workspace_root(candidate) {
            return Some(candidate.to_path_buf());
        }
    }
    None
}

fn is_workspace_root(path: &Path) -> bool {
    let manifest = path.join("Cargo.toml");
    manifest.is_file()
        && std::fs::read_to_string(manifest).is_ok_and(|contents| contents.contains("[workspace]"))
}
