//! Validated protocol budget profiles and request wrappers.

pub(crate) const HARD_MAX_PAYLOAD_BYTES: u64 = 65_536;
pub(crate) const HARD_MAX_GLYPHS_PER_REGISTRATION: u16 = 1_024;
pub(crate) const HARD_MAX_SLOT: u32 = 0x10_ff_fd;
pub(crate) const HARD_MAX_REGISTERED_GLYPHS: u16 = 1_024;
pub(crate) const HARD_MAX_PREPARED_BYTES: u64 = 134_217_728;
pub(crate) const HARD_MAX_FALLBACK_BYTES: u64 = 4_096;
const MIN_FRAME_OVERHEAD_BYTES: u64 = 128;

/// Public construction input for a checked limit profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolLimitInput {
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

/// A validated finite Glyph Protocol budget profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolLimits {
    values: ProtocolLimitInput,
}

impl ProtocolLimits {
    /// Constructs a profile after checking all bounds and relationships.
    ///
    /// # Errors
    ///
    /// Returns [`crate::ErrorCode::InvalidLimits`] when any bound is zero, exceeds its
    /// hard maximum, or cannot fit a base64-encoded maximum payload frame.
    pub fn try_new(values: ProtocolLimitInput) -> Result<Self, crate::types::ProtocolError> {
        if !within_hard_limits(values) {
            return Err(crate::types::ProtocolError::plain(
                crate::types::ErrorCode::InvalidLimits,
            ));
        }
        let encoded = crate::encode::base64_payload_bytes(values.max_payload_bytes)
            .ok_or_else(|| {
                crate::types::ProtocolError::plain(crate::types::ErrorCode::InvalidLimits)
            })?;
        let minimum_frame = encoded.checked_add(MIN_FRAME_OVERHEAD_BYTES).ok_or_else(|| {
            crate::types::ProtocolError::plain(crate::types::ErrorCode::InvalidLimits)
        })?;
        if minimum_frame > values.max_prepared_bytes {
            return Err(crate::types::ProtocolError::plain(
                crate::types::ErrorCode::InvalidLimits,
            ));
        }
        debug_assert!(values.max_payload_bytes > 0);
        debug_assert!(minimum_frame <= values.max_prepared_bytes);
        Ok(Self { values })
    }

    /// Returns a conservative profile suitable for ordinary icon frames.
    #[must_use]
    pub const fn conservative() -> Self {
        Self {
            values: ProtocolLimitInput {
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
    pub const fn values(self) -> ProtocolLimitInput {
        self.values
    }

    pub(crate) const fn admits_encoding(encoding: crate::types::Encoding) -> bool {
        matches!(
            encoding,
            crate::types::Encoding::Glyf
                | crate::types::Encoding::ColrV0
                | crate::types::Encoding::ColrV1
        )
    }
}

fn within_hard_limits(values: ProtocolLimitInput) -> bool {
    let is_payload_valid =
        values.max_payload_bytes >= 1 && values.max_payload_bytes <= HARD_MAX_PAYLOAD_BYTES;
    let is_per_reg_valid = values.max_glyphs_per_registration >= 1
        && values.max_glyphs_per_registration <= HARD_MAX_GLYPHS_PER_REGISTRATION;
    let is_slot_valid = values.max_slot >= 1 && values.max_slot <= HARD_MAX_SLOT;
    let is_registered_valid = values.max_registered_glyphs >= 1
        && values.max_registered_glyphs <= HARD_MAX_REGISTERED_GLYPHS;
    let is_prepared_valid =
        values.max_prepared_bytes >= 1 && values.max_prepared_bytes <= HARD_MAX_PREPARED_BYTES;
    is_payload_valid && is_per_reg_valid && is_slot_valid && is_registered_valid && is_prepared_valid
}

impl Default for ProtocolLimits {
    fn default() -> Self {
        Self::conservative()
    }
}

/// A caller-owned registration request.
#[derive(Debug, Clone, Copy)]
pub struct CheckedRegistrationRequest<'a> {
    /// Unicode Private Use Area slot to populate.
    pub slot: u32,
    /// Declared opaque payload encoding.
    pub encoding: crate::types::Encoding,
    /// Borrowed encoded glyph bytes; the request never takes ownership.
    pub payload: &'a [u8],
    /// Text the caller will render if registration cannot be used.
    pub fallback: &'a str,
}

impl<'a> CheckedRegistrationRequest<'a> {
    /// Creates a registration request without copying caller data.
    #[must_use]
    pub const fn new(
        slot: u32,
        encoding: crate::types::Encoding,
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
pub struct QueryRequest {
    /// Codepoint to query.
    pub codepoint: u32,
}

/// A checked clear request. `None` clears the session glossary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClearRequest {
    /// Optional Private Use Area slot; `None` means all slots.
    pub slot: Option<u32>,
}
