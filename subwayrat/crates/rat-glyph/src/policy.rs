//! Application-supplied capability classification and writer readiness.

/// Supplied terminal-side facts used to classify one payload encoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilitySnapshot {
    protocol_supported: Option<bool>,
    formats: Vec<crate::types::Encoding>,
}

impl CapabilitySnapshot {
    /// Creates a snapshot. `None` means that support is not observable.
    #[must_use]
    pub fn new(
        protocol_supported: Option<bool>,
        formats: impl Into<Vec<crate::types::Encoding>>,
    ) -> Self {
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
    pub fn supported(formats: impl Into<Vec<crate::types::Encoding>>) -> Self {
        Self::new(Some(true), formats)
    }
}

/// Capability result used by fallback-first callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportStatus {
    /// No capability response was supplied.
    Unknown,
    /// The protocol and requested format were positively supplied.
    Supported,
    /// The application supplied a negative response or omitted the format.
    Denied,
}

/// Classifies supplied facts without reading environment or terminal state.
#[must_use]
pub fn classify_support(
    snapshot: &CapabilitySnapshot,
    encoding: crate::types::Encoding,
) -> SupportStatus {
    match snapshot.protocol_supported {
        None => SupportStatus::Unknown,
        Some(true) if snapshot.formats.contains(&encoding) => SupportStatus::Supported,
        Some(false | true) => SupportStatus::Denied,
    }
}

impl SupportStatus {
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
pub enum WriterCapability {
    /// A writer is available and the caller permits output.
    Available,
    /// The target cannot carry Glyph Protocol output.
    Unsupported,
    /// The caller denied output.
    Denied,
}

/// Result of checking writer availability before writing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteReadiness {
    /// A caller may invoke the writer shell.
    Ready,
    /// The target is unsupported.
    Unsupported(crate::types::ProtocolError),
    /// The caller denied output.
    Denied(crate::types::ProtocolError),
}

/// Evaluates supplied writer facts without acquiring a terminal.
#[must_use]
pub const fn evaluate_writer(capability: WriterCapability) -> WriteReadiness {
    match capability {
        WriterCapability::Available => WriteReadiness::Ready,
        WriterCapability::Unsupported => WriteReadiness::Unsupported(
            crate::types::ProtocolError::plain(crate::types::ErrorCode::WriterUnsupported),
        ),
        WriterCapability::Denied => WriteReadiness::Denied(crate::types::ProtocolError::plain(
            crate::types::ErrorCode::WriterDenied,
        )),
    }
}
