//! Core protocol encodings, error diagnostics, verbs, and prepared frames.

/// The payload encodings named by Glyph Protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Encoding {
    /// Monochrome OpenType `glyf` simple-glyph payload.
    Glyf,
    /// Layered flat-colour OpenType `COLR` v0 payload.
    ColrV0,
    /// OpenType `COLR` v1 paint-graph payload.
    ColrV1,
}

impl Encoding {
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

/// Stable classes used by bounded limit diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitClass {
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
pub enum ErrorCode {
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

/// Observed and allowed byte measurements for a limit diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MeasuredBound {
    pub(crate) observed_bytes: u64,
    pub(crate) allowed_bytes: u64,
}

/// A bounded content-free diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolError {
    code: ErrorCode,
    limit: Option<LimitClass>,
    observed: Option<u64>,
    allowed: Option<u64>,
}

impl ProtocolError {
    /// Returns the stable failure class.
    #[must_use]
    pub const fn code(self) -> ErrorCode {
        self.code
    }

    /// Returns the affected finite budget, when applicable.
    #[must_use]
    pub const fn limit(self) -> Option<LimitClass> {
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

    pub(crate) const fn plain(code: ErrorCode) -> Self {
        Self {
            code,
            limit: None,
            observed: None,
            allowed: None,
        }
    }

    pub(crate) const fn measured(
        code: ErrorCode,
        limit: LimitClass,
        bound: MeasuredBound,
    ) -> Self {
        Self {
            code,
            limit: Some(limit),
            observed: Some(bound.observed_bytes),
            allowed: Some(bound.allowed_bytes),
        }
    }
}

/// Protocol verb represented by a prepared frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    /// Support negotiation.
    Support,
    /// Codepoint query.
    Query,
    /// Glyph registration.
    Register,
    /// Slot or glossary clear.
    Clear,
}

/// Complete prepared bytes for one protocol verb.
#[derive(Clone, PartialEq, Eq)]
pub struct PreparedFrames {
    pub(crate) verb: Verb,
    pub(crate) slot: Option<u32>,
    pub(crate) encoding: Option<Encoding>,
    pub(crate) fallback: Option<String>,
    pub(crate) byte_count: u64,
    pub(crate) bytes: Vec<u8>,
}

impl std::fmt::Debug for PreparedFrames {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PreparedFrames")
            .field("verb", &self.verb)
            .field("slot", &self.slot)
            .field("encoding", &self.encoding)
            .field("prepared_bytes", &self.byte_count)
            .finish_non_exhaustive()
    }
}

impl PreparedFrames {
    /// Returns the prepared verb.
    #[must_use]
    pub const fn verb(&self) -> Verb {
        self.verb
    }

    /// Returns the registration slot, when this frame has one.
    #[must_use]
    pub const fn slot(&self) -> Option<u32> {
        self.slot
    }

    /// Returns the declared registration encoding, when this frame has one.
    #[must_use]
    pub const fn encoding(&self) -> Option<Encoding> {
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
