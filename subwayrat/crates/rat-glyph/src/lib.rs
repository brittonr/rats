//! Checked application-side writer for Rio's Glyph Protocol.
//!
//! This crate only admits and prepares complete APC frames. It does not read
//! process state, acquire a terminal, parse OpenType data, or claim that a
//! terminal rendered an emitted glyph.

#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use std::fmt;
use std::io::{self, Write};

const APC_START: &[u8] = b"\x1b_";
const APC_END: &[u8] = b"\x1b\\";
const IDENTIFIER: &str = "25a1";
const HARD_MAX_PAYLOAD_BYTES: u64 = 65_536;
const HARD_MAX_GLYPHS_PER_REGISTRATION: u16 = 1_024;
const HARD_MAX_SLOT: u32 = 0x10_ff_fd;
const HARD_MAX_REGISTERED_GLYPHS: u16 = 1_024;
const HARD_MAX_PREPARED_BYTES: u64 = 134_217_728;
const HARD_MAX_FALLBACK_BYTES: u64 = 4_096;
const DEFAULT_UPM: u32 = 1_000;

/// The payload encodings named by Glyph Protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GlyphEncoding {
    /// Monochrome OpenType `glyf` simple-glyph payload.
    Glyf,
    /// Layered flat-colour OpenType `COLR` v0 payload.
    ColrV0,
    /// OpenType `COLR` v1 paint-graph payload.
    ColrV1,
}

impl GlyphEncoding {
    /// Returns the protocol spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Glyf => "glyf",
            Self::ColrV0 => "colrv0",
            Self::ColrV1 => "colrv1",
        }
    }
}

/// Public construction input for a checked limit profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphProtocolLimitInput {
    /// Maximum decoded payload bytes admitted for one registration.
    pub max_payload_bytes: u64,
    /// Maximum logical glyph records represented by one registration.
    pub max_glyphs_per_registration: u16,
    /// Largest Unicode scalar slot accepted by the profile.
    pub max_slot: u32,
    /// Maximum simultaneous registration capacity tracked by the application.
    pub max_registered_glyphs: u16,
    /// Maximum complete APC frame size.
    pub max_prepared_bytes: u64,
}

/// Stable classes used by bounded limit diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphLimitClass {
    /// Payload byte budget.
    PayloadBytes,
    /// Per-registration glyph budget.
    GlyphsPerRegistration,
    /// Slot range budget.
    SlotRange,
    /// Registration capacity budget.
    RegisteredGlyphs,
    /// Complete prepared frame budget.
    PreparedBytes,
    /// Caller-paired fallback text budget.
    FallbackBytes,
}

/// Stable, content-free admission failure classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphErrorCode {
    /// The limit profile is zero, inconsistent, or above a hard maximum.
    InvalidLimits,
    /// A request is structurally invalid.
    InvalidRequest,
    /// A registration contains no payload bytes.
    EmptyPayload,
    /// A payload or fallback exceeds its finite budget.
    OversizedInput,
    /// A registration slot is outside Unicode Private Use Areas.
    NonPrivateUseSlot,
    /// The requested payload encoding is not admitted by the profile.
    UnsupportedEncoding,
    /// The caller's registration capacity is exhausted.
    OverCapacity,
    /// A registration has no text fallback.
    EmptyFallback,
    /// A query or clear codepoint is not a Unicode scalar value.
    InvalidCodepoint,
    /// Complete frame arithmetic or output exceeds the profile.
    PreparationBudgetExceeded,
    /// The supplied writer returned an error or made no progress.
    WriterFailed,
    /// The application has no writer for this capability.
    WriterUnsupported,
    /// The application denied writer use.
    WriterDenied,
}

/// A bounded content-free diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphError {
    code: GlyphErrorCode,
    limit: Option<GlyphLimitClass>,
    observed: Option<u64>,
    allowed: Option<u64>,
}

impl GlyphError {
    /// Returns the stable failure class.
    #[must_use]
    pub const fn code(self) -> GlyphErrorCode {
        self.code
    }

    /// Returns the affected finite budget, when applicable.
    #[must_use]
    pub const fn limit(self) -> Option<GlyphLimitClass> {
        self.limit
    }

    /// Returns the bounded observed measurement, when applicable.
    #[must_use]
    pub const fn observed(self) -> Option<u64> {
        self.observed
    }

    /// Returns the bounded allowed measurement, when applicable.
    #[must_use]
    pub const fn allowed(self) -> Option<u64> {
        self.allowed
    }

    const fn plain(code: GlyphErrorCode) -> Self {
        Self {
            code,
            limit: None,
            observed: None,
            allowed: None,
        }
    }

    const fn measured(
        code: GlyphErrorCode,
        limit: GlyphLimitClass,
        observed: u64,
        allowed: u64,
    ) -> Self {
        Self {
            code,
            limit: Some(limit),
            observed: Some(observed),
            allowed: Some(allowed),
        }
    }
}

/// A validated finite Glyph Protocol budget profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphProtocolLimits {
    values: GlyphProtocolLimitInput,
}

impl GlyphProtocolLimits {
    /// Constructs a profile after checking all bounds and relationships.
    pub fn try_new(values: GlyphProtocolLimitInput) -> Result<Self, GlyphError> {
        if values.max_payload_bytes == 0
            || values.max_payload_bytes > HARD_MAX_PAYLOAD_BYTES
            || values.max_glyphs_per_registration == 0
            || values.max_glyphs_per_registration > HARD_MAX_GLYPHS_PER_REGISTRATION
            || values.max_slot == 0
            || values.max_slot > HARD_MAX_SLOT
            || values.max_registered_glyphs == 0
            || values.max_registered_glyphs > HARD_MAX_REGISTERED_GLYPHS
            || values.max_prepared_bytes == 0
            || values.max_prepared_bytes > HARD_MAX_PREPARED_BYTES
        {
            return Err(GlyphError::plain(GlyphErrorCode::InvalidLimits));
        }
        let encoded = encoded_payload_bytes(values.max_payload_bytes)
            .ok_or_else(|| GlyphError::plain(GlyphErrorCode::InvalidLimits))?;
        let minimum_frame = encoded
            .checked_add(128)
            .ok_or_else(|| GlyphError::plain(GlyphErrorCode::InvalidLimits))?;
        if minimum_frame > values.max_prepared_bytes {
            return Err(GlyphError::plain(GlyphErrorCode::InvalidLimits));
        }
        Ok(Self { values })
    }

    /// Returns a conservative profile suitable for ordinary icon frames.
    #[must_use]
    pub const fn conservative() -> Self {
        Self {
            values: GlyphProtocolLimitInput {
                max_payload_bytes: 8_192,
                max_glyphs_per_registration: 64,
                max_slot: HARD_MAX_SLOT,
                max_registered_glyphs: 256,
                max_prepared_bytes: 65_536,
            },
        }
    }

    /// Returns the validated public values.
    #[must_use]
    pub const fn values(self) -> GlyphProtocolLimitInput {
        self.values
    }

    fn admits_encoding(self, _encoding: GlyphEncoding) -> bool {
        true
    }
}

impl Default for GlyphProtocolLimits {
    fn default() -> Self {
        Self::conservative()
    }
}

/// A caller-owned registration request.
#[derive(Debug, Clone, Copy)]
pub struct CheckedGlyphRegistrationRequest<'a> {
    /// Unicode Private Use Area slot to populate.
    pub slot: u32,
    /// Declared opaque payload encoding.
    pub encoding: GlyphEncoding,
    /// Borrowed encoded glyph bytes; the request never takes ownership.
    pub payload: &'a [u8],
    /// Text the caller will render if registration cannot be used.
    pub fallback: &'a str,
}

impl<'a> CheckedGlyphRegistrationRequest<'a> {
    /// Creates a registration request without copying caller data.
    #[must_use]
    pub const fn new(
        slot: u32,
        encoding: GlyphEncoding,
        payload: &'a [u8],
        fallback: &'a str,
    ) -> Self {
        Self {
            slot,
            encoding,
            payload,
            fallback,
        }
    }
}

/// A checked query request. Queries may address any Unicode scalar value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphQueryRequest {
    /// Codepoint to query.
    pub codepoint: u32,
}

/// A checked clear request. `None` clears the session glossary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphClearRequest {
    /// Optional Private Use Area slot; `None` means all slots.
    pub slot: Option<u32>,
}

/// Complete prepared bytes for one protocol verb.
#[derive(Clone, PartialEq, Eq)]
pub struct PreparedGlyphFrames {
    verb: GlyphVerb,
    slot: Option<u32>,
    encoding: Option<GlyphEncoding>,
    fallback: Option<String>,
    byte_count: u64,
    bytes: Vec<u8>,
}

impl fmt::Debug for PreparedGlyphFrames {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PreparedGlyphFrames")
            .field("verb", &self.verb)
            .field("slot", &self.slot)
            .field("encoding", &self.encoding)
            .field("prepared_bytes", &self.byte_count)
            .finish()
    }
}

impl PreparedGlyphFrames {
    /// Returns the prepared verb.
    #[must_use]
    pub const fn verb(&self) -> GlyphVerb {
        self.verb
    }

    /// Returns the registration slot, when this frame has one.
    #[must_use]
    pub const fn slot(&self) -> Option<u32> {
        self.slot
    }

    /// Returns the declared registration encoding, when this frame has one.
    #[must_use]
    pub const fn encoding(&self) -> Option<GlyphEncoding> {
        self.encoding
    }

    /// Returns the caller-paired fallback, when this is a registration frame.
    #[must_use]
    pub fn fallback(&self) -> Option<&str> {
        self.fallback.as_deref()
    }

    /// Returns the exact number of bytes that will be offered to the writer.
    #[must_use]
    pub const fn prepared_bytes(&self) -> u64 {
        self.byte_count
    }

    /// Returns the complete APC frame for testing or a caller-owned transport.
    ///
    /// The slice is immutable and no terminal is acquired by this method.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Protocol verb represented by a prepared frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphVerb {
    /// Support negotiation.
    Support,
    /// Codepoint query.
    Query,
    /// Glyph registration.
    Register,
    /// Slot or glossary clear.
    Clear,
}

/// Prepares the support-negotiation frame.
pub fn prepare_glyph_support(
    limits: &GlyphProtocolLimits,
) -> Result<PreparedGlyphFrames, GlyphError> {
    prepare_frame(limits, GlyphVerb::Support, None, None, None, b"s")
}

/// Prepares a query frame for any valid Unicode scalar value.
pub fn prepare_glyph_query(
    request: GlyphQueryRequest,
    limits: &GlyphProtocolLimits,
) -> Result<PreparedGlyphFrames, GlyphError> {
    if request.codepoint > 0x10_ffff || (0xd800..=0xdfff).contains(&request.codepoint) {
        return Err(GlyphError::plain(GlyphErrorCode::InvalidCodepoint));
    }
    let body = format!("q;cp={:x}", request.codepoint);
    prepare_frame(
        limits,
        GlyphVerb::Query,
        Some(request.codepoint),
        None,
        None,
        body.as_bytes(),
    )
}

/// Prepares a clear frame for one PUA slot or the whole glossary.
pub fn prepare_glyph_clear(
    request: GlyphClearRequest,
    limits: &GlyphProtocolLimits,
) -> Result<PreparedGlyphFrames, GlyphError> {
    if let Some(slot) = request.slot {
        validate_slot(slot, *limits)?;
    }
    let body = request
        .slot
        .map_or_else(|| "c".to_string(), |slot| format!("c;cp={slot:x}"));
    prepare_frame(
        limits,
        GlyphVerb::Clear,
        request.slot,
        None,
        None,
        body.as_bytes(),
    )
}

/// Admits and fully prepares a registration frame before any external write.
pub fn prepare_glyph_registration(
    request: CheckedGlyphRegistrationRequest<'_>,
    limits: &GlyphProtocolLimits,
) -> Result<PreparedGlyphFrames, GlyphError> {
    validate_slot(request.slot, *limits)?;
    if request.payload.is_empty() {
        return Err(GlyphError::plain(GlyphErrorCode::EmptyPayload));
    }
    let payload_bytes = u64::try_from(request.payload.len())
        .map_err(|_| GlyphError::plain(GlyphErrorCode::OversizedInput))?;
    if payload_bytes > limits.values.max_payload_bytes {
        return Err(GlyphError::measured(
            GlyphErrorCode::OversizedInput,
            GlyphLimitClass::PayloadBytes,
            payload_bytes,
            limits.values.max_payload_bytes,
        ));
    }
    if !limits.admits_encoding(request.encoding) {
        return Err(GlyphError::plain(GlyphErrorCode::UnsupportedEncoding));
    }
    if request.fallback.is_empty() {
        return Err(GlyphError::plain(GlyphErrorCode::EmptyFallback));
    }
    let fallback_bytes = u64::try_from(request.fallback.len())
        .map_err(|_| GlyphError::plain(GlyphErrorCode::OversizedInput))?;
    if fallback_bytes > HARD_MAX_FALLBACK_BYTES {
        return Err(GlyphError::measured(
            GlyphErrorCode::OversizedInput,
            GlyphLimitClass::FallbackBytes,
            fallback_bytes,
            HARD_MAX_FALLBACK_BYTES,
        ));
    }
    let prefix = format!(
        "r;cp={:x};fmt={};reply=1;upm={DEFAULT_UPM};aw={DEFAULT_UPM};lh={DEFAULT_UPM};width=1;size=height;align=center,center;pad=0,0,0,0;",
        request.slot,
        request.encoding.as_str(),
    );
    let encoded_len = encoded_payload_bytes(payload_bytes)
        .ok_or_else(|| GlyphError::plain(GlyphErrorCode::PreparationBudgetExceeded))?;
    let prefix_len = u64::try_from(prefix.len())
        .map_err(|_| GlyphError::plain(GlyphErrorCode::PreparationBudgetExceeded))?;
    let body_len = prefix_len
        .checked_add(encoded_len)
        .ok_or_else(|| GlyphError::plain(GlyphErrorCode::PreparationBudgetExceeded))?;
    check_frame_budget(limits, body_len)?;
    let encoded = BASE64.encode(request.payload);
    let body = format!("{prefix}{encoded}");
    prepare_frame(
        limits,
        GlyphVerb::Register,
        Some(request.slot),
        Some(request.encoding),
        Some(request.fallback),
        body.as_bytes(),
    )
}

fn validate_slot(slot: u32, limits: GlyphProtocolLimits) -> Result<(), GlyphError> {
    if slot > limits.values.max_slot || !is_private_use(slot) {
        return Err(GlyphError::plain(GlyphErrorCode::NonPrivateUseSlot));
    }
    Ok(())
}

/// Returns whether a scalar belongs to one of the three protocol PUA ranges.
#[must_use]
pub const fn is_private_use(codepoint: u32) -> bool {
    (codepoint >= 0xe000 && codepoint <= 0xf8ff)
        || (codepoint >= 0xf0000 && codepoint <= 0xffffd)
        || (codepoint >= 0x100000 && codepoint <= 0x10_fffd)
}

fn prepare_frame(
    limits: &GlyphProtocolLimits,
    verb: GlyphVerb,
    slot: Option<u32>,
    encoding: Option<GlyphEncoding>,
    fallback: Option<&str>,
    body: &[u8],
) -> Result<PreparedGlyphFrames, GlyphError> {
    let body_len = u64::try_from(body.len())
        .map_err(|_| GlyphError::plain(GlyphErrorCode::PreparationBudgetExceeded))?;
    check_frame_budget(limits, body_len)?;
    let frame_len = u64::try_from(APC_START.len())
        .ok()
        .and_then(|start| start.checked_add(u64::try_from(IDENTIFIER.len()).ok()?))
        .and_then(|length| length.checked_add(1))
        .and_then(|length| length.checked_add(body_len))
        .and_then(|length| {
            u64::try_from(APC_END.len())
                .ok()
                .and_then(|end| length.checked_add(end))
        })
        .ok_or_else(|| GlyphError::plain(GlyphErrorCode::PreparationBudgetExceeded))?;
    if frame_len > limits.values.max_prepared_bytes {
        return Err(GlyphError::measured(
            GlyphErrorCode::PreparationBudgetExceeded,
            GlyphLimitClass::PreparedBytes,
            frame_len,
            limits.values.max_prepared_bytes,
        ));
    }
    let capacity = usize::try_from(frame_len)
        .map_err(|_| GlyphError::plain(GlyphErrorCode::PreparationBudgetExceeded))?;
    let mut bytes = Vec::with_capacity(capacity);
    bytes.extend_from_slice(APC_START);
    bytes.extend_from_slice(IDENTIFIER.as_bytes());
    bytes.push(b';');
    bytes.extend_from_slice(body);
    bytes.extend_from_slice(APC_END);
    debug_assert_eq!(bytes.len(), capacity);
    Ok(PreparedGlyphFrames {
        verb,
        slot,
        encoding,
        fallback: fallback.map(ToOwned::to_owned),
        byte_count: frame_len,
        bytes,
    })
}

fn check_frame_budget(limits: &GlyphProtocolLimits, body_len: u64) -> Result<(), GlyphError> {
    let frame_len = u64::try_from(APC_START.len())
        .ok()
        .and_then(|start| start.checked_add(u64::try_from(IDENTIFIER.len()).ok()?))
        .and_then(|length| length.checked_add(1))
        .and_then(|length| length.checked_add(body_len))
        .and_then(|length| {
            u64::try_from(APC_END.len())
                .ok()
                .and_then(|end| length.checked_add(end))
        })
        .ok_or_else(|| GlyphError::plain(GlyphErrorCode::PreparationBudgetExceeded))?;
    if frame_len > limits.values.max_prepared_bytes {
        return Err(GlyphError::measured(
            GlyphErrorCode::PreparationBudgetExceeded,
            GlyphLimitClass::PreparedBytes,
            frame_len,
            limits.values.max_prepared_bytes,
        ));
    }
    Ok(())
}

fn encoded_payload_bytes(payload: u64) -> Option<u64> {
    payload
        .checked_add(2)
        .map(|value| value / 3)
        .and_then(|groups| groups.checked_mul(4))
}

/// Supplied terminal-side facts used to classify one payload encoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlyphCapabilitySnapshot {
    protocol_supported: Option<bool>,
    formats: Vec<GlyphEncoding>,
}

impl GlyphCapabilitySnapshot {
    /// Creates a snapshot. `None` means that support is not observable.
    #[must_use]
    pub fn new(protocol_supported: Option<bool>, formats: impl Into<Vec<GlyphEncoding>>) -> Self {
        Self {
            protocol_supported,
            formats: formats.into(),
        }
    }

    /// Creates an unknown snapshot without probing the environment.
    #[must_use]
    pub const fn unknown() -> Self {
        Self {
            protocol_supported: None,
            formats: Vec::new(),
        }
    }

    /// Creates a denied snapshot supplied by the application.
    #[must_use]
    pub const fn denied() -> Self {
        Self {
            protocol_supported: Some(false),
            formats: Vec::new(),
        }
    }

    /// Creates a supported snapshot for the listed formats.
    #[must_use]
    pub fn supported(formats: impl Into<Vec<GlyphEncoding>>) -> Self {
        Self::new(Some(true), formats)
    }
}

/// Capability result used by fallback-first callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphSupport {
    /// No capability response was supplied.
    Unknown,
    /// The protocol and requested format were positively supplied.
    Supported,
    /// The application supplied a negative response or omitted the format.
    Denied,
}

/// Classifies supplied facts without reading environment or terminal state.
#[must_use]
pub fn classify_glyph_support(
    snapshot: &GlyphCapabilitySnapshot,
    encoding: GlyphEncoding,
) -> GlyphSupport {
    match snapshot.protocol_supported {
        None => GlyphSupport::Unknown,
        Some(false) => GlyphSupport::Denied,
        Some(true) if snapshot.formats.contains(&encoding) => GlyphSupport::Supported,
        Some(true) => GlyphSupport::Denied,
    }
}

impl GlyphSupport {
    /// Returns whether the caller must keep rendering its fallback text.
    #[must_use]
    pub const fn renders_fallback(self) -> bool {
        !matches!(self, Self::Supported)
    }

    /// Returns whether registration is safe to attempt.
    #[must_use]
    pub const fn may_register(self) -> bool {
        matches!(self, Self::Supported)
    }
}

/// Caller-owned writer availability facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphWriterCapability {
    /// A writer is available and the caller permits output.
    Available,
    /// The target cannot carry Glyph Protocol output.
    Unsupported,
    /// The caller denied output.
    Denied,
}

/// Result of checking writer availability before writing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphWriteReadiness {
    /// A caller may invoke the writer shell.
    Ready,
    /// The target is unsupported.
    Unsupported(GlyphError),
    /// The caller denied output.
    Denied(GlyphError),
}

/// Evaluates supplied writer facts without acquiring a terminal.
#[must_use]
pub const fn evaluate_glyph_writer(capability: GlyphWriterCapability) -> GlyphWriteReadiness {
    match capability {
        GlyphWriterCapability::Available => GlyphWriteReadiness::Ready,
        GlyphWriterCapability::Unsupported => {
            GlyphWriteReadiness::Unsupported(GlyphError::plain(GlyphErrorCode::WriterUnsupported))
        }
        GlyphWriterCapability::Denied => {
            GlyphWriteReadiness::Denied(GlyphError::plain(GlyphErrorCode::WriterDenied))
        }
    }
}

/// Error returned after a writer has observed a prepared frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphWriteError {
    code: GlyphErrorCode,
    bytes_written: u64,
}

impl GlyphWriteError {
    /// Returns the stable writer failure class.
    #[must_use]
    pub const fn code(self) -> GlyphErrorCode {
        self.code
    }

    /// Returns the exact number of bytes accepted by the writer.
    #[must_use]
    pub const fn bytes_written(self) -> u64 {
        self.bytes_written
    }

    /// Returns whether the external protocol may have observed a partial frame.
    #[must_use]
    pub const fn may_be_partial(self) -> bool {
        self.bytes_written != 0
    }
}

/// Successful writer result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphWriteOutcome {
    /// Exact bytes accepted by the writer.
    pub bytes_written: u64,
}

/// Writes a previously prepared frame with short-write and interruption handling.
pub fn write_prepared_glyph_frames(
    writer: &mut impl Write,
    prepared: &PreparedGlyphFrames,
) -> Result<GlyphWriteOutcome, GlyphWriteError> {
    let mut written = 0usize;
    let mut written_bytes = 0u64;
    while written < prepared.bytes.len() {
        match writer.write(&prepared.bytes[written..]) {
            Ok(0) => return Err(write_error(written_bytes)),
            Ok(count) => {
                if count > prepared.bytes.len().saturating_sub(written) {
                    return Err(write_error(written_bytes));
                }
                written = written
                    .checked_add(count)
                    .ok_or_else(|| write_error(written_bytes))?;
                let count_u64 = u64::try_from(count).map_err(|_| write_error(written_bytes))?;
                written_bytes = written_bytes
                    .checked_add(count_u64)
                    .ok_or_else(|| write_error(written_bytes))?;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(write_error(written_bytes)),
        }
    }
    if writer.flush().is_err() {
        return Err(write_error(written_bytes));
    }
    Ok(GlyphWriteOutcome {
        bytes_written: written_bytes,
    })
}

const fn write_error(bytes_written: u64) -> GlyphWriteError {
    GlyphWriteError {
        code: GlyphErrorCode::WriterFailed,
        bytes_written,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{self, Write};

    #[test]
    fn exact_support_frame_matches_protocol_vector() {
        let prepared = prepare_glyph_support(&GlyphProtocolLimits::conservative()).unwrap();
        assert_eq!(prepared.bytes(), b"\x1b_25a1;s\x1b\\");
    }

    #[test]
    fn exact_query_and_clear_frames_match_protocol_vectors() {
        let limits = GlyphProtocolLimits::conservative();
        assert_eq!(
            prepare_glyph_query(GlyphQueryRequest { codepoint: 0xe000 }, &limits)
                .unwrap()
                .bytes(),
            b"\x1b_25a1;q;cp=e000\x1b\\"
        );
        assert_eq!(
            prepare_glyph_clear(GlyphClearRequest { slot: Some(0xe000) }, &limits)
                .unwrap()
                .bytes(),
            b"\x1b_25a1;c;cp=e000\x1b\\"
        );
        assert_eq!(
            prepare_glyph_clear(GlyphClearRequest { slot: None }, &limits)
                .unwrap()
                .bytes(),
            b"\x1b_25a1;c\x1b\\"
        );
    }

    #[test]
    fn registration_is_complete_and_keeps_fallback() {
        let limits = GlyphProtocolLimits::conservative();
        let payload = [0, 1, 2];
        let prepared = prepare_glyph_registration(
            CheckedGlyphRegistrationRequest::new(0xe000, GlyphEncoding::Glyf, &payload, "[]"),
            &limits,
        )
        .unwrap();
        assert_eq!(prepared.fallback(), Some("[]"));
        assert_eq!(
            prepared.bytes(),
            b"\x1b_25a1;r;cp=e000;fmt=glyf;reply=1;upm=1000;aw=1000;lh=1000;width=1;size=height;align=center,center;pad=0,0,0,0;AAEC\x1b\\"
        );
        assert!(!format!("{prepared:?}").contains("AAEC"));
    }

    #[test]
    fn invalid_registration_happens_before_writer_use() {
        let limits = GlyphProtocolLimits::conservative();
        let payload = [1];
        let error = prepare_glyph_registration(
            CheckedGlyphRegistrationRequest::new(0x41, GlyphEncoding::Glyf, &payload, "A"),
            &limits,
        )
        .unwrap_err();
        assert_eq!(error.code(), GlyphErrorCode::NonPrivateUseSlot);
    }

    #[test]
    fn support_is_fallback_first() {
        assert_eq!(
            classify_glyph_support(&GlyphCapabilitySnapshot::unknown(), GlyphEncoding::Glyf),
            GlyphSupport::Unknown
        );
        assert!(GlyphSupport::Unknown.renders_fallback());
        assert_eq!(
            classify_glyph_support(
                &GlyphCapabilitySnapshot::supported(vec![GlyphEncoding::Glyf]),
                GlyphEncoding::ColrV1
            ),
            GlyphSupport::Denied
        );
    }

    struct ShortWriter {
        bytes: Vec<u8>,
        interrupted: bool,
        fail_after: Option<usize>,
    }

    impl Write for ShortWriter {
        fn write(&mut self, input: &[u8]) -> io::Result<usize> {
            if self.interrupted {
                self.interrupted = false;
                return Err(io::Error::from(io::ErrorKind::Interrupted));
            }
            if self.fail_after == Some(self.bytes.len()) {
                return Err(io::Error::from(io::ErrorKind::BrokenPipe));
            }
            let remaining = self
                .fail_after
                .map_or(input.len(), |limit| limit.saturating_sub(self.bytes.len()));
            let count = remaining.min(2).min(input.len());
            if count == 0 {
                return Err(io::Error::from(io::ErrorKind::BrokenPipe));
            }
            self.bytes.extend_from_slice(&input[..count]);
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn writer_loops_short_and_interrupted_writes() {
        let prepared = prepare_glyph_support(&GlyphProtocolLimits::conservative()).unwrap();
        let mut writer = ShortWriter {
            bytes: Vec::new(),
            interrupted: true,
            fail_after: None,
        };
        let outcome = write_prepared_glyph_frames(&mut writer, &prepared).unwrap();
        assert_eq!(outcome.bytes_written, prepared.prepared_bytes());
        assert_eq!(writer.bytes, prepared.bytes());
    }

    #[test]
    fn writer_reports_exact_partial_prefix() {
        let prepared = prepare_glyph_support(&GlyphProtocolLimits::conservative()).unwrap();
        let mut writer = ShortWriter {
            bytes: Vec::new(),
            interrupted: false,
            fail_after: Some(3),
        };
        let error = write_prepared_glyph_frames(&mut writer, &prepared).unwrap_err();
        assert_eq!(error.bytes_written(), 3);
        assert!(error.may_be_partial());
        assert_eq!(&writer.bytes, &prepared.bytes()[..3]);
    }
}
