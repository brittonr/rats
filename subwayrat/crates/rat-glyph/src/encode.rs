//! Frame construction, PUA slot checks, and byte budget validation.

use base64::Engine as _;

const APC_START: &[u8] = b"\x1b_";
const APC_END: &[u8] = b"\x1b\\";
const IDENTIFIER: &str = "25a1";
const DEFAULT_UPM: u32 = 1_000;
const BASE64_GROUP_BYTES: u64 = 3;
const BASE64_ENCODED_GROUP_BYTES: u64 = 4;
const BASE64_ROUND_UP_BYTES: u64 = 2;

#[derive(Clone, Copy)]
struct FrameSpec<'a> {
    verb: crate::types::Verb,
    slot: Option<u32>,
    encoding: Option<crate::types::Encoding>,
    fallback: Option<&'a str>,
    body: &'a [u8],
}

/// Returns whether a scalar belongs to one of the three protocol PUA ranges.
#[must_use]
pub const fn is_private_use(codepoint: u32) -> bool {
    let is_bmp_pua = codepoint >= 0xe000 && codepoint <= 0xf8ff;
    let is_plane_15 = codepoint >= 0x000f_0000 && codepoint <= 0x000f_fffd;
    let is_plane_16 = codepoint >= 0x0010_0000 && codepoint <= 0x0010_fffd;
    is_bmp_pua || is_plane_15 || is_plane_16
}

pub(crate) fn prepare_support(
    limits: &crate::budget::ProtocolLimits,
) -> Result<crate::types::PreparedFrames, crate::types::ProtocolError> {
    prepare_frame(
        limits,
        FrameSpec {
            verb: crate::types::Verb::Support,
            slot: None,
            encoding: None,
            fallback: None,
            body: b"s",
        },
    )
}

pub(crate) fn prepare_query(
    request: crate::budget::QueryRequest,
    limits: &crate::budget::ProtocolLimits,
) -> Result<crate::types::PreparedFrames, crate::types::ProtocolError> {
    if request.codepoint > 0x10_ffff || (0xd800..=0xdfff).contains(&request.codepoint) {
        return Err(crate::types::ProtocolError::plain(
            crate::types::ErrorCode::InvalidCodepoint,
        ));
    }
    let body = format!("q;cp={:x}", request.codepoint);
    prepare_frame(
        limits,
        FrameSpec {
            verb: crate::types::Verb::Query,
            slot: Some(request.codepoint),
            encoding: None,
            fallback: None,
            body: body.as_bytes(),
        },
    )
}

pub(crate) fn prepare_clear(
    request: crate::budget::ClearRequest,
    limits: &crate::budget::ProtocolLimits,
) -> Result<crate::types::PreparedFrames, crate::types::ProtocolError> {
    if let Some(slot) = request.slot {
        validate_slot(slot, *limits)?;
    }
    let body = request
        .slot
        .map_or_else(|| "c".to_string(), |slot| format!("c;cp={slot:x}"));
    prepare_frame(
        limits,
        FrameSpec {
            verb: crate::types::Verb::Clear,
            slot: request.slot,
            encoding: None,
            fallback: None,
            body: body.as_bytes(),
        },
    )
}

pub(crate) fn prepare_registration(
    request: crate::budget::CheckedRegistrationRequest<'_>,
    limits: &crate::budget::ProtocolLimits,
) -> Result<crate::types::PreparedFrames, crate::types::ProtocolError> {
    let limit_values = limits.values();
    debug_assert!(limit_values.max_payload_bytes > 0);
    debug_assert!(limit_values.max_prepared_bytes > 0);
    validate_slot(request.slot, *limits)?;
    let payload_bytes = validate_payload(request.payload, limit_values.max_payload_bytes)?;
    if !crate::budget::ProtocolLimits::admits_encoding(request.encoding) {
        return Err(crate::types::ProtocolError::plain(
            crate::types::ErrorCode::UnsupportedEncoding,
        ));
    }
    validate_fallback(request.fallback)?;
    let prefix = format!(
        "r;cp={:x};fmt={};reply=1;upm={DEFAULT_UPM};aw={DEFAULT_UPM};lh={DEFAULT_UPM};width=1;size=height;align=center,center;pad=0,0,0,0;",
        request.slot,
        request.encoding.as_str(),
    );
    let encoded_len = base64_payload_bytes(payload_bytes).ok_or_else(|| {
        crate::types::ProtocolError::plain(crate::types::ErrorCode::PreparationBudgetExceeded)
    })?;
    let prefix_len = u64::try_from(prefix.len()).map_err(|_| {
        crate::types::ProtocolError::plain(crate::types::ErrorCode::PreparationBudgetExceeded)
    })?;
    let body_len = prefix_len.checked_add(encoded_len).ok_or_else(|| {
        crate::types::ProtocolError::plain(crate::types::ErrorCode::PreparationBudgetExceeded)
    })?;
    check_frame_budget(limits, body_len)?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(request.payload);
    let body = format!("{prefix}{encoded}");
    prepare_frame(
        limits,
        FrameSpec {
            verb: crate::types::Verb::Register,
            slot: Some(request.slot),
            encoding: Some(request.encoding),
            fallback: Some(request.fallback),
            body: body.as_bytes(),
        },
    )
}

fn validate_payload(
    payload: &[u8],
    max_payload_bytes: u64,
) -> Result<u64, crate::types::ProtocolError> {
    debug_assert!(max_payload_bytes > 0);
    if payload.is_empty() {
        return Err(crate::types::ProtocolError::plain(
            crate::types::ErrorCode::EmptyPayload,
        ));
    }
    let payload_bytes = u64::try_from(payload.len()).map_err(|_| {
        crate::types::ProtocolError::plain(crate::types::ErrorCode::OversizedInput)
    })?;
    if payload_bytes > max_payload_bytes {
        return Err(crate::types::ProtocolError::measured(
            crate::types::ErrorCode::OversizedInput,
            crate::types::LimitClass::PayloadBytes,
            crate::types::MeasuredBound {
                observed_bytes: payload_bytes,
                allowed_bytes: max_payload_bytes,
            },
        ));
    }
    debug_assert!(payload_bytes <= max_payload_bytes);
    Ok(payload_bytes)
}

fn validate_fallback(fallback: &str) -> Result<(), crate::types::ProtocolError> {
    if fallback.is_empty() {
        return Err(crate::types::ProtocolError::plain(
            crate::types::ErrorCode::EmptyFallback,
        ));
    }
    let fallback_bytes = u64::try_from(fallback.len()).map_err(|_| {
        crate::types::ProtocolError::plain(crate::types::ErrorCode::OversizedInput)
    })?;
    if fallback_bytes > crate::budget::HARD_MAX_FALLBACK_BYTES {
        return Err(crate::types::ProtocolError::measured(
            crate::types::ErrorCode::OversizedInput,
            crate::types::LimitClass::FallbackBytes,
            crate::types::MeasuredBound {
                observed_bytes: fallback_bytes,
                allowed_bytes: crate::budget::HARD_MAX_FALLBACK_BYTES,
            },
        ));
    }
    debug_assert!(fallback_bytes > 0);
    debug_assert!(fallback_bytes <= crate::budget::HARD_MAX_FALLBACK_BYTES);
    Ok(())
}

fn validate_slot(
    slot: u32,
    limits: crate::budget::ProtocolLimits,
) -> Result<(), crate::types::ProtocolError> {
    if slot > limits.values().max_slot || !is_private_use(slot) {
        return Err(crate::types::ProtocolError::plain(
            crate::types::ErrorCode::NonPrivateUseSlot,
        ));
    }
    Ok(())
}

fn prepare_frame(
    limits: &crate::budget::ProtocolLimits,
    spec: FrameSpec<'_>,
) -> Result<crate::types::PreparedFrames, crate::types::ProtocolError> {
    let body_len = u64::try_from(spec.body.len()).map_err(|_| {
        crate::types::ProtocolError::plain(crate::types::ErrorCode::PreparationBudgetExceeded)
    })?;
    let frame_len = check_frame_budget(limits, body_len)?;
    debug_assert!(frame_len <= limits.values().max_prepared_bytes);
    let capacity_bytes = usize::try_from(frame_len).map_err(|_| {
        crate::types::ProtocolError::plain(crate::types::ErrorCode::PreparationBudgetExceeded)
    })?;
    let mut bytes = Vec::with_capacity(capacity_bytes);
    bytes.extend_from_slice(APC_START);
    bytes.extend_from_slice(IDENTIFIER.as_bytes());
    bytes.push(b';');
    bytes.extend_from_slice(spec.body);
    bytes.extend_from_slice(APC_END);
    debug_assert_eq!(bytes.len(), capacity_bytes);
    Ok(crate::types::PreparedFrames {
        verb: spec.verb,
        slot: spec.slot,
        encoding: spec.encoding,
        fallback: spec.fallback.map(ToOwned::to_owned),
        byte_count: frame_len,
        bytes,
    })
}

fn check_frame_budget(
    limits: &crate::budget::ProtocolLimits,
    body_len: u64,
) -> Result<u64, crate::types::ProtocolError> {
    let max_prepared_bytes = limits.values().max_prepared_bytes;
    debug_assert!(max_prepared_bytes > 0);
    let frame_len = compute_frame_len(body_len).ok_or_else(|| {
        crate::types::ProtocolError::plain(crate::types::ErrorCode::PreparationBudgetExceeded)
    })?;
    if frame_len > max_prepared_bytes {
        return Err(crate::types::ProtocolError::measured(
            crate::types::ErrorCode::PreparationBudgetExceeded,
            crate::types::LimitClass::PreparedBytes,
            crate::types::MeasuredBound {
                observed_bytes: frame_len,
                allowed_bytes: max_prepared_bytes,
            },
        ));
    }
    debug_assert!(frame_len >= body_len);
    Ok(frame_len)
}

fn compute_frame_len(body_len: u64) -> Option<u64> {
    let start_bytes = u64::try_from(APC_START.len()).ok()?;
    let ident_bytes = u64::try_from(IDENTIFIER.len()).ok()?;
    let end_bytes = u64::try_from(APC_END.len()).ok()?;
    start_bytes
        .checked_add(ident_bytes)?
        .checked_add(1)?
        .checked_add(body_len)?
        .checked_add(end_bytes)
}

pub(crate) fn base64_payload_bytes(payload_bytes: u64) -> Option<u64> {
    payload_bytes
        .checked_add(BASE64_ROUND_UP_BYTES)
        .map(|value| value / BASE64_GROUP_BYTES)
        .and_then(|groups| groups.checked_mul(BASE64_ENCODED_GROUP_BYTES))
}
