//! Caller-driven source fingerprints for live Typst reloads.
//!
//! This is a named filesystem adapter, not ambient I/O inside compilation.
//! The application captures a snapshot after a compile, polls when it chooses,
//! and calls [`crate::Preview::refresh_if_changed`] only when
//! [`SourceSnapshot::changed_files`] reports a change.
//!
//! Only files the Typst world attempted to load are statted. That includes
//! `#include`, `#read`, and `#image` targets, plus failed loads so a missing
//! include becoming available can trigger a reload. A poll is therefore
//! bounded by the document's include graph and by
//! [`DEFAULT_MAX_WATCHED_FILES`], never by a recursive root walk.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

/// Upper bound on files observed by one snapshot.
pub const DEFAULT_MAX_WATCHED_FILES: usize = 4_096;

/// One observed root-relative file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceStamp {
    /// Root-relative path as reported by [`crate::Compiler::loaded_files`].
    pub path: String,
    /// File length, or `None` when the file was missing or unreadable.
    pub len: Option<u64>,
    /// Nanoseconds since the Unix epoch, or `None` when unavailable.
    pub modified_nanos: Option<u128>,
}

impl SourceStamp {
    /// Whether this stamp observes a missing file.
    #[must_use]
    pub const fn is_missing(&self) -> bool {
        self.len.is_none()
    }
}

/// A bounded snapshot of the files a compiled document depends on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSnapshot {
    root: PathBuf,
    stamps: Vec<SourceStamp>,
}

impl SourceSnapshot {
    /// Stats every supplied root-relative path under `root`.
    ///
    /// The root must exist as a directory. Paths are rejected before any stat
    /// when they are absolute or contain `..`, and resolved symlinks must stay
    /// inside the canonical root. Missing files are recorded as missing rather
    /// than rejected so deletions and later creation are observable.
    pub fn capture(root: &Path, files: &[String]) -> Result<Self, WatchError> {
        if files.len() > DEFAULT_MAX_WATCHED_FILES {
            return Err(WatchError::TooManyFiles {
                limit: DEFAULT_MAX_WATCHED_FILES,
            });
        }
        let root = root.canonicalize().map_err(|_| WatchError::InvalidRoot)?;
        if !root.is_dir() {
            return Err(WatchError::InvalidRoot);
        }
        let unique = files.iter().collect::<BTreeSet<_>>();
        let mut stamps = Vec::with_capacity(unique.len());
        for file in unique {
            stamps.push(stamp_file(&root, file)?);
        }
        Ok(Self { root, stamps })
    }

    /// Canonical root the snapshot was captured against.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Observed stamps, sorted by path.
    #[must_use]
    pub fn stamps(&self) -> &[SourceStamp] {
        &self.stamps
    }

    /// Whether another snapshot observes the same root and file stamps.
    #[must_use]
    pub fn matches(&self, newer: &Self) -> bool {
        self.root == newer.root && self.stamps == newer.stamps
    }

    /// Root-relative paths whose stamp changed between snapshots.
    ///
    /// Added, removed, resized, and re-timestamped files are reported. When
    /// the roots differ, every path from either snapshot is reported because
    /// the documents cannot be compared.
    #[must_use]
    pub fn changed_files(&self, newer: &Self) -> Vec<String> {
        if self.root != newer.root {
            let paths = self
                .stamps
                .iter()
                .chain(&newer.stamps)
                .map(|stamp| stamp.path.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            return paths;
        }
        let mut changed = Vec::new();
        let mut previous = self.stamps.iter().peekable();
        let mut next = newer.stamps.iter().peekable();
        loop {
            match (previous.peek(), next.peek()) {
                (Some(left), Some(right)) => match left.path.cmp(&right.path) {
                    std::cmp::Ordering::Less => {
                        changed.push((*left).path.clone());
                        previous.next();
                    }
                    std::cmp::Ordering::Greater => {
                        changed.push((*right).path.clone());
                        next.next();
                    }
                    std::cmp::Ordering::Equal => {
                        if left != right {
                            changed.push((*left).path.clone());
                        }
                        previous.next();
                        next.next();
                    }
                },
                (Some(left), None) => {
                    changed.push((*left).path.clone());
                    previous.next();
                }
                (None, Some(right)) => {
                    changed.push((*right).path.clone());
                    next.next();
                }
                (None, None) => break,
            }
        }
        changed
    }
}

/// Reasons a snapshot cannot be captured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchError {
    /// The root is missing, unreadable, or not a directory.
    InvalidRoot,
    /// More paths were supplied than one snapshot may observe.
    TooManyFiles {
        /// The admitted maximum.
        limit: usize,
    },
    /// A path was absolute, contained `..`, was the root itself, or escaped it.
    InvalidPath {
        /// Rejected path.
        path: String,
    },
}

impl std::fmt::Display for WatchError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRoot => {
                formatter.write_str("Typst watch root is not a readable directory")
            }
            Self::TooManyFiles { limit } => {
                write!(formatter, "Typst watch exceeds {limit} files")
            }
            Self::InvalidPath { path } => {
                write!(formatter, "Typst watch path is outside the root: {path}")
            }
        }
    }
}

impl std::error::Error for WatchError {}

fn stamp_file(root: &Path, file: &str) -> Result<SourceStamp, WatchError> {
    let relative = Path::new(file);
    let valid = !relative.as_os_str().is_empty()
        && !relative.is_absolute()
        && relative.components().all(|component| {
            !matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        });
    if !valid {
        return Err(WatchError::InvalidPath {
            path: file.to_string(),
        });
    }
    let candidate = root.join(relative);
    let metadata = match std::fs::metadata(&candidate) {
        Ok(metadata) => metadata,
        Err(_) => {
            return Ok(SourceStamp {
                path: file.to_string(),
                len: None,
                modified_nanos: None,
            });
        }
    };
    if metadata.is_dir() {
        return Err(WatchError::InvalidPath {
            path: file.to_string(),
        });
    }
    let canonical = candidate
        .canonicalize()
        .map_err(|_| WatchError::InvalidPath {
            path: file.to_string(),
        })?;
    if !canonical.starts_with(root) {
        return Err(WatchError::InvalidPath {
            path: file.to_string(),
        });
    }
    let modified_nanos = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos());
    Ok(SourceStamp {
        path: file.to_string(),
        len: Some(metadata.len()),
        modified_nanos,
    })
}
