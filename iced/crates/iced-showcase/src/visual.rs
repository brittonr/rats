//! Offscreen visual snapshots of the supported Iced fixtures, bound to the exact target.
//!
//! Each supported fixture is drawn by the same view functions as the native
//! shell into the software renderer at a fixed size and scale, with the font
//! Iced embeds, and encoded as a deterministic PNG. The manifest binds every
//! artifact to the fixture, the `iced-visual` adapter, the target triple, the
//! Iced release, the renderer, the font identity, the size, and the BLAKE3 of
//! the bytes. Bytes are exact per target: a capture is checked against its
//! recorded entry, and any difference fails with a stable code. Validation only
//! reads. The only writer is [`write_visual_evidence`], which an explicit
//! generate command calls, so a drifted artifact is never silently re-baselined.

use std::collections::BTreeSet;
use std::path::Path;

use iced::widget::container;
use iced::{Color, Element};
use iced_widgets::headless::{HeadlessSurface, RENDERER_NAME};
use iced_widgets::snapshot::{embedded_font_identity, encode_png, png_dimensions};
use ratcore::hash::blake3_hex;
use rats_verify::renderer_target_policy::{ADAPTER_ICED_SEMANTIC, ADAPTER_ICED_VISUAL};
use serde::{Deserialize, Serialize};

use crate::evidence::{json_bytes, write_bytes};
use crate::fixtures::{
    IcedChromeFixture, IcedDialogFixture, IcedFixtureStatus, IcedThemeFixture, iced_chrome_fixture,
    iced_dialog_fixture, iced_fixture_coverage, iced_theme_fixture, iced_workspace_fixture,
};
use crate::replay::IcedReplayArtifact;
use crate::views;

/// Repository-relative path of the checked visual manifest.
pub const VISUAL_MANIFEST_PATH: &str = "docs/generated/iced/visual-manifest.json";
/// Repository-relative directory of the checked PNG artifacts.
pub const VISUAL_DIRECTORY: &str = "docs/generated/iced/visual";
const MANIFEST_SCHEMA: &str = "iced.visual-manifest.v1";
/// Targets whose visual captures are checked in.
///
/// Bytes are exact per target. The generator refuses to write from any other
/// target, and the evidence matrix reports the role pending there instead of
/// comparing against another target's bytes. Adding a target is a deliberate act
/// that needs that target's own reviewed captures.
pub const VISUAL_TARGETS: [&str; 1] = ["x86_64-unknown-linux-gnu"];
/// Width in character cells the chrome fixture is laid out for, as in the native shell.
const CHROME_CELLS: u16 = 120;
const FRAME_WIDTH: u32 = 900;

/// The toolchain facts a capture's bytes depend on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureIdentity {
    /// Exact Cargo target triple the capture was produced for.
    pub target_triple: String,
    /// Pinned Iced release.
    pub iced_version: String,
    /// Software renderer that rasterized the pixels.
    pub renderer: String,
    /// Embedded font family.
    pub font_family: String,
    /// BLAKE3 over the font bytes Iced's font system held.
    pub font_blake3: String,
}

/// One manifest entry binding a PNG artifact to everything its bytes depend on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualEntry {
    /// Shared or replay fixture identity.
    pub fixture_id: String,
    /// Registered evidence adapter, always `iced-visual`.
    pub adapter: String,
    /// Repository-relative PNG path.
    pub artifact_path: String,
    /// BLAKE3 of the PNG bytes.
    pub blake3: String,
    /// Width in logical pixels, at a scale of one.
    pub width: u32,
    /// Height in logical pixels, at a scale of one.
    pub height: u32,
    /// Toolchain facts the bytes are exact for.
    pub binding: CaptureIdentity,
}

/// The checked visual manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualManifest {
    /// Schema identity.
    pub schema: String,
    /// One entry per supported fixture, ordered by fixture identity.
    pub entries: Vec<VisualEntry>,
}

/// One fresh offscreen capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualCapture {
    /// Fixture identity.
    pub fixture_id: String,
    /// Toolchain facts the capture was produced under.
    pub binding: CaptureIdentity,
    /// Width in logical pixels.
    pub width: u32,
    /// Height in logical pixels.
    pub height: u32,
    /// Deterministic PNG bytes.
    pub png: Vec<u8>,
}

/// Stable visual validation diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VisualIssueCode {
    /// The manifest is unreadable, unparseable, or carries the wrong schema.
    MalformedManifest,
    /// A supported fixture has no entry.
    MissingEntry,
    /// An entry names a fixture that is not supported.
    UnexpectedEntry,
    /// A fixture has more than one entry.
    DuplicateEntry,
    /// An entry names an adapter other than `iced-visual`.
    WrongAdapter,
    /// An entry attaches the Iced semantic adapter to visual evidence.
    SemanticAsVisual,
    /// An artifact is absent from disk.
    MissingArtifact,
    /// An artifact file is not in the manifest.
    OrphanArtifact,
    /// An artifact is not a PNG.
    NotPng,
    /// Bytes differ from the entry's BLAKE3.
    BytesDrifted,
    /// Pixel size differs from the entry.
    SizeDrifted,
    /// Font identity differs from the entry.
    FontDrifted,
    /// Renderer differs from the entry.
    RendererDrifted,
    /// Iced release differs from the entry.
    VersionDrifted,
    /// Target triple differs from the entry.
    TargetDrifted,
    /// A fresh capture could not be produced.
    CaptureFailed,
}

/// Deterministic visual validation issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualIssue {
    /// Stable issue code.
    pub code: VisualIssueCode,
    /// Fixture, path, or field the issue concerns.
    pub subject: String,
    /// Human-readable explanation.
    pub message: String,
}

fn issue(
    code: VisualIssueCode,
    subject: impl Into<String>,
    message: impl Into<String>,
) -> VisualIssue {
    VisualIssue {
        code,
        subject: subject.into(),
        message: message.into(),
    }
}

/// Returns the fixtures that have visual evidence, in manifest order.
///
/// These are exactly the fixtures the Iced coverage inventory marks supported.
#[must_use]
pub fn visual_fixture_ids() -> Vec<String> {
    let mut ids = iced_fixture_coverage()
        .into_iter()
        .filter(|row| row.status == IcedFixtureStatus::Supported)
        .map(|row| row.fixture_id)
        .collect::<Vec<_>>();
    ids.sort();
    ids
}

/// Returns the repository-relative artifact path of one fixture's PNG.
#[must_use]
pub fn artifact_path(fixture_id: &str) -> String {
    format!(
        "{VISUAL_DIRECTORY}/{}.{ADAPTER_ICED_VISUAL}.png",
        fixture_id.replace('.', "-")
    )
}

/// Returns the toolchain facts a capture made now would be bound to.
///
/// # Errors
///
/// Returns an error when the embedded font is not registered, because a capture
/// without it would silently use the host's fonts.
pub fn current_identity() -> Result<CaptureIdentity, String> {
    let font = embedded_font_identity().ok_or("the embedded font is not registered")?;
    Ok(CaptureIdentity {
        target_triple: crate::TARGET_TRIPLE.to_string(),
        iced_version: crate::ICED_VERSION.to_string(),
        renderer: RENDERER_NAME.to_string(),
        font_family: font.family,
        font_blake3: font.blake3,
    })
}

struct FixtureData {
    theme: IcedThemeFixture,
    chrome: IcedChromeFixture,
    dialog: IcedDialogFixture,
    workspace: Vec<IcedReplayArtifact>,
}

impl FixtureData {
    fn new() -> Result<Self, String> {
        Ok(Self {
            theme: iced_theme_fixture()
                .map_err(|issues| format!("theme projection failed: {issues:?}"))?,
            chrome: iced_chrome_fixture(CHROME_CELLS),
            dialog: iced_dialog_fixture()
                .map_err(|issue| format!("dialog fixture failed: {issue:?}"))?,
            workspace: iced_workspace_fixture(),
        })
    }
}

/// Fixed logical size of one fixture's capture.
fn capture_size(fixture_id: &str) -> Option<(u32, u32)> {
    match fixture_id {
        "theme.tokens" => Some((FRAME_WIDTH, 330)),
        "chrome.shell" => Some((FRAME_WIDTH, 220)),
        "dialog.basic" => Some((FRAME_WIDTH, 240)),
        "workspace-shell.positive" | "workspace-shell.negative" => Some((FRAME_WIDTH, 170)),
        _ => None,
    }
}

fn fixture_element<'a>(fixture_id: &str, data: &'a FixtureData) -> Option<Element<'a, ()>> {
    let theme = data.theme.themes.first()?;
    let content: Element<'a, ()> = match fixture_id {
        "theme.tokens" => views::theme_tokens(&data.theme),
        "chrome.shell" => views::chrome_shell(&data.chrome, &()),
        "dialog.basic" => views::dialog_basic(&data.dialog, theme, |_| ()),
        "workspace-shell.positive" | "workspace-shell.negative" => views::workspace_card(
            data.workspace
                .iter()
                .find(|replay| replay.fixture_id == fixture_id)?,
        ),
        _ => return None,
    };
    Some(views::themed_frame(
        theme,
        container(content).padding(theme.padding),
    ))
}

fn capture_with(data: &FixtureData, fixture_id: &str) -> Result<VisualCapture, String> {
    let (width, height) = capture_size(fixture_id)
        .ok_or_else(|| format!("fixture {fixture_id} has no visual view"))?;
    let element = fixture_element(fixture_id, data)
        .ok_or_else(|| format!("fixture {fixture_id} has no visual view"))?;
    let background = data
        .theme
        .themes
        .first()
        .and_then(|theme| theme.color("background"))
        .unwrap_or(Color::BLACK);
    let mut surface = HeadlessSurface::new(width, height, background)
        .map_err(|error| format!("offscreen surface unavailable: {error:?}"))?;
    let pixels = surface.render(element, &views::shell_theme());
    Ok(VisualCapture {
        fixture_id: fixture_id.to_string(),
        binding: current_identity()?,
        width,
        height,
        png: encode_png(&pixels).map_err(|error| error.to_string())?,
    })
}

/// Captures one fixture offscreen.
///
/// # Errors
///
/// Returns an error for a fixture without a visual view, an unavailable surface
/// or embedded font, or a failed PNG encoding.
pub fn capture_fixture(fixture_id: &str) -> Result<VisualCapture, String> {
    capture_with(&FixtureData::new()?, fixture_id)
}

/// Captures every supported fixture offscreen.
///
/// # Errors
///
/// Returns the first capture failure.
pub fn capture_supported() -> Result<Vec<VisualCapture>, String> {
    let data = FixtureData::new()?;
    visual_fixture_ids()
        .iter()
        .map(|fixture_id| capture_with(&data, fixture_id))
        .collect()
}

/// Builds the manifest entry that records `capture`.
#[must_use]
pub fn entry_for(capture: &VisualCapture) -> VisualEntry {
    VisualEntry {
        fixture_id: capture.fixture_id.clone(),
        adapter: ADAPTER_ICED_VISUAL.to_string(),
        artifact_path: artifact_path(&capture.fixture_id),
        blake3: blake3_hex(&capture.png),
        width: capture.width,
        height: capture.height,
        binding: capture.binding.clone(),
    }
}

/// Builds the manifest that records `captures`, ordered by fixture identity.
#[must_use]
pub fn manifest_for(captures: &[VisualCapture]) -> VisualManifest {
    let mut entries = captures.iter().map(entry_for).collect::<Vec<_>>();
    entries.sort_by(|left, right| left.fixture_id.cmp(&right.fixture_id));
    VisualManifest {
        schema: MANIFEST_SCHEMA.to_string(),
        entries,
    }
}

/// Refuses a target that has no checked captures, so another target can never overwrite them.
///
/// # Errors
///
/// Returns an error naming the target and the targets that own checked captures.
pub fn check_generating_target(target: &str) -> Result<(), String> {
    if VISUAL_TARGETS.contains(&target) {
        Ok(())
    } else {
        Err(format!(
            "visual captures are checked in for {} only; refusing to overwrite them from {target}",
            VISUAL_TARGETS.join(", ")
        ))
    }
}

/// Writes every supported fixture's PNG and the manifest that binds them.
///
/// This is the only function that writes visual evidence, and only an explicit
/// generate command calls it.
///
/// # Errors
///
/// Returns a target refusal, or capture, directory, or write failures.
pub fn write_visual_evidence(root: impl AsRef<Path>) -> Result<(), String> {
    check_generating_target(crate::TARGET_TRIPLE)?;
    write_captures(root.as_ref(), &capture_supported()?)
}

fn write_captures(root: &Path, captures: &[VisualCapture]) -> Result<(), String> {
    for capture in captures {
        write_bytes(root.join(artifact_path(&capture.fixture_id)), &capture.png)?;
    }
    write_bytes(
        root.join(VISUAL_MANIFEST_PATH),
        &json_bytes(&manifest_for(captures)),
    )
}

fn binding_issues(entry: &VisualEntry, actual: &CaptureIdentity) -> Vec<VisualIssue> {
    let recorded = &entry.binding;
    let subject = &entry.fixture_id;
    let mut issues = Vec::new();
    if recorded.target_triple != actual.target_triple {
        issues.push(issue(
            VisualIssueCode::TargetDrifted,
            subject,
            format!(
                "entry is exact for {} but the capture is for {}",
                recorded.target_triple, actual.target_triple
            ),
        ));
    }
    if recorded.iced_version != actual.iced_version {
        issues.push(issue(
            VisualIssueCode::VersionDrifted,
            subject,
            format!(
                "entry records Iced {} but the capture used {}",
                recorded.iced_version, actual.iced_version
            ),
        ));
    }
    if recorded.renderer != actual.renderer {
        issues.push(issue(
            VisualIssueCode::RendererDrifted,
            subject,
            format!(
                "entry records renderer {} but the capture used {}",
                recorded.renderer, actual.renderer
            ),
        ));
    }
    if recorded.font_family != actual.font_family || recorded.font_blake3 != actual.font_blake3 {
        issues.push(issue(
            VisualIssueCode::FontDrifted,
            subject,
            "the font family or its bytes differ from the entry",
        ));
    }
    issues
}

/// Checks a fresh capture against the entry that recorded it.
///
/// Each difference is reported on its own: target, Iced release, renderer,
/// font, pixel size, and bytes. Bytes are exact per target, so a capture for a
/// different target never satisfies an entry even when it happens to match.
#[must_use]
pub fn validate_capture(entry: &VisualEntry, capture: &VisualCapture) -> Vec<VisualIssue> {
    let mut issues = binding_issues(entry, &capture.binding);
    if (capture.width, capture.height) != (entry.width, entry.height) {
        issues.push(issue(
            VisualIssueCode::SizeDrifted,
            &entry.fixture_id,
            format!(
                "entry records {}x{} but the capture is {}x{}",
                entry.width, entry.height, capture.width, capture.height
            ),
        ));
    }
    if blake3_hex(&capture.png) != entry.blake3 {
        issues.push(issue(
            VisualIssueCode::BytesDrifted,
            &entry.fixture_id,
            "the capture's bytes differ from the entry's BLAKE3",
        ));
    }
    issues
}

/// Checks the checked-in artifact bytes against the entry. `None` means the file is absent.
#[must_use]
pub fn validate_artifact(entry: &VisualEntry, bytes: Option<&[u8]>) -> Vec<VisualIssue> {
    let path = &entry.artifact_path;
    let Some(bytes) = bytes else {
        return vec![issue(
            VisualIssueCode::MissingArtifact,
            path,
            "the artifact is absent",
        )];
    };
    let mut issues = Vec::new();
    match png_dimensions(bytes) {
        None => issues.push(issue(
            VisualIssueCode::NotPng,
            path,
            "the artifact is not a PNG with a well-formed header",
        )),
        Some(size) if size != (entry.width, entry.height) => issues.push(issue(
            VisualIssueCode::SizeDrifted,
            path,
            format!(
                "entry records {}x{} but the artifact is {}x{}",
                entry.width, entry.height, size.0, size.1
            ),
        )),
        Some(_) => {}
    }
    if blake3_hex(bytes) != entry.blake3 {
        issues.push(issue(
            VisualIssueCode::BytesDrifted,
            path,
            "the artifact's bytes differ from the entry's BLAKE3",
        ));
    }
    issues
}

/// Checks the manifest's shape: schema, adapter role, and one entry per supported fixture.
#[must_use]
pub fn validate_manifest(manifest: &VisualManifest, expected: &[String]) -> Vec<VisualIssue> {
    let mut issues = Vec::new();
    if manifest.schema != MANIFEST_SCHEMA {
        issues.push(issue(
            VisualIssueCode::MalformedManifest,
            "schema",
            format!("expected {MANIFEST_SCHEMA} but found {}", manifest.schema),
        ));
    }
    let wanted = expected.iter().collect::<BTreeSet<_>>();
    let mut seen = BTreeSet::new();
    for entry in &manifest.entries {
        if !seen.insert(&entry.fixture_id) {
            issues.push(issue(
                VisualIssueCode::DuplicateEntry,
                &entry.fixture_id,
                "a fixture has exactly one visual entry",
            ));
        }
        if !wanted.contains(&entry.fixture_id) {
            issues.push(issue(
                VisualIssueCode::UnexpectedEntry,
                &entry.fixture_id,
                "the fixture is not supported by the Iced coverage inventory",
            ));
        }
        if entry.adapter == ADAPTER_ICED_SEMANTIC {
            issues.push(issue(
                VisualIssueCode::SemanticAsVisual,
                &entry.fixture_id,
                "semantic Iced bytes cannot satisfy visual snapshot evidence",
            ));
        } else if entry.adapter != ADAPTER_ICED_VISUAL {
            issues.push(issue(
                VisualIssueCode::WrongAdapter,
                &entry.fixture_id,
                format!(
                    "visual entries use {ADAPTER_ICED_VISUAL}, not {}",
                    entry.adapter
                ),
            ));
        }
    }
    for fixture in expected {
        if !seen.contains(fixture) {
            issues.push(issue(
                VisualIssueCode::MissingEntry,
                fixture,
                "a supported fixture needs a visual entry",
            ));
        }
    }
    issues
}

fn orphan_issues(root: &Path, manifest: &VisualManifest) -> Vec<VisualIssue> {
    let recorded = manifest
        .entries
        .iter()
        .map(|entry| entry.artifact_path.as_str())
        .collect::<BTreeSet<_>>();
    let Ok(listing) = std::fs::read_dir(root.join(VISUAL_DIRECTORY)) else {
        return Vec::new();
    };
    listing
        .filter_map(Result::ok)
        .filter_map(|file| {
            let name = file.file_name().into_string().ok()?;
            let path = format!("{VISUAL_DIRECTORY}/{name}");
            (!recorded.contains(path.as_str())).then(|| {
                issue(
                    VisualIssueCode::OrphanArtifact,
                    path,
                    "the file is not referenced by the visual manifest",
                )
            })
        })
        .collect()
}

/// Validates the checked visual evidence under `root` without writing anything.
///
/// The manifest is checked for shape, every artifact against its entry, and a
/// fresh offscreen capture of every fixture against the same entry. A drifted
/// artifact is reported, never rewritten.
#[must_use]
pub fn validate_visual_evidence(root: impl AsRef<Path>) -> Vec<VisualIssue> {
    let root = root.as_ref();
    let manifest = match std::fs::read(root.join(VISUAL_MANIFEST_PATH)) {
        Err(error) => {
            return vec![issue(
                VisualIssueCode::MalformedManifest,
                VISUAL_MANIFEST_PATH,
                format!("the manifest cannot be read: {error}"),
            )];
        }
        Ok(bytes) => match serde_json::from_slice::<VisualManifest>(&bytes) {
            Ok(manifest) => manifest,
            Err(error) => {
                return vec![issue(
                    VisualIssueCode::MalformedManifest,
                    VISUAL_MANIFEST_PATH,
                    format!("the manifest cannot be parsed: {error}"),
                )];
            }
        },
    };
    let expected = visual_fixture_ids();
    let mut issues = validate_manifest(&manifest, &expected);
    issues.extend(orphan_issues(root, &manifest));
    for entry in &manifest.entries {
        let bytes = std::fs::read(root.join(&entry.artifact_path)).ok();
        issues.extend(validate_artifact(entry, bytes.as_deref()));
    }
    match FixtureData::new() {
        Err(error) => issues.push(issue(VisualIssueCode::CaptureFailed, "fixtures", error)),
        Ok(data) => {
            for entry in manifest
                .entries
                .iter()
                .filter(|entry| expected.contains(&entry.fixture_id))
            {
                match capture_with(&data, &entry.fixture_id) {
                    Ok(capture) => issues.extend(validate_capture(entry, &capture)),
                    Err(error) => issues.push(issue(
                        VisualIssueCode::CaptureFailed,
                        &entry.fixture_id,
                        error,
                    )),
                }
            }
        }
    }
    issues.sort_by(|left, right| {
        format!("{:?}:{}", left.code, left.subject)
            .cmp(&format!("{:?}:{}", right.code, right.subject))
    });
    issues
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use iced_widgets::snapshot::embedded_font_lacks;
    use ratcore::showcase_fixtures::FixtureId;
    use rats_verify::renderer_target_policy::{
        BuiltInRendererScope, built_in_renderer_registry, built_in_renderer_scope,
    };
    use rats_verify::snapshot_docs::{
        SnapshotArtifact, SnapshotManifestEntry, SnapshotSize,
        validate_snapshot_manifest_with_policy,
    };

    use super::*;

    fn codes(issues: &[VisualIssue]) -> Vec<VisualIssueCode> {
        let mut codes = issues.iter().map(|issue| issue.code).collect::<Vec<_>>();
        codes.sort();
        codes
    }

    fn sample() -> (VisualEntry, VisualCapture) {
        let capture = capture_fixture("chrome.shell").expect("chrome.shell captures");
        (entry_for(&capture), capture)
    }

    fn scratch(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("iced-visual-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("scratch directory");
        path
    }

    #[test]
    fn only_a_target_with_checked_captures_may_generate_them() {
        assert_eq!(check_generating_target("x86_64-unknown-linux-gnu"), Ok(()));
        for other in ["aarch64-apple-darwin", "x86_64-pc-windows-msvc", ""] {
            let refusal = check_generating_target(other).expect_err(other);
            assert!(refusal.contains("refusing to overwrite"), "{refusal}");
            assert!(refusal.contains("x86_64-unknown-linux-gnu"), "{refusal}");
        }
        assert!(
            VISUAL_TARGETS.contains(&crate::TARGET_TRIPLE) || cfg!(not(target_os = "linux")),
            "the Linux build target owns checked captures"
        );
    }

    #[test]
    fn repeated_renders_are_byte_identical() {
        let first = capture_supported().expect("first pass");
        let second = capture_supported().expect("second pass");
        assert_eq!(first, second, "bytes and bindings repeat exactly");
        assert!(first.iter().all(|capture| !capture.png.is_empty()));
    }

    #[test]
    fn every_supported_fixture_has_exactly_one_capture_with_a_bound_size() {
        let captures = capture_supported().expect("captures");
        let ids = captures
            .iter()
            .map(|capture| capture.fixture_id.clone())
            .collect::<Vec<_>>();
        assert_eq!(ids, visual_fixture_ids());
        assert!(!ids.is_empty());
        for capture in &captures {
            assert_eq!(
                png_dimensions(&capture.png),
                Some((capture.width, capture.height)),
                "{}",
                capture.fixture_id
            );
            let again = capture_fixture(&capture.fixture_id).expect("single capture");
            assert_eq!(&again, capture, "one fixture alone captures the same bytes");
        }
        assert!(
            capture_fixture("knowledge.workflow").is_err(),
            "unsupported fixtures have no view"
        );
    }

    #[test]
    fn a_capture_binds_the_exact_toolchain_it_was_made_with() {
        let binding = current_identity().expect("identity");
        assert_eq!(binding.target_triple, crate::TARGET_TRIPLE);
        assert_eq!(binding.iced_version, crate::ICED_VERSION);
        assert_eq!(binding.renderer, "tiny-skia");
        assert_eq!(binding.font_family, "Fira Sans");
        assert_eq!(binding.font_blake3.len(), 64);
        let (entry, capture) = sample();
        assert_eq!(entry.binding, binding);
        assert_eq!(capture.binding, binding);
        assert_eq!(entry.adapter, ADAPTER_ICED_VISUAL);
        assert_eq!(
            entry.artifact_path,
            "docs/generated/iced/visual/chrome-shell.iced-visual.png"
        );
    }

    #[test]
    fn a_faithful_capture_and_artifact_validate_clean() {
        let mut reversed = capture_supported().expect("captures");
        reversed.reverse();
        let ordered = manifest_for(&reversed)
            .entries
            .into_iter()
            .map(|entry| entry.fixture_id)
            .collect::<Vec<_>>();
        assert_eq!(
            ordered,
            visual_fixture_ids(),
            "manifest order does not depend on capture order"
        );

        let (entry, capture) = sample();
        assert_eq!(validate_capture(&entry, &capture), []);
        assert_eq!(validate_artifact(&entry, Some(&capture.png)), []);
    }

    #[test]
    fn each_kind_of_drift_fails_with_its_own_stable_code() {
        let (entry, capture) = sample();
        let mut flipped = capture.clone();
        let last = flipped.png.len() - 1;
        flipped.png[last] ^= 0x01;
        let cases: Vec<(&str, VisualCapture, VisualIssueCode)> = vec![
            ("bytes", flipped, VisualIssueCode::BytesDrifted),
            (
                "size",
                VisualCapture {
                    width: capture.width + 1,
                    ..capture.clone()
                },
                VisualIssueCode::SizeDrifted,
            ),
            (
                "font bytes",
                VisualCapture {
                    binding: CaptureIdentity {
                        font_blake3: "0".repeat(64),
                        ..capture.binding.clone()
                    },
                    ..capture.clone()
                },
                VisualIssueCode::FontDrifted,
            ),
            (
                "font family",
                VisualCapture {
                    binding: CaptureIdentity {
                        font_family: "Other Sans".to_string(),
                        ..capture.binding.clone()
                    },
                    ..capture.clone()
                },
                VisualIssueCode::FontDrifted,
            ),
            (
                "renderer",
                VisualCapture {
                    binding: CaptureIdentity {
                        renderer: "wgpu".to_string(),
                        ..capture.binding.clone()
                    },
                    ..capture.clone()
                },
                VisualIssueCode::RendererDrifted,
            ),
            (
                "version",
                VisualCapture {
                    binding: CaptureIdentity {
                        iced_version: "0.15.0".to_string(),
                        ..capture.binding.clone()
                    },
                    ..capture.clone()
                },
                VisualIssueCode::VersionDrifted,
            ),
            (
                "target",
                VisualCapture {
                    binding: CaptureIdentity {
                        target_triple: "aarch64-apple-darwin".to_string(),
                        ..capture.binding.clone()
                    },
                    ..capture.clone()
                },
                VisualIssueCode::TargetDrifted,
            ),
        ];
        for (label, drifted, expected) in cases {
            assert_eq!(
                codes(&validate_capture(&entry, &drifted)),
                [expected],
                "{label}: exactly the one matching diagnostic"
            );
        }
    }

    #[test]
    fn independent_drifts_are_all_reported() {
        let (entry, capture) = sample();
        let drifted = VisualCapture {
            width: capture.width + 1,
            binding: CaptureIdentity {
                target_triple: "x86_64-pc-windows-msvc".to_string(),
                renderer: "wgpu".to_string(),
                ..capture.binding.clone()
            },
            png: b"not the same bytes".to_vec(),
            ..capture
        };
        assert_eq!(
            codes(&validate_capture(&entry, &drifted)),
            [
                VisualIssueCode::BytesDrifted,
                VisualIssueCode::SizeDrifted,
                VisualIssueCode::RendererDrifted,
                VisualIssueCode::TargetDrifted,
            ]
        );
    }

    #[test]
    fn artifact_bytes_are_checked_for_presence_format_size_and_hash() {
        let (entry, capture) = sample();
        assert_eq!(
            codes(&validate_artifact(&entry, None)),
            [VisualIssueCode::MissingArtifact]
        );
        assert_eq!(
            codes(&validate_artifact(&entry, Some(b"plain text, not a png"))),
            [VisualIssueCode::NotPng, VisualIssueCode::BytesDrifted]
        );
        let mut wider = entry.clone();
        wider.width += 1;
        assert_eq!(
            codes(&validate_artifact(&wider, Some(&capture.png))),
            [VisualIssueCode::SizeDrifted]
        );
        let mut tampered = capture.png.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert_eq!(
            codes(&validate_artifact(&entry, Some(&tampered))),
            [VisualIssueCode::BytesDrifted]
        );
    }

    #[test]
    fn semantic_bytes_cannot_be_attached_to_a_visual_entry() {
        let expected = visual_fixture_ids();
        let (entry, _) = sample();
        let semantic_artifact = iced_workspace_fixture()
            .into_iter()
            .next()
            .expect("a semantic replay artifact");

        // Relabeled as the semantic adapter.
        let relabeled = VisualEntry {
            adapter: ADAPTER_ICED_SEMANTIC.to_string(),
            ..entry.clone()
        };
        let manifest = VisualManifest {
            schema: MANIFEST_SCHEMA.to_string(),
            entries: vec![relabeled.clone()],
        };
        assert!(
            codes(&validate_manifest(&manifest, &expected))
                .contains(&VisualIssueCode::SemanticAsVisual)
        );

        // Some other adapter.
        let other = VisualEntry {
            adapter: "iced-replay".to_string(),
            ..entry.clone()
        };
        let manifest = VisualManifest {
            schema: MANIFEST_SCHEMA.to_string(),
            entries: vec![other],
        };
        let found = codes(&validate_manifest(&manifest, &expected));
        assert!(found.contains(&VisualIssueCode::WrongAdapter));
        assert!(!found.contains(&VisualIssueCode::SemanticAsVisual));

        // The semantic bytes themselves, under the visual adapter's entry.
        let hashed = VisualEntry {
            blake3: blake3_hex(&semantic_artifact.bytes),
            ..entry
        };
        let found = codes(&validate_artifact(&hashed, Some(&semantic_artifact.bytes)));
        assert_eq!(found, [VisualIssueCode::NotPng], "same hash, but not a PNG");
    }

    #[test]
    fn the_manifest_needs_exactly_one_entry_per_supported_fixture() {
        let expected = visual_fixture_ids();
        let captures = capture_supported().expect("captures");
        let manifest = manifest_for(&captures);
        assert_eq!(validate_manifest(&manifest, &expected), []);

        let mut missing = manifest.clone();
        let removed = missing.entries.remove(0);
        assert_eq!(
            codes(&validate_manifest(&missing, &expected)),
            [VisualIssueCode::MissingEntry]
        );

        let mut duplicated = manifest.clone();
        duplicated.entries.push(removed.clone());
        assert_eq!(
            codes(&validate_manifest(&duplicated, &expected)),
            [VisualIssueCode::DuplicateEntry]
        );

        let mut unexpected = manifest.clone();
        unexpected.entries.push(VisualEntry {
            fixture_id: "knowledge.workflow".to_string(),
            ..removed
        });
        assert_eq!(
            codes(&validate_manifest(&unexpected, &expected)),
            [VisualIssueCode::UnexpectedEntry]
        );

        let mut schema = manifest;
        schema.schema = "iced.visual-manifest.v0".to_string();
        assert_eq!(
            codes(&validate_manifest(&schema, &expected)),
            [VisualIssueCode::MalformedManifest]
        );
    }

    #[test]
    fn generated_evidence_validates_clean_and_a_drifted_artifact_is_never_rebaselined() {
        let root = scratch("rebaseline");
        write_captures(&root, &capture_supported().expect("captures")).expect("generate");
        assert_eq!(validate_visual_evidence(&root), []);

        // Drift one artifact and add an unreferenced file.
        let target = root.join(artifact_path("theme.tokens"));
        let mut drifted = std::fs::read(&target).expect("artifact");
        let last = drifted.len() - 1;
        drifted[last] ^= 0x01;
        std::fs::write(&target, &drifted).expect("drift");
        let stray = root.join(VISUAL_DIRECTORY).join("stray.png");
        std::fs::write(&stray, b"x").expect("stray");
        let manifest_before = std::fs::read(root.join(VISUAL_MANIFEST_PATH)).expect("manifest");

        let issues = validate_visual_evidence(&root);
        let found = codes(&issues);
        assert!(found.contains(&VisualIssueCode::BytesDrifted), "{issues:?}");
        assert!(
            found.contains(&VisualIssueCode::OrphanArtifact),
            "{issues:?}"
        );
        assert_eq!(
            std::fs::read(&target).expect("artifact"),
            drifted,
            "never rewritten"
        );
        assert_eq!(
            std::fs::read(root.join(VISUAL_MANIFEST_PATH)).expect("manifest"),
            manifest_before,
            "the manifest is never re-baselined"
        );

        // A missing artifact and an unreadable manifest are named, not repaired.
        std::fs::remove_file(&target).expect("remove");
        assert!(
            codes(&validate_visual_evidence(&root)).contains(&VisualIssueCode::MissingArtifact)
        );
        std::fs::write(root.join(VISUAL_MANIFEST_PATH), b"{ not json").expect("corrupt");
        assert_eq!(
            codes(&validate_visual_evidence(&root)),
            [VisualIssueCode::MalformedManifest]
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_orchestrator_reports_manifest_shape_problems_without_cascading_noise() {
        let root = scratch("shape");
        write_captures(&root, &capture_supported().expect("captures")).expect("generate");
        let path = root.join(VISUAL_MANIFEST_PATH);
        let original: VisualManifest =
            serde_json::from_slice(&std::fs::read(&path).expect("manifest")).expect("parses");

        // A supported fixture without an entry, whose PNG is then unreferenced.
        let mut missing = original.clone();
        let removed = missing.entries.remove(0);
        std::fs::write(&path, json_bytes(&missing)).expect("rewrite");
        assert_eq!(
            codes(&validate_visual_evidence(&root)),
            [
                VisualIssueCode::MissingEntry,
                VisualIssueCode::OrphanArtifact
            ]
        );

        // An entry for an unsupported fixture is named, and no capture is attempted for it.
        let mut unexpected = original;
        unexpected.entries.push(VisualEntry {
            fixture_id: "knowledge.workflow".to_string(),
            ..removed
        });
        std::fs::write(&path, json_bytes(&unexpected)).expect("rewrite");
        assert_eq!(
            codes(&validate_visual_evidence(&root)),
            [VisualIssueCode::UnexpectedEntry]
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_entry_recorded_for_another_target_never_validates_on_this_one() {
        let root = scratch("target");
        write_captures(&root, &capture_supported().expect("captures")).expect("generate");
        let path = root.join(VISUAL_MANIFEST_PATH);
        let mut manifest: VisualManifest =
            serde_json::from_slice(&std::fs::read(&path).expect("manifest")).expect("parses");
        for entry in &mut manifest.entries {
            entry.binding.target_triple = "x86_64-pc-windows-msvc".to_string();
        }
        std::fs::write(&path, json_bytes(&manifest)).expect("rewrite");
        let found = codes(&validate_visual_evidence(&root));
        assert_eq!(
            found,
            vec![VisualIssueCode::TargetDrifted; manifest.entries.len()],
            "one target diagnostic per entry, and nothing else"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn entries_are_valid_shared_snapshot_manifest_entries() {
        let captures = capture_supported().expect("captures");
        let entries = captures
            .iter()
            .map(|capture| {
                SnapshotManifestEntry::for_evidence_adapter(
                    capture.fixture_id.as_str(),
                    rats_verify::renderer_target_policy::EvidenceAdapterId::new(
                        ADAPTER_ICED_VISUAL,
                    ),
                    artifact_path(&capture.fixture_id),
                    &capture.png,
                    SnapshotSize::new(
                        u16::try_from(capture.width).expect("width fits"),
                        u16::try_from(capture.height).expect("height fits"),
                    ),
                )
            })
            .collect::<Vec<_>>();
        let artifacts = captures
            .iter()
            .map(|capture| {
                SnapshotArtifact::new(artifact_path(&capture.fixture_id), capture.png.clone())
            })
            .collect::<Vec<_>>();
        let fixtures = captures
            .iter()
            .map(|capture| FixtureId::new(capture.fixture_id.as_str()))
            .collect::<BTreeSet<_>>();
        let registry = built_in_renderer_registry();
        let evidence = built_in_renderer_scope(BuiltInRendererScope::IcedEvidenceAdapters);
        let maintained = built_in_renderer_scope(BuiltInRendererScope::SnapshotVisualAdapters);
        for scope in [&evidence, &maintained] {
            let report = validate_snapshot_manifest_with_policy(
                &entries, &fixtures, &artifacts, &registry, scope,
            );
            assert_eq!(
                report.issues,
                [],
                "the shared validator accepts the Iced visual entries under {}",
                scope.id
            );
        }

        // The shared validator also rejects the same entry relabeled as semantic bytes: the
        // Iced evidence scope knows the adapter but not for this role, and the maintained
        // visual scope does not contain it at all.
        let relabeled = SnapshotManifestEntry::for_evidence_adapter(
            captures[0].fixture_id.as_str(),
            rats_verify::renderer_target_policy::EvidenceAdapterId::new(ADAPTER_ICED_SEMANTIC),
            artifact_path(&captures[0].fixture_id),
            &captures[0].png,
            SnapshotSize::new(1, 1),
        );
        for scope in [&evidence, &maintained] {
            let report = validate_snapshot_manifest_with_policy(
                std::slice::from_ref(&relabeled),
                &fixtures,
                &artifacts,
                &registry,
                scope,
            );
            assert!(
                report.issues.iter().any(|found| found.code
                    == rats_verify::snapshot_docs::SnapshotIssueCode::WrongEvidenceRole),
                "{}: {:?}",
                scope.id,
                report.issues
            );
        }
        let outside = validate_snapshot_manifest_with_policy(
            std::slice::from_ref(&relabeled),
            &fixtures,
            &artifacts,
            &registry,
            &maintained,
        );
        assert!(
            outside.issues.iter().any(|found| found.code
                == rats_verify::snapshot_docs::SnapshotIssueCode::UnknownEvidenceAdapter),
            "{:?}",
            outside.issues
        );
    }

    #[test]
    fn the_shared_baseline_embeds_exactly_the_captures_this_target_produces() {
        if !VISUAL_TARGETS.contains(&crate::TARGET_TRIPLE) {
            // Captures are exact per target and the checked bytes belong only to the listed
            // targets, so another target has nothing to compare against.
            return;
        }
        let captures = capture_supported().expect("captures");
        let baseline = rats_verify::snapshot_docs::built_in_snapshot_artifacts();
        for fixture in ["chrome.shell", "dialog.basic", "theme.tokens"] {
            let capture = captures
                .iter()
                .find(|capture| capture.fixture_id == fixture)
                .unwrap_or_else(|| panic!("{fixture} is captured"));
            let embedded = baseline
                .iter()
                .find(|artifact| artifact.path == artifact_path(fixture))
                .unwrap_or_else(|| panic!("{fixture} is in the Ratcore baseline"));
            assert!(
                embedded.bytes == capture.png,
                "{fixture}: the Ratcore snapshot baseline must equal a fresh capture"
            );
        }
    }

    #[test]
    fn every_drawn_character_exists_in_the_embedded_font() {
        let data = FixtureData::new().expect("fixture data");
        let mut texts = vec![include_str!("views.rs").to_string()];
        for theme in &data.theme.themes {
            texts.push(format!("{} {}", theme.name, theme.variant));
        }
        for surface in &data.chrome.surfaces {
            texts.push(surface.title.clone());
            texts.extend(surface.items.iter().map(|item| item.label.clone()));
        }
        texts.push(data.chrome.content_slot_id.clone());
        let dialog = data.dialog.adapter.projection();
        texts.push(dialog.title.clone());
        texts.push(data.dialog.body.clone());
        texts.extend(dialog.controls.iter().map(|control| control.label.clone()));
        for replay in &data.workspace {
            texts.push(replay.fixture_id.clone());
            texts.push(replay.blake3.clone());
            texts.extend(replay.state.values().cloned());
            texts.extend(replay.effects.iter().cloned());
            texts.extend(replay.diagnostics.iter().cloned());
        }
        let _surface = HeadlessSurface::new(8, 8, Color::BLACK).expect("registers the font");
        assert_eq!(
            embedded_font_lacks(&texts.join("\n")),
            Vec::<char>::new(),
            "a missing glyph would fall back to the host's fonts and make bytes host-dependent"
        );
    }

    #[test]
    fn the_dialog_clips_in_a_tiny_surface_instead_of_panicking() {
        let data = FixtureData::new().expect("fixture data");
        let theme = data.theme.themes.first().expect("a projected theme");
        let mut surface = HeadlessSurface::new(24, 12, Color::BLACK).expect("tiny surface");
        let pixels = surface.render(
            views::themed_frame(theme, views::dialog_basic(&data.dialog, theme, |_| ())),
            &views::shell_theme(),
        );
        assert_eq!((pixels.width(), pixels.height()), (24, 12));
    }
}
