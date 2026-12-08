//! Iced application shell and evidence harness.
//!
//! The reusable theme projection and input normalization live in
//! `iced-widgets`. This package owns the native runtime, tasks, windows,
//! redraw scheduling, fixture coverage, replay artifacts, and checked evidence.
//! Ratcore remains the authority for shared fixtures, pointer routes, theme
//! source data, and workspace-shell replay transitions.

pub mod evidence;
pub mod fixtures;
pub mod gallery;
#[cfg(feature = "splat-gpu")]
pub mod gpu_smoke;
pub mod posture;
pub mod replay;
pub mod runtime;
pub mod smoke;
#[cfg(feature = "splat-gpu")]
pub mod splat;
pub mod views;
pub mod visual;

/// Iced release pinned by the dependency audit.
pub const ICED_VERSION: &str = "0.15.0-dev";
/// Iced git source and revision pinned by the dependency audit.
pub const ICED_SOURCE: &str = "git+https://github.com/ibaryshnikov/iced?rev=1296490";
pub const ICED_REVISION: &str = "1296490";
/// Iced features the dependency audit enables, sorted. The workspace manifest, the boundary
/// rail, and the compile receipt must all list exactly these, and a test compares them.
pub const ICED_FEATURES: [&str; 6] = [
    "advanced",
    "fira-sans",
    "thread-pool",
    "tiny-skia",
    "wayland",
    "x11",
];
/// Build target triple supplied by Cargo.
pub const TARGET_TRIPLE: &str = env!("ICED_SHOWCASE_TARGET_TRIPLE");

/// Software renderer on the Linux X11 window path.
pub const BACKEND_X11: &str = "tiny-skia+x11+winit";
/// Software renderer on the Linux Wayland window path.
pub const BACKEND_WAYLAND: &str = "tiny-skia+wayland+winit";
/// Software renderer on the Windows window path.
pub const BACKEND_WIN32: &str = "tiny-skia+win32+winit";
/// Software renderer on the macOS window path.
pub const BACKEND_APPKIT: &str = "tiny-skia+appkit+winit";
/// Both Linux window paths, as the compile receipt labels what the build contains.
pub const BACKEND_LINUX_COMPILED: &str = "tiny-skia+x11+wayland+winit";
/// Label for a target whose window backend the audited feature set does not provide.
pub const UNSUPPORTED_BACKEND: &str = "tiny-skia+unsupported+winit";

/// Operating-system family of a Cargo target triple, as far as window backends are concerned.
///
/// Only the Linux X11 and Wayland paths have checked receipts. The Windows and macOS labels
/// name what a receipt from those platforms would report; they are not support claims, and
/// their platform matrix cells stay `missing` until a runner produces a receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetFamily {
    /// A Linux target, which can take the X11 or the Wayland path.
    Linux,
    /// A Windows target.
    Windows,
    /// A macOS target.
    Apple,
    /// Any other target, which has no window backend.
    Other,
}

impl TargetFamily {
    /// Classifies a Cargo target triple.
    #[must_use]
    pub fn of(target_triple: &str) -> Self {
        if target_triple.contains("linux") {
            Self::Linux
        } else if target_triple.contains("windows") {
            Self::Windows
        } else if target_triple.contains("apple-darwin") {
            Self::Apple
        } else {
            Self::Other
        }
    }

    /// Label for the renderer and every window backend compiled for this family.
    #[must_use]
    pub const fn compiled_backend(self) -> &'static str {
        match self {
            Self::Linux => BACKEND_LINUX_COMPILED,
            Self::Windows => BACKEND_WIN32,
            Self::Apple => BACKEND_APPKIT,
            Self::Other => UNSUPPORTED_BACKEND,
        }
    }

    /// Window paths a native run on this family can take.
    #[must_use]
    pub const fn runtime_backends(self) -> &'static [&'static str] {
        match self {
            Self::Linux => &[BACKEND_X11, BACKEND_WAYLAND],
            Self::Windows => &[BACKEND_WIN32],
            Self::Apple => &[BACKEND_APPKIT],
            Self::Other => &[],
        }
    }
}

/// Renderer and window backends compiled into this build.
#[must_use]
pub fn iced_backend() -> &'static str {
    TargetFamily::of(TARGET_TRIPLE).compiled_backend()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_target_family_names_its_compiled_backend_and_the_paths_a_run_can_take() {
        for (target, family, compiled, runtime) in [
            (
                "x86_64-unknown-linux-gnu",
                TargetFamily::Linux,
                BACKEND_LINUX_COMPILED,
                &[BACKEND_X11, BACKEND_WAYLAND][..],
            ),
            (
                "aarch64-unknown-linux-gnu",
                TargetFamily::Linux,
                BACKEND_LINUX_COMPILED,
                &[BACKEND_X11, BACKEND_WAYLAND][..],
            ),
            (
                "x86_64-pc-windows-msvc",
                TargetFamily::Windows,
                BACKEND_WIN32,
                &[BACKEND_WIN32][..],
            ),
            (
                "aarch64-apple-darwin",
                TargetFamily::Apple,
                BACKEND_APPKIT,
                &[BACKEND_APPKIT][..],
            ),
            (
                "x86_64-apple-darwin",
                TargetFamily::Apple,
                BACKEND_APPKIT,
                &[BACKEND_APPKIT][..],
            ),
            (
                "wasm32-unknown-unknown",
                TargetFamily::Other,
                UNSUPPORTED_BACKEND,
                &[][..],
            ),
            (
                "x86_64-unknown-freebsd",
                TargetFamily::Other,
                UNSUPPORTED_BACKEND,
                &[][..],
            ),
        ] {
            assert_eq!(TargetFamily::of(target), family, "{target}");
            assert_eq!(family.compiled_backend(), compiled, "{target}");
            assert_eq!(family.runtime_backends(), runtime, "{target}");
        }
    }

    #[test]
    fn the_compiled_label_never_stands_in_for_a_window_path() {
        for family in [
            TargetFamily::Linux,
            TargetFamily::Windows,
            TargetFamily::Apple,
        ] {
            let compiled = family.compiled_backend();
            let paths = family.runtime_backends();
            assert_eq!(
                paths.contains(&compiled),
                paths.len() == 1,
                "only a single-path family may label its one path as the compiled set: {family:?}"
            );
        }
    }

    #[test]
    fn this_build_names_a_supported_backend_for_its_own_target() {
        assert_ne!(iced_backend(), UNSUPPORTED_BACKEND, "{TARGET_TRIPLE}");
        assert_eq!(
            iced_backend(),
            TargetFamily::of(TARGET_TRIPLE).compiled_backend()
        );
    }
}
