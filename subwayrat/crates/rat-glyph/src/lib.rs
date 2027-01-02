//! Checked application-side writer for Rio's Glyph Protocol.
//!
//! This crate only admits and prepares complete APC frames. It does not read
//! process state, acquire a terminal, parse OpenType data, or claim that a
//! terminal rendered an emitted glyph.

#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

mod budget;
mod encode;
mod policy;
mod types;
mod writer;

#[cfg(test)]
mod tests;

pub use crate::budget::{
    CheckedRegistrationRequest, ClearRequest, ProtocolLimitInput, ProtocolLimits, QueryRequest,
};
pub use crate::encode::is_private_use;
pub use crate::policy::{
    CapabilitySnapshot, SupportStatus, WriteReadiness, WriterCapability, classify_support,
    evaluate_writer,
};
pub use crate::types::{Encoding, ErrorCode, LimitClass, PreparedFrames, ProtocolError, Verb};
pub use crate::writer::{WriteError, WriteOutcome};

/// Prepares the support-negotiation frame.
///
/// # Errors
///
/// Returns [`ProtocolError`] when frame preparation exceeds `limits`.
pub fn prepare_glyph_support(limits: &ProtocolLimits) -> Result<PreparedFrames, ProtocolError> {
    encode::prepare_support(limits)
}

/// Prepares a query frame for any valid Unicode scalar value.
///
/// # Errors
///
/// Returns [`ErrorCode::InvalidCodepoint`] or a budget error when invalid.
pub fn prepare_glyph_query(
    request: QueryRequest,
    limits: &ProtocolLimits,
) -> Result<PreparedFrames, ProtocolError> {
    encode::prepare_query(request, limits)
}

/// Prepares a clear frame for one PUA slot or the whole glossary.
///
/// # Errors
///
/// Returns [`ErrorCode::NonPrivateUseSlot`] or a budget error when invalid.
pub fn prepare_glyph_clear(
    request: ClearRequest,
    limits: &ProtocolLimits,
) -> Result<PreparedFrames, ProtocolError> {
    encode::prepare_clear(request, limits)
}

/// Admits and fully prepares a registration frame before any external write.
///
/// # Errors
///
/// Returns [`ProtocolError`] when slot, payload, fallback, or frame bounds fail.
pub fn prepare_glyph_registration(
    request: CheckedRegistrationRequest<'_>,
    limits: &ProtocolLimits,
) -> Result<PreparedFrames, ProtocolError> {
    encode::prepare_registration(request, limits)
}

/// Writes a previously prepared frame with short-write and interruption handling.
///
/// # Errors
///
/// Returns [`WriteError`] with the exact accepted byte prefix on failure.
pub fn write_prepared_glyph_frames(
    writer: &mut impl std::io::Write,
    prepared: &PreparedFrames,
) -> Result<WriteOutcome, WriteError> {
    writer::write_prepared(writer, prepared)
}
