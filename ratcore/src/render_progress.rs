//! Controlled tiled-render progress projection.
//!
//! The application owns the render workflow, its fetched snapshot, cursor
//! storage, reconnect policy, artifact provenance and every backend effect.
//! This module only folds supplied snapshots and admitted events into a
//! bounded, generation-guarded presentation projection and typed intents.
//! Repeated deliveries never duplicate buffers or coverage, stale generations
//! never overwrite the selected render, and a retention gap enters an explicit
//! resnapshot-required state instead of guessing continuity.

use std::collections::BTreeMap;
use std::collections::VecDeque;
use std::fmt;

/// Longest accepted opaque identity.
pub const MAX_IDENTIFIER_BYTES: usize = 96;
/// Greatest accepted region count.
pub const MAX_REGIONS: usize = 512;
/// Greatest retained event-summary count.
pub const MAX_RETAINED_EVENTS: usize = 256;
/// Greatest accepted image dimension on either axis.
pub const MAX_IMAGE_DIMENSION: u32 = 8_192;
/// Greatest accepted image area.
pub const MAX_IMAGE_PIXELS: u64 = 67_108_864;
/// Greatest aggregate decoded artifact bytes.
pub const MAX_DECODED_BYTES: u64 = 268_435_456;
/// Greatest accepted update rate in one sliding second.
pub const MAX_UPDATES_PER_SECOND: u32 = 240;
/// Greatest retained projection notice count.
pub const MAX_NOTICES: usize = 32;

/// One opaque validated identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpaqueId(String);

impl OpaqueId {
    /// Validates an opaque identity.
    ///
    /// # Errors
    ///
    /// Returns an identity error for empty, long or whitespace-bearing values.
    pub fn try_new(value: impl Into<String>) -> Result<Self, ProjectionError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ProjectionError::EmptyIdentity);
        }
        if value.len() > MAX_IDENTIFIER_BYTES {
            return Err(ProjectionError::IdentityTooLong);
        }
        if value.trim() != value || value.chars().any(char::is_whitespace) {
            return Err(ProjectionError::IdentityWhitespace);
        }
        Ok(Self(value))
    }

    /// Returns the validated text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Selected render identity.
pub type RenderId = OpaqueId;
/// Accepted region identity.
pub type RegionId = OpaqueId;
/// Artifact identity supplied by the application adapter.
pub type ArtifactId = OpaqueId;

/// Positive render generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderGeneration(u64);

impl RenderGeneration {
    /// Rebuilds a generation from a positive wire value.
    #[must_use]
    pub const fn from_wire(value: u64) -> Option<Self> {
        if value == 0 { None } else { Some(Self(value)) }
    }

    /// Returns the wire-visible value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Positive scene/configuration generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SceneGeneration(u64);

impl SceneGeneration {
    /// Rebuilds a generation from a positive wire value.
    #[must_use]
    pub const fn from_wire(value: u64) -> Option<Self> {
        if value == 0 { None } else { Some(Self(value)) }
    }

    /// Returns the wire-visible value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Bounded expected image geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImageGeometry {
    width: u32,
    height: u32,
}

impl ImageGeometry {
    /// Validates and creates geometry within the hard module bounds.
    ///
    /// # Errors
    ///
    /// Returns [`ProjectionError::ZeroGeometry`] for a zero axis and
    /// [`ProjectionError::GeometryTooLarge`] beyond the hard bounds.
    pub fn new(width: u32, height: u32) -> Result<Self, ProjectionError> {
        if width == 0 || height == 0 {
            return Err(ProjectionError::ZeroGeometry);
        }
        if width > MAX_IMAGE_DIMENSION || height > MAX_IMAGE_DIMENSION {
            return Err(ProjectionError::GeometryTooLarge);
        }
        let pixels = u64::from(width).saturating_mul(u64::from(height));
        if pixels > MAX_IMAGE_PIXELS {
            return Err(ProjectionError::GeometryTooLarge);
        }
        Ok(Self { width, height })
    }

    /// Width in pixels.
    #[must_use]
    pub const fn width(self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub const fn height(self) -> u32 {
        self.height
    }

    /// Total pixel count.
    #[must_use]
    pub fn pixels(self) -> u64 {
        u64::from(self.width).saturating_mul(u64::from(self.height))
    }

    /// Validates a rectangle against this geometry.
    ///
    /// # Errors
    ///
    /// Returns [`ProjectionError::ZeroRegion`] for a zero extent and
    /// [`ProjectionError::RegionOutOfBounds`] when the rectangle exceeds it.
    pub fn rect(
        self,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    ) -> Result<RegionRect, ProjectionError> {
        if width == 0 || height == 0 {
            return Err(ProjectionError::ZeroRegion);
        }
        let right = x
            .checked_add(width)
            .ok_or(ProjectionError::RegionOutOfBounds)?;
        let bottom = y
            .checked_add(height)
            .ok_or(ProjectionError::RegionOutOfBounds)?;
        if right > self.width || bottom > self.height {
            return Err(ProjectionError::RegionOutOfBounds);
        }
        Ok(RegionRect {
            x,
            y,
            width,
            height,
        })
    }
}

/// One rectangular accepted region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegionRect {
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

impl RegionRect {
    /// Right edge, exclusive.
    #[must_use]
    pub const fn right(self) -> u32 {
        self.x.saturating_add(self.width)
    }

    /// Bottom edge, exclusive.
    #[must_use]
    pub const fn bottom(self) -> u32 {
        self.y.saturating_add(self.height)
    }

    /// Area in pixels.
    #[must_use]
    pub fn area(self) -> u64 {
        u64::from(self.width).saturating_mul(u64::from(self.height))
    }
}

/// Application-supplied artifact availability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactState {
    /// Content is available for presentation.
    Available,
    /// Content expired at the backend; replacement is required.
    Expired,
    /// Content is missing; replacement is required.
    Missing,
}

impl ArtifactState {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Expired => "expired",
            Self::Missing => "missing",
        }
    }
}

/// Artifact metadata for one region.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionArtifact {
    /// Artifact identity supplied by the adapter.
    pub artifact_id: ArtifactId,
    /// Decoded byte count declared by the adapter.
    pub decoded_bytes: u64,
    /// Availability observed by the adapter.
    pub state: ArtifactState,
}

/// One accepted region update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionUpdate {
    /// Region identity.
    pub region_id: RegionId,
    /// Validated rectangle within the selected geometry.
    pub rect: RegionRect,
    /// Optional artifact metadata.
    pub artifact: Option<RegionArtifact>,
}

impl RegionUpdate {
    /// Whether the region currently has presentable content.
    #[must_use]
    pub fn painted(&self) -> bool {
        self.artifact
            .as_ref()
            .is_none_or(|artifact| artifact.state == ArtifactState::Available)
    }

    fn decoded_bytes(&self) -> u64 {
        self.artifact
            .as_ref()
            .map_or(0, |artifact| artifact.decoded_bytes)
    }
}

/// Connection observation supplied by the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    /// Event stream is connected.
    Connected,
    /// Observation channel is disconnected; work may still be running.
    Disconnected,
    /// A retention gap requires a fresh snapshot before more events apply.
    ResnapshotRequired,
}

impl ConnectionState {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::Disconnected => "disconnected",
            Self::ResnapshotRequired => "resnapshot-required",
        }
    }
}

/// Render workflow phase observed by the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderPhase {
    /// Queued or not yet started.
    Waiting,
    /// Backend work is running.
    Rendering,
    /// Backend work is retrying.
    Retrying,
    /// Cancellation was requested; execution is not yet proven stopped.
    Cancelling,
    /// The backend acknowledged cancellation without proving a stop.
    CancelAcknowledged,
    /// The backend confirmed execution stopped.
    CancelConfirmed,
    /// Work failed.
    Failed,
    /// Outcome is unknown or contradictory.
    Uncertain,
    /// Authoritative completion was observed.
    Completed,
}

impl RenderPhase {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Rendering => "rendering",
            Self::Retrying => "retrying",
            Self::Cancelling => "cancellation-requested",
            Self::CancelAcknowledged => "cancellation-acknowledged",
            Self::CancelConfirmed => "cancellation-confirmed",
            Self::Failed => "failed",
            Self::Uncertain => "uncertain",
            Self::Completed => "completed",
        }
    }

    /// Whether the phase is terminal for cancellation purposes.
    #[must_use]
    pub const fn is_cancellation_outcome(self) -> bool {
        matches!(self, Self::CancelConfirmed | Self::Failed | Self::Completed)
    }
}

/// Completion observation relative to coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionState {
    /// No authoritative completion and coverage is not full.
    AwaitingCompletion,
    /// Every pixel is accepted but no authoritative completion was observed.
    CoverageFullAwaitingCompletion,
    /// Authoritative completion arrived with full coverage.
    AuthoritativeComplete,
    /// Authoritative completion arrived with missing coverage.
    AuthoritativeCompleteWithMissingRegions {
        /// Pixels still missing.
        missing_pixels: u64,
    },
}

impl CompletionState {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AwaitingCompletion => "awaiting-completion",
            Self::CoverageFullAwaitingCompletion => "coverage-full-awaiting-completion",
            Self::AuthoritativeComplete => "authoritative-complete",
            Self::AuthoritativeCompleteWithMissingRegions { .. } => {
                "authoritative-complete-with-missing-regions"
            }
        }
    }
}

/// Aggregate artifact availability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactAvailability {
    /// All accepted regions have available content.
    Available,
    /// At least one region has missing or expired content.
    SomeUnavailable {
        /// Count of unavailable regions.
        count: u32,
    },
}

impl ArtifactAvailability {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::SomeUnavailable { .. } => "unavailable",
        }
    }
}

/// User intent the controlled view may emit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RenderIntentKind {
    /// Ask the application to request cancellation.
    Cancel,
    /// Ask the application to reconnect its observation channel.
    Reconnect,
    /// Ask the application to fetch a fresh snapshot and watermark.
    RequestResnapshot,
    /// Ask the application to export available artifacts.
    Export,
}

impl RenderIntentKind {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cancel => "cancel",
            Self::Reconnect => "reconnect",
            Self::RequestResnapshot => "request-resnapshot",
            Self::Export => "export",
        }
    }
}

/// Typed intent emitted by the view. The application resolves current identity,
/// policy and authorization before any effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderIntent {
    /// Requested intent kind.
    pub kind: RenderIntentKind,
    /// Opaque render identity at emission time.
    pub render_id: String,
    /// Render generation at emission time.
    pub generation: u64,
    /// Scene generation at emission time.
    pub scene_generation: u64,
}

/// Projection refusal or validation failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectionError {
    /// Identity was empty or whitespace only.
    EmptyIdentity,
    /// Identity exceeded [`MAX_IDENTIFIER_BYTES`].
    IdentityTooLong,
    /// Identity contained whitespace.
    IdentityWhitespace,
    /// One geometry axis was zero.
    ZeroGeometry,
    /// Geometry exceeded the hard dimension or pixel bound.
    GeometryTooLarge,
    /// Region had a zero extent.
    ZeroRegion,
    /// Region exceeded the selected geometry.
    RegionOutOfBounds,
    /// Limits were zero or exceeded a hard bound.
    InvalidLimits,
    /// Snapshot declared too many regions.
    TooManyRegions,
    /// Snapshot declared too many decoded bytes.
    DecodedBytesExceeded,
    /// Snapshot repeated one region identity with identical content.
    DuplicateRegion {
        /// Region identity.
        region_id: String,
    },
    /// Snapshot repeated one region identity with conflicting content.
    ConflictingRegion {
        /// Region identity.
        region_id: String,
    },
}

impl fmt::Display for ProjectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyIdentity => formatter.write_str("identity is empty"),
            Self::IdentityTooLong => formatter.write_str("identity is too long"),
            Self::IdentityWhitespace => formatter.write_str("identity contains whitespace"),
            Self::ZeroGeometry => formatter.write_str("image geometry has a zero axis"),
            Self::GeometryTooLarge => {
                formatter.write_str("image geometry exceeds the accepted bound")
            }
            Self::ZeroRegion => formatter.write_str("region has a zero extent"),
            Self::RegionOutOfBounds => formatter.write_str("region exceeds the image geometry"),
            Self::InvalidLimits => formatter.write_str("render limits exceed their hard bound"),
            Self::TooManyRegions => formatter.write_str("too many accepted regions"),
            Self::DecodedBytesExceeded => {
                formatter.write_str("decoded artifact bytes exceed the accepted bound")
            }
            Self::DuplicateRegion { region_id } => {
                write!(formatter, "duplicate region identity {region_id}")
            }
            Self::ConflictingRegion { region_id } => {
                write!(formatter, "conflicting region identity {region_id}")
            }
        }
    }
}

impl std::error::Error for ProjectionError {}

/// Bounded projection limits. Every field may be tightened by the application
/// but never raised beyond the module's hard ceiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderLimits {
    /// Maximum accepted regions.
    pub max_regions: usize,
    /// Maximum retained event summaries.
    pub max_retained_events: usize,
    /// Maximum dimension on either axis.
    pub max_image_dimension: u32,
    /// Maximum image area.
    pub max_image_pixels: u64,
    /// Maximum aggregate decoded bytes.
    pub max_decoded_bytes: u64,
    /// Maximum accepted updates in a sliding second.
    pub max_updates_per_second: u32,
}

impl Default for RenderLimits {
    fn default() -> Self {
        Self {
            max_regions: MAX_REGIONS,
            max_retained_events: MAX_RETAINED_EVENTS,
            max_image_dimension: MAX_IMAGE_DIMENSION,
            max_image_pixels: MAX_IMAGE_PIXELS,
            max_decoded_bytes: MAX_DECODED_BYTES,
            max_updates_per_second: MAX_UPDATES_PER_SECOND,
        }
    }
}

impl RenderLimits {
    /// Validates that every field is positive and within its hard ceiling.
    ///
    /// # Errors
    ///
    /// Returns [`ProjectionError::InvalidLimits`].
    pub fn validate(self) -> Result<(), ProjectionError> {
        let valid = self.max_regions > 0
            && self.max_regions <= MAX_REGIONS
            && self.max_retained_events > 0
            && self.max_retained_events <= MAX_RETAINED_EVENTS
            && self.max_image_dimension > 0
            && self.max_image_dimension <= MAX_IMAGE_DIMENSION
            && self.max_image_pixels > 0
            && self.max_image_pixels <= MAX_IMAGE_PIXELS
            && self.max_decoded_bytes <= MAX_DECODED_BYTES
            && self.max_updates_per_second > 0
            && self.max_updates_per_second <= MAX_UPDATES_PER_SECOND;
        if valid {
            Ok(())
        } else {
            Err(ProjectionError::InvalidLimits)
        }
    }

    fn allows_geometry(self, geometry: ImageGeometry) -> Result<(), ProjectionError> {
        if geometry.width() > self.max_image_dimension
            || geometry.height() > self.max_image_dimension
            || geometry.pixels() > self.max_image_pixels
        {
            return Err(ProjectionError::GeometryTooLarge);
        }
        Ok(())
    }
}

/// Application-fetched snapshot plus watermark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderSnapshot {
    /// Selected render identity.
    pub render_id: RenderId,
    /// Selected render generation.
    pub generation: RenderGeneration,
    /// Selected scene/configuration generation.
    pub scene_generation: SceneGeneration,
    /// Expected image geometry.
    pub geometry: ImageGeometry,
    /// Last admitted event sequence included in this snapshot.
    pub watermark: u64,
    /// Accepted regions included in this snapshot.
    pub regions: Vec<RegionUpdate>,
    /// Retained event summaries included in this snapshot, oldest first.
    pub events: Vec<EventSummary>,
    /// Count of event summaries already dropped by the application tail.
    pub dropped_events: usize,
    /// Phase observed when the snapshot was fetched.
    pub phase: RenderPhase,
    /// Whether authoritative completion was already observed.
    pub completion_observed: bool,
}

/// One admitted event payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderEventPayload {
    /// A region completed and its artifact metadata is available.
    RegionAccepted(RegionUpdate),
    /// The application supplied replacement artifact metadata.
    ArtifactRefreshed {
        /// Region whose artifact changed.
        region_id: RegionId,
        /// Replacement artifact metadata.
        artifact: RegionArtifact,
    },
    /// Observed workflow phase change.
    Phase(RenderPhase),
    /// Observed connection change.
    Connection(ConnectionState),
    /// Authoritative completion observed.
    Completion,
}

/// One admitted event carrying the selected render generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderEvent {
    /// Contiguous event sequence; the next event is `watermark + 1`.
    pub sequence: u64,
    /// Target render identity.
    pub render_id: RenderId,
    /// Target render generation.
    pub generation: RenderGeneration,
    /// Target scene generation.
    pub scene_generation: SceneGeneration,
    /// Application-observed event time in milliseconds.
    pub at_ms: u64,
    /// Event payload.
    pub payload: RenderEventPayload,
}

/// Result of folding one event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyOutcome {
    /// Event advanced the watermark and changed the projection.
    Applied,
    /// Event sequence was already included in the snapshot or a previous event.
    DuplicateEvent {
        /// Duplicate sequence.
        sequence: u64,
    },
    /// Event targeted another render.
    ForeignRender,
    /// Event targeted a superseded render or scene generation.
    StaleGeneration,
    /// Event sequence left a retention gap; a fresh snapshot is required.
    RetentionGap {
        /// Expected next sequence.
        expected: u64,
        /// Received sequence.
        received: u64,
    },
    /// A previous retention gap still blocks admission.
    ResnapshotRequired,
    /// Region identity repeated identically; coverage and buffers are unchanged.
    DuplicateRegion {
        /// Duplicate region identity.
        region_id: String,
    },
    /// Region identity repeated with conflicting content; refused.
    ConflictingRegion {
        /// Conflicting region identity.
        region_id: String,
    },
    /// Artifact refresh named an unknown region.
    UnknownRegion {
        /// Unknown region identity.
        region_id: String,
    },
    /// Content exceeded a declared bound and was refused.
    LimitExceeded(ProjectionError),
    /// Region geometry was invalid and was refused.
    InvalidRegion(ProjectionError),
    /// Event time moved backwards.
    TimestampRegression,
    /// Event rate exceeded the sliding-window bound.
    RateLimited,
}

/// One retained event summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSummary {
    /// Event sequence.
    pub sequence: u64,
    /// Observed event time.
    pub at_ms: u64,
    /// Bounded human-readable label.
    pub label: String,
}

/// One bounded notice for refusal or reconstruction facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectionNotice {
    /// A duplicate region identity was observed.
    DuplicateRegion {
        /// Region identity.
        region_id: String,
    },
    /// A conflicting region identity was refused.
    ConflictingRegion {
        /// Region identity.
        region_id: String,
    },
    /// An event left a sequence gap.
    RetentionGap {
        /// Expected sequence.
        expected: u64,
        /// Received sequence.
        received: u64,
    },
    /// A superseded generation was refused.
    StaleGeneration,
    /// A foreign render identity was refused.
    ForeignRender,
    /// The update rate was bounded.
    RateLimited,
    /// Event time moved backwards.
    TimestampRegression,
}

/// One region in the presentation projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionProjection {
    /// Region identity.
    pub id: String,
    /// Region rectangle.
    pub rect: RegionRect,
    /// Artifact metadata when supplied.
    pub artifact: Option<RegionArtifactProjection>,
    /// Whether the region currently contributes painted pixels.
    pub painted: bool,
}

/// One artifact in the presentation projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionArtifactProjection {
    /// Artifact identity.
    pub artifact_id: String,
    /// Declared decoded bytes.
    pub decoded_bytes: u64,
    /// Observed availability.
    pub state: ArtifactState,
}

/// Bounded presentation projection consumed by the controlled view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProgressProjection {
    /// Selected render identity.
    pub render_id: String,
    /// Selected render generation.
    pub generation: u64,
    /// Selected scene generation.
    pub scene_generation: u64,
    /// Expected image geometry.
    pub geometry: ImageGeometry,
    /// Accepted regions in identity order.
    pub regions: Vec<RegionProjection>,
    /// Painted union area in pixels.
    pub covered_pixels: u64,
    /// Total expected pixels.
    pub total_pixels: u64,
    /// Covered fraction in thousandths.
    pub coverage_permille: u32,
    /// Completion observation relative to coverage.
    pub completion: CompletionState,
    /// Observed workflow phase.
    pub phase: RenderPhase,
    /// Connection observation; retention gaps remain explicit.
    pub connection: ConnectionState,
    /// Aggregate artifact availability.
    pub artifact: ArtifactAvailability,
    /// Retained event summaries, oldest first.
    pub events: Vec<EventSummary>,
    /// Count of event summaries dropped from the retained tail.
    pub dropped_events: usize,
    /// Recent bounded notices.
    pub notices: Vec<ProjectionNotice>,
    /// Last admitted event sequence.
    pub watermark: u64,
    /// Intents the application currently permits.
    pub allowed_intents: Vec<RenderIntentKind>,
}

impl RenderProgressProjection {
    /// Builds a typed intent when the projection currently allows it.
    ///
    /// The view never sends the intent itself; the application adapter resolves
    /// identity, authorization and capability before any effect.
    #[must_use]
    pub fn intent(&self, kind: RenderIntentKind) -> Option<RenderIntent> {
        if !self.allowed_intents.contains(&kind) {
            return None;
        }
        Some(RenderIntent {
            kind,
            render_id: self.render_id.clone(),
            generation: self.generation,
            scene_generation: self.scene_generation,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StreamSyncState {
    Continuous(ConnectionState),
    RetentionGapLatched,
}

impl StreamSyncState {
    const fn is_resnapshot_latched(self) -> bool {
        matches!(self, Self::RetentionGapLatched)
    }

    const fn effective_connection(self) -> ConnectionState {
        match self {
            Self::Continuous(connection) => connection,
            Self::RetentionGapLatched => ConnectionState::ResnapshotRequired,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CompletionObservation {
    Pending,
    Authoritative,
}

impl CompletionObservation {
    const fn from_flag(observed: bool) -> Self {
        if observed {
            Self::Authoritative
        } else {
            Self::Pending
        }
    }

    const fn is_observed(self) -> bool {
        matches!(self, Self::Authoritative)
    }
}

/// Folded render state.
#[derive(Debug, Clone)]
pub struct RenderProgress {
    render_id: RenderId,
    generation: RenderGeneration,
    scene_generation: SceneGeneration,
    geometry: ImageGeometry,
    limits: RenderLimits,
    watermark: u64,
    regions: BTreeMap<RegionId, RegionUpdate>,
    phase: RenderPhase,
    stream_sync: StreamSyncState,
    completion: CompletionObservation,
    events: VecDeque<EventSummary>,
    dropped_events: usize,
    notices: VecDeque<ProjectionNotice>,
    last_update_ms: u64,
    recent_updates: VecDeque<u64>,
}

impl RenderProgress {
    /// Builds the projection from an application-fetched snapshot.
    ///
    /// # Errors
    ///
    /// Refuses invalid limits, oversized geometry, out-of-bounds regions,
    /// duplicate conflicting identities and exceeded aggregate bounds.
    pub fn from_snapshot(
        snapshot: RenderSnapshot,
        limits: RenderLimits,
    ) -> Result<Self, ProjectionError> {
        limits.validate()?;
        limits.allows_geometry(snapshot.geometry)?;
        let mut regions = BTreeMap::new();
        let mut decoded_bytes = 0_u64;
        for update in snapshot.regions {
            validate_region(&snapshot.geometry, &update)?;
            if regions.len() >= limits.max_regions && !regions.contains_key(&update.region_id) {
                return Err(ProjectionError::TooManyRegions);
            }
            decoded_bytes = decoded_bytes.saturating_add(update.decoded_bytes());
            if decoded_bytes > limits.max_decoded_bytes {
                return Err(ProjectionError::DecodedBytesExceeded);
            }
            if let Some(existing) = regions.get(&update.region_id) {
                if existing == &update {
                    continue;
                }
                return Err(ProjectionError::ConflictingRegion {
                    region_id: update.region_id.as_str().to_string(),
                });
            }
            regions.insert(update.region_id.clone(), update);
        }
        let mut progress = Self {
            render_id: snapshot.render_id,
            generation: snapshot.generation,
            scene_generation: snapshot.scene_generation,
            geometry: snapshot.geometry,
            limits,
            watermark: snapshot.watermark,
            regions,
            phase: snapshot.phase,
            stream_sync: StreamSyncState::Continuous(ConnectionState::Connected),
            completion: CompletionObservation::from_flag(snapshot.completion_observed),
            events: VecDeque::new(),
            dropped_events: 0,
            notices: VecDeque::new(),
            last_update_ms: 0,
            recent_updates: VecDeque::new(),
        };
        for summary in snapshot.events {
            progress.retain_event(summary);
        }
        progress.dropped_events = progress
            .dropped_events
            .saturating_add(snapshot.dropped_events);
        Ok(progress)
    }

    /// Applies one admitted event.
    ///
    /// Sequence, identity, generation and rate checks happen before any
    /// allocation. A content refusal still consumes the sequence so replay
    /// remains contiguous.
    pub fn apply(&mut self, event: RenderEvent) -> ApplyOutcome {
        if event.render_id != self.render_id {
            self.push_notice(ProjectionNotice::ForeignRender);
            return ApplyOutcome::ForeignRender;
        }
        if event.generation != self.generation || event.scene_generation != self.scene_generation {
            self.push_notice(ProjectionNotice::StaleGeneration);
            return ApplyOutcome::StaleGeneration;
        }
        if self.stream_sync.is_resnapshot_latched() {
            return ApplyOutcome::ResnapshotRequired;
        }
        if event.sequence <= self.watermark {
            return ApplyOutcome::DuplicateEvent {
                sequence: event.sequence,
            };
        }
        let expected = self.watermark.saturating_add(1);
        if event.sequence != expected {
            self.stream_sync = StreamSyncState::RetentionGapLatched;
            self.push_notice(ProjectionNotice::RetentionGap {
                expected,
                received: event.sequence,
            });
            return ApplyOutcome::RetentionGap {
                expected,
                received: event.sequence,
            };
        }
        if event.at_ms < self.last_update_ms {
            self.push_notice(ProjectionNotice::TimestampRegression);
            return ApplyOutcome::TimestampRegression;
        }
        while self
            .recent_updates
            .front()
            .is_some_and(|observed| event.at_ms.saturating_sub(*observed) >= 1_000)
        {
            self.recent_updates.pop_front();
        }
        if u64::try_from(self.recent_updates.len()).map_or(true, |count| {
            count >= u64::from(self.limits.max_updates_per_second)
        }) {
            self.push_notice(ProjectionNotice::RateLimited);
            return ApplyOutcome::RateLimited;
        }

        self.watermark = event.sequence;
        self.last_update_ms = event.at_ms;
        self.recent_updates.push_back(event.at_ms);
        let label = event_label(&event.payload);
        self.retain_event(EventSummary {
            sequence: event.sequence,
            at_ms: event.at_ms,
            label,
        });

        match event.payload {
            RenderEventPayload::RegionAccepted(update) => self.accept_region(update),
            RenderEventPayload::ArtifactRefreshed {
                region_id,
                artifact,
            } => self.refresh_artifact(region_id, artifact),
            RenderEventPayload::Phase(phase) => {
                self.phase = phase;
                ApplyOutcome::Applied
            }
            RenderEventPayload::Connection(connection) => {
                self.stream_sync = StreamSyncState::Continuous(connection);
                ApplyOutcome::Applied
            }
            RenderEventPayload::Completion => {
                self.completion = CompletionObservation::Authoritative;
                self.phase = RenderPhase::Completed;
                ApplyOutcome::Applied
            }
        }
    }

    /// Builds the bounded presentation projection.
    #[must_use]
    pub fn projection(&self) -> RenderProgressProjection {
        let mut regions = Vec::with_capacity(self.regions.len());
        let mut unavailable = 0_u32;
        let mut painted_rects = Vec::with_capacity(self.regions.len());
        for (id, update) in &self.regions {
            let painted = update.painted();
            if !painted {
                unavailable = unavailable.saturating_add(1);
            } else {
                painted_rects.push(update.rect);
            }
            regions.push(RegionProjection {
                id: id.as_str().to_string(),
                rect: update.rect,
                artifact: update
                    .artifact
                    .as_ref()
                    .map(|artifact| RegionArtifactProjection {
                        artifact_id: artifact.artifact_id.as_str().to_string(),
                        decoded_bytes: artifact.decoded_bytes,
                        state: artifact.state,
                    }),
                painted,
            });
        }
        let covered_pixels = union_area(&painted_rects);
        let total_pixels = self.geometry.pixels();
        let coverage_permille = if total_pixels == 0 {
            0
        } else {
            u32::try_from(covered_pixels.saturating_mul(1_000) / total_pixels).unwrap_or(1_000)
        };
        let missing_pixels = total_pixels.saturating_sub(covered_pixels);
        let completion_observed = self.completion.is_observed();
        let completion = match (completion_observed, covered_pixels == total_pixels) {
            (true, true) => CompletionState::AuthoritativeComplete,
            (true, false) => {
                CompletionState::AuthoritativeCompleteWithMissingRegions { missing_pixels }
            }
            (false, true) => CompletionState::CoverageFullAwaitingCompletion,
            (false, false) => CompletionState::AwaitingCompletion,
        };
        let connection = self.stream_sync.effective_connection();
        let artifact = if unavailable == 0 {
            ArtifactAvailability::Available
        } else {
            ArtifactAvailability::SomeUnavailable { count: unavailable }
        };
        let mut allowed_intents = Vec::new();
        match connection {
            ConnectionState::ResnapshotRequired => {
                allowed_intents.push(RenderIntentKind::RequestResnapshot)
            }
            ConnectionState::Disconnected => {
                allowed_intents.push(RenderIntentKind::Reconnect);
                allowed_intents.push(RenderIntentKind::RequestResnapshot);
            }
            ConnectionState::Connected => {}
        }
        if !matches!(
            self.phase,
            RenderPhase::Cancelling
                | RenderPhase::CancelAcknowledged
                | RenderPhase::CancelConfirmed
                | RenderPhase::Failed
                | RenderPhase::Completed
        ) {
            allowed_intents.push(RenderIntentKind::Cancel);
        }
        if covered_pixels > 0 || completion_observed {
            allowed_intents.push(RenderIntentKind::Export);
        }
        RenderProgressProjection {
            render_id: self.render_id.as_str().to_string(),
            generation: self.generation.get(),
            scene_generation: self.scene_generation.get(),
            geometry: self.geometry,
            regions,
            covered_pixels,
            total_pixels,
            coverage_permille,
            completion,
            phase: self.phase,
            connection,
            artifact,
            events: self.events.iter().cloned().collect(),
            dropped_events: self.dropped_events,
            notices: self.notices.iter().cloned().collect(),
            watermark: self.watermark,
            allowed_intents,
        }
    }

    /// Last admitted event sequence.
    #[must_use]
    pub const fn watermark(&self) -> u64 {
        self.watermark
    }

    /// Records an application-owned workflow observation outside the remote
    /// event sequence, such as observing that a requested cancellation is now
    /// pending or acknowledged.
    ///
    /// The caller remains responsible for the real backend state; this method
    /// never submits, cancels or verifies backend work.
    pub fn observe_phase(&mut self, phase: RenderPhase) {
        self.phase = phase;
    }

    /// Exports the current bounded state as a snapshot for reconnect fixtures.
    ///
    /// This is a pure projection export, not a persistence or fetch operation.
    #[must_use]
    pub fn snapshot(&self) -> RenderSnapshot {
        RenderSnapshot {
            render_id: self.render_id.clone(),
            generation: self.generation,
            scene_generation: self.scene_generation,
            geometry: self.geometry,
            watermark: self.watermark,
            regions: self.regions.values().cloned().collect(),
            events: self.events.iter().cloned().collect(),
            dropped_events: self.dropped_events,
            phase: self.phase,
            completion_observed: self.completion.is_observed(),
        }
    }

    fn accept_region(&mut self, update: RegionUpdate) -> ApplyOutcome {
        if let Err(error) = validate_region(&self.geometry, &update) {
            return ApplyOutcome::InvalidRegion(error);
        }
        if let Some(existing) = self.regions.get(&update.region_id) {
            return if existing == &update {
                self.push_notice(ProjectionNotice::DuplicateRegion {
                    region_id: update.region_id.as_str().to_string(),
                });
                ApplyOutcome::DuplicateRegion {
                    region_id: update.region_id.as_str().to_string(),
                }
            } else {
                self.push_notice(ProjectionNotice::ConflictingRegion {
                    region_id: update.region_id.as_str().to_string(),
                });
                ApplyOutcome::ConflictingRegion {
                    region_id: update.region_id.as_str().to_string(),
                }
            };
        }
        if self.regions.len() >= self.limits.max_regions {
            return ApplyOutcome::LimitExceeded(ProjectionError::TooManyRegions);
        }
        let decoded_bytes = self
            .regions
            .values()
            .map(RegionUpdate::decoded_bytes)
            .sum::<u64>()
            .saturating_add(update.decoded_bytes());
        if decoded_bytes > self.limits.max_decoded_bytes {
            return ApplyOutcome::LimitExceeded(ProjectionError::DecodedBytesExceeded);
        }
        self.regions.insert(update.region_id.clone(), update);
        ApplyOutcome::Applied
    }

    fn refresh_artifact(&mut self, region_id: RegionId, artifact: RegionArtifact) -> ApplyOutcome {
        let Some(previous_bytes) = self
            .regions
            .get(&region_id)
            .map(RegionUpdate::decoded_bytes)
        else {
            return ApplyOutcome::UnknownRegion {
                region_id: region_id.as_str().to_string(),
            };
        };
        let other_bytes = self
            .regions
            .values()
            .map(RegionUpdate::decoded_bytes)
            .sum::<u64>();
        let total = other_bytes
            .saturating_sub(previous_bytes)
            .saturating_add(artifact.decoded_bytes);
        if total > self.limits.max_decoded_bytes {
            return ApplyOutcome::LimitExceeded(ProjectionError::DecodedBytesExceeded);
        }
        if let Some(existing) = self.regions.get_mut(&region_id) {
            existing.artifact = Some(artifact);
        }
        ApplyOutcome::Applied
    }

    fn retain_event(&mut self, summary: EventSummary) {
        if self.events.len() >= self.limits.max_retained_events {
            self.events.pop_front();
            self.dropped_events = self.dropped_events.saturating_add(1);
        }
        self.events.push_back(summary);
    }

    fn push_notice(&mut self, notice: ProjectionNotice) {
        if self.notices.len() >= MAX_NOTICES {
            self.notices.pop_front();
        }
        self.notices.push_back(notice);
    }
}

fn validate_region(geometry: &ImageGeometry, update: &RegionUpdate) -> Result<(), ProjectionError> {
    let allowed = geometry.rect(
        update.rect.x,
        update.rect.y,
        update.rect.width,
        update.rect.height,
    )?;
    if allowed == update.rect {
        Ok(())
    } else {
        Err(ProjectionError::RegionOutOfBounds)
    }
}

fn event_label(payload: &RenderEventPayload) -> String {
    match payload {
        RenderEventPayload::RegionAccepted(update) => {
            format!("region-accepted:{}", update.region_id.as_str())
        }
        RenderEventPayload::ArtifactRefreshed {
            region_id,
            artifact,
        } => {
            format!("artifact-{}:{}", artifact.state.label(), region_id.as_str())
        }
        RenderEventPayload::Phase(phase) => format!("phase:{}", phase.label()),
        RenderEventPayload::Connection(connection) => format!("connection:{}", connection.label()),
        RenderEventPayload::Completion => "completion".to_string(),
    }
}

fn union_area(rects: &[RegionRect]) -> u64 {
    if rects.is_empty() {
        return 0;
    }
    let mut xs = Vec::with_capacity(rects.len().saturating_mul(2));
    for rect in rects {
        xs.push(rect.x);
        xs.push(rect.right());
    }
    xs.sort_unstable();
    xs.dedup();
    let mut total = 0_u64;
    for pair in xs.windows(2) {
        let [left, right] = [pair[0], pair[1]];
        if left == right {
            continue;
        }
        let mut intervals = rects
            .iter()
            .filter(|rect| rect.x < right && rect.right() > left)
            .map(|rect| (rect.y, rect.bottom()))
            .collect::<Vec<_>>();
        if intervals.is_empty() {
            continue;
        }
        intervals.sort_unstable();
        let mut covered = 0_u64;
        let mut start = intervals[0].0;
        let mut end = intervals[0].1;
        for &(next_start, next_end) in &intervals[1..] {
            if next_start > end {
                covered = covered.saturating_add(u64::from(end.saturating_sub(start)));
                start = next_start;
                end = next_end;
            } else if next_end > end {
                end = next_end;
            }
        }
        covered = covered.saturating_add(u64::from(end.saturating_sub(start)));
        total = total.saturating_add(u64::from(right.saturating_sub(left)).saturating_mul(covered));
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: &str) -> OpaqueId {
        OpaqueId::try_new(value).expect("valid identity")
    }

    fn geometry() -> ImageGeometry {
        ImageGeometry::new(100, 100).expect("valid geometry")
    }

    fn region(name: &str, x: u32, y: u32, width: u32, height: u32) -> RegionUpdate {
        RegionUpdate {
            region_id: id(name),
            rect: geometry().rect(x, y, width, height).expect("valid region"),
            artifact: Some(RegionArtifact {
                artifact_id: id("artifact-a"),
                decoded_bytes: 1_000,
                state: ArtifactState::Available,
            }),
        }
    }

    fn snapshot(regions: Vec<RegionUpdate>, watermark: u64) -> RenderSnapshot {
        RenderSnapshot {
            render_id: id("render-1"),
            generation: RenderGeneration::from_wire(2).expect("generation"),
            scene_generation: SceneGeneration::from_wire(3).expect("scene"),
            geometry: geometry(),
            watermark,
            regions,
            events: Vec::new(),
            dropped_events: 0,
            phase: RenderPhase::Rendering,
            completion_observed: false,
        }
    }

    fn event(sequence: u64, payload: RenderEventPayload) -> RenderEvent {
        RenderEvent {
            sequence,
            render_id: id("render-1"),
            generation: RenderGeneration::from_wire(2).expect("generation"),
            scene_generation: SceneGeneration::from_wire(3).expect("scene"),
            at_ms: sequence * 10,
            payload,
        }
    }

    #[test]
    fn duplicate_delivery_does_not_change_coverage_or_allocate_a_region() {
        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        let update = region("r1", 0, 0, 10, 10);

        assert_eq!(
            progress.apply(event(1, RenderEventPayload::RegionAccepted(update.clone()))),
            ApplyOutcome::Applied
        );
        let before = progress.projection();
        assert_eq!(
            progress.apply(event(2, RenderEventPayload::RegionAccepted(update))),
            ApplyOutcome::DuplicateRegion {
                region_id: "r1".to_string()
            }
        );
        let after = progress.projection();

        assert_eq!(before.regions.len(), after.regions.len());
        assert_eq!(before.covered_pixels, after.covered_pixels);
        assert_eq!(after.watermark, 2);
        assert_eq!(
            after.notices,
            vec![ProjectionNotice::DuplicateRegion {
                region_id: "r1".to_string()
            }]
        );
    }

    #[test]
    fn out_of_order_region_arrivals_paint_the_expected_union() {
        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        // Right half arrives first, then top-left, then bottom-left.
        for (sequence, update) in [
            (1, region("right", 50, 0, 50, 100)),
            (2, region("top-left", 0, 0, 50, 50)),
            (3, region("bottom-left", 0, 50, 50, 50)),
        ] {
            assert_eq!(
                progress.apply(event(sequence, RenderEventPayload::RegionAccepted(update))),
                ApplyOutcome::Applied
            );
        }
        let projection = progress.projection();

        assert_eq!(projection.covered_pixels, 10_000);
        assert_eq!(projection.coverage_permille, 1_000);
        assert_eq!(
            projection.completion,
            CompletionState::CoverageFullAwaitingCompletion
        );
        assert_eq!(projection.regions.len(), 3);
    }

    #[test]
    fn overlapping_regions_do_not_double_count_coverage() {
        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        progress.apply(event(
            1,
            RenderEventPayload::RegionAccepted(region("a", 0, 0, 60, 60)),
        ));
        progress.apply(event(
            2,
            RenderEventPayload::RegionAccepted(region("b", 40, 40, 60, 60)),
        ));
        let projection = progress.projection();

        assert_eq!(projection.covered_pixels, 3_600 + 3_600 - 400);
    }

    #[test]
    fn stale_render_and_scene_generations_are_refused() {
        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        let mut stale = event(
            1,
            RenderEventPayload::RegionAccepted(region("late", 0, 0, 10, 10)),
        );
        stale.scene_generation = SceneGeneration::from_wire(2).expect("generation");
        assert_eq!(progress.apply(stale), ApplyOutcome::StaleGeneration);
        assert!(progress.projection().regions.is_empty());

        let mut old = event(1, RenderEventPayload::Completion);
        old.generation = RenderGeneration::from_wire(1).expect("generation");
        assert_eq!(progress.apply(old), ApplyOutcome::StaleGeneration);
        let projection = progress.projection();
        assert_eq!(projection.completion, CompletionState::AwaitingCompletion);
        assert!(
            projection
                .notices
                .contains(&ProjectionNotice::StaleGeneration)
        );
    }

    #[test]
    fn snapshot_plus_watermark_replay_matches_uninterrupted_history() {
        let updates = vec![
            region("a", 0, 0, 40, 40),
            region("b", 40, 0, 60, 30),
            region("c", 0, 40, 30, 60),
        ];
        let mut uninterrupted =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        for (sequence, update) in updates.iter().enumerate() {
            uninterrupted.apply(event(
                u64::try_from(sequence).expect("sequence") + 1,
                RenderEventPayload::RegionAccepted(update.clone()),
            ));
        }
        let events = uninterrupted.projection().events;
        let hydrated = RenderProgress::from_snapshot(
            RenderSnapshot {
                events,
                ..snapshot(updates, 3)
            },
            RenderLimits::default(),
        )
        .expect("snapshot");

        assert_eq!(hydrated.projection(), uninterrupted.projection());
    }

    #[test]
    fn a_retention_gap_requires_a_snapshot_and_blocks_contiguous_events() {
        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        assert_eq!(
            progress.apply(event(
                3,
                RenderEventPayload::RegionAccepted(region("c", 0, 0, 10, 10))
            )),
            ApplyOutcome::RetentionGap {
                expected: 1,
                received: 3
            }
        );
        let projection = progress.projection();
        assert_eq!(projection.connection, ConnectionState::ResnapshotRequired);
        assert_eq!(
            projection.allowed_intents,
            vec![
                RenderIntentKind::RequestResnapshot,
                RenderIntentKind::Cancel
            ]
        );

        assert_eq!(
            progress.apply(event(
                4,
                RenderEventPayload::RegionAccepted(region("d", 10, 10, 10, 10))
            )),
            ApplyOutcome::ResnapshotRequired
        );
    }

    #[test]
    fn full_coverage_without_completion_stays_distinct() {
        let progress = RenderProgress::from_snapshot(
            snapshot(vec![region("all", 0, 0, 100, 100)], 1),
            RenderLimits::default(),
        )
        .expect("snapshot");
        assert_eq!(
            progress.projection().completion,
            CompletionState::CoverageFullAwaitingCompletion
        );

        let completed = RenderProgress::from_snapshot(
            RenderSnapshot {
                completion_observed: true,
                ..snapshot(vec![region("all", 0, 0, 100, 100)], 1)
            },
            RenderLimits::default(),
        )
        .expect("snapshot");
        assert_eq!(
            completed.projection().completion,
            CompletionState::AuthoritativeComplete
        );
    }

    #[test]
    fn completion_with_missing_regions_stays_distinct() {
        let progress = RenderProgress::from_snapshot(
            RenderSnapshot {
                completion_observed: true,
                ..snapshot(vec![region("left", 0, 0, 50, 100)], 1)
            },
            RenderLimits::default(),
        )
        .expect("snapshot");
        let projection = progress.projection();

        assert_eq!(
            projection.completion,
            CompletionState::AuthoritativeCompleteWithMissingRegions {
                missing_pixels: 5_000
            }
        );
        assert_eq!(projection.phase, RenderPhase::Rendering);
    }

    #[test]
    fn a_completed_render_no_longer_offers_cancellation() {
        let progress = RenderProgress::from_snapshot(
            RenderSnapshot {
                phase: RenderPhase::Completed,
                completion_observed: true,
                ..snapshot(vec![region("all", 0, 0, 100, 100)], 1)
            },
            RenderLimits::default(),
        )
        .expect("snapshot");
        let projection = progress.projection();

        assert_eq!(
            projection.completion,
            CompletionState::AuthoritativeComplete
        );
        assert_eq!(projection.allowed_intents, vec![RenderIntentKind::Export]);
        assert!(projection.intent(RenderIntentKind::Cancel).is_none());
    }

    #[test]
    fn cancellation_states_remain_distinct() {
        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        let phases = [
            RenderPhase::Cancelling,
            RenderPhase::CancelAcknowledged,
            RenderPhase::CancelConfirmed,
            RenderPhase::Failed,
            RenderPhase::Uncertain,
        ];
        for (sequence, phase) in phases.into_iter().enumerate() {
            assert_eq!(
                progress.apply(event(
                    u64::try_from(sequence).expect("sequence") + 1,
                    RenderEventPayload::Phase(phase)
                )),
                ApplyOutcome::Applied
            );
            assert_eq!(progress.projection().phase, phase);
        }
    }

    #[test]
    fn acknowledged_cancellation_removes_the_cancel_intent() {
        let mut progress = RenderProgress::from_snapshot(
            snapshot(vec![region("a", 0, 0, 10, 10)], 1),
            RenderLimits::default(),
        )
        .expect("snapshot");
        assert!(
            progress
                .projection()
                .allowed_intents
                .contains(&RenderIntentKind::Cancel)
        );

        progress.observe_phase(RenderPhase::CancelAcknowledged);
        let acknowledged = progress.projection();
        assert_eq!(acknowledged.phase, RenderPhase::CancelAcknowledged);
        assert!(
            !acknowledged
                .allowed_intents
                .contains(&RenderIntentKind::Cancel)
        );
        assert!(
            acknowledged
                .allowed_intents
                .contains(&RenderIntentKind::Export)
        );

        progress.observe_phase(RenderPhase::Uncertain);
        assert!(
            progress
                .projection()
                .allowed_intents
                .contains(&RenderIntentKind::Cancel)
        );
    }

    #[test]
    fn expired_artifact_is_unavailable_until_replaced() {
        let mut update = region("a", 0, 0, 10, 10);
        update.artifact = Some(RegionArtifact {
            artifact_id: id("artifact-a"),
            decoded_bytes: 1_000,
            state: ArtifactState::Expired,
        });
        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![update], 1), RenderLimits::default())
                .expect("snapshot");
        let projection = progress.projection();
        assert_eq!(projection.covered_pixels, 0);
        assert_eq!(
            projection.artifact,
            ArtifactAvailability::SomeUnavailable { count: 1 }
        );

        assert_eq!(
            progress.apply(event(
                2,
                RenderEventPayload::ArtifactRefreshed {
                    region_id: id("a"),
                    artifact: RegionArtifact {
                        artifact_id: id("artifact-b"),
                        decoded_bytes: 1_000,
                        state: ArtifactState::Available,
                    },
                }
            )),
            ApplyOutcome::Applied
        );
        let refreshed = progress.projection();
        assert_eq!(refreshed.covered_pixels, 100);
        assert_eq!(refreshed.artifact, ArtifactAvailability::Available);
    }

    #[test]
    fn oversized_geometry_and_invalid_regions_are_refused() {
        assert_eq!(
            ImageGeometry::new(0, 10),
            Err(ProjectionError::ZeroGeometry)
        );
        assert_eq!(
            ImageGeometry::new(MAX_IMAGE_DIMENSION + 1, 10),
            Err(ProjectionError::GeometryTooLarge)
        );
        assert_eq!(
            geometry().rect(90, 0, 20, 10),
            Err(ProjectionError::RegionOutOfBounds)
        );
        assert_eq!(
            geometry().rect(0, 0, 0, 10),
            Err(ProjectionError::ZeroRegion)
        );

        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        let mut bad = region("bad", 0, 0, 10, 10);
        bad.rect = RegionRect {
            x: 95,
            y: 0,
            width: 10,
            height: 10,
        };
        assert!(matches!(
            progress.apply(event(1, RenderEventPayload::RegionAccepted(bad))),
            ApplyOutcome::InvalidRegion(ProjectionError::RegionOutOfBounds)
        ));
    }

    #[test]
    fn conflicting_duplicate_regions_are_refused() {
        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        progress.apply(event(
            1,
            RenderEventPayload::RegionAccepted(region("a", 0, 0, 10, 10)),
        ));
        assert_eq!(
            progress.apply(event(
                2,
                RenderEventPayload::RegionAccepted(region("a", 20, 20, 10, 10))
            )),
            ApplyOutcome::ConflictingRegion {
                region_id: "a".to_string()
            }
        );
        assert_eq!(progress.projection().covered_pixels, 100);
    }

    #[test]
    fn excessive_update_rates_and_regressing_timestamps_are_refused() {
        let limits = RenderLimits {
            max_updates_per_second: 2,
            ..RenderLimits::default()
        };
        let mut progress =
            RenderProgress::from_snapshot(snapshot(vec![], 0), limits).expect("snapshot");
        progress.apply(event(1, RenderEventPayload::Phase(RenderPhase::Rendering)));
        progress.apply(event(2, RenderEventPayload::Phase(RenderPhase::Retrying)));
        assert_eq!(
            progress.apply(event(3, RenderEventPayload::Phase(RenderPhase::Waiting))),
            ApplyOutcome::RateLimited
        );
        assert_eq!(progress.projection().watermark, 2);

        let mut regressing =
            RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
                .expect("snapshot");
        let mut first = event(1, RenderEventPayload::Phase(RenderPhase::Rendering));
        first.at_ms = 100;
        regressing.apply(first);
        let mut older = event(2, RenderEventPayload::Phase(RenderPhase::Retrying));
        older.at_ms = 50;
        assert_eq!(regressing.apply(older), ApplyOutcome::TimestampRegression);
    }

    #[test]
    fn snapshot_bounds_are_enforced_before_storage() {
        assert!(ImageGeometry::new(MAX_IMAGE_DIMENSION, MAX_IMAGE_DIMENSION).is_ok());
        let duplicate = vec![region("a", 0, 0, 10, 10), region("a", 0, 0, 10, 10)];
        let collapsed =
            RenderProgress::from_snapshot(snapshot(duplicate, 0), RenderLimits::default())
                .expect("collapsed");
        assert_eq!(collapsed.projection().regions.len(), 1);
        let conflict = vec![region("a", 0, 0, 10, 10), region("a", 10, 10, 10, 10)];
        assert!(matches!(
            RenderProgress::from_snapshot(snapshot(conflict, 0), RenderLimits::default()),
            Err(ProjectionError::ConflictingRegion { .. })
        ));
    }

    #[test]
    fn an_unavailable_artifact_can_be_exported_only_after_a_painted_region() {
        let progress = RenderProgress::from_snapshot(snapshot(vec![], 0), RenderLimits::default())
            .expect("snapshot");
        let projection = progress.projection();
        assert!(
            !projection
                .allowed_intents
                .contains(&RenderIntentKind::Export)
        );
        assert!(projection.intent(RenderIntentKind::Cancel).is_some());
        assert!(projection.intent(RenderIntentKind::Reconnect).is_none());
    }
}
