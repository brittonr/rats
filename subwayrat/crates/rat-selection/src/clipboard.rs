//! Pure clipboard intent and outcome boundary.

/// Maximum selected UTF-8 payload accepted by one clipboard request.
pub const MAX_CLIPBOARD_REQUEST_BYTES: usize = 65_536;

/// Caller-owned request identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClipboardRequestId(pub u64);

/// Generation of the immutable selection snapshot used by a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClipboardSnapshotGeneration(pub u64);

/// Cause of a clipboard request. This does not select a host mechanism.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardRequestCause {
    Keyboard,
    Pointer,
    Programmatic,
}

/// A bounded clipboard write intent for an application shell.
#[derive(Clone, PartialEq, Eq)]
pub struct ClipboardRequest {
    id: ClipboardRequestId,
    generation: ClipboardSnapshotGeneration,
    cause: ClipboardRequestCause,
    text: String,
}

impl std::fmt::Debug for ClipboardRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ClipboardRequest")
            .field("id", &self.id)
            .field("generation", &self.generation)
            .field("cause", &self.cause)
            .field("text_bytes", &self.text.len())
            .finish()
    }
}

impl ClipboardRequest {
    pub fn try_new(
        id: ClipboardRequestId,
        generation: ClipboardSnapshotGeneration,
        cause: ClipboardRequestCause,
        text: impl Into<String>,
    ) -> Result<Option<Self>, ClipboardRequestError> {
        let text = text.into();
        if text.is_empty() {
            return Ok(None);
        }
        if text.len() > MAX_CLIPBOARD_REQUEST_BYTES {
            return Err(ClipboardRequestError::CapacityExceeded {
                observed_bytes: text.len(),
                allowed_bytes: MAX_CLIPBOARD_REQUEST_BYTES,
            });
        }
        Ok(Some(Self {
            id,
            generation,
            cause,
            text,
        }))
    }

    pub const fn id(&self) -> ClipboardRequestId {
        self.id
    }

    pub const fn generation(&self) -> ClipboardSnapshotGeneration {
        self.generation
    }

    pub const fn cause(&self) -> ClipboardRequestCause {
        self.cause
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

/// Request validation failures. Payload content is never retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardRequestError {
    CapacityExceeded {
        observed_bytes: usize,
        allowed_bytes: usize,
    },
}

/// Content-free adapter diagnostic classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardDiagnostic {
    CapabilityUnavailable,
    PolicyDenied,
    ProcessFailed,
    WriterFailed,
    MalformedOutcome,
}

/// Later application message reporting execution of a clipboard request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipboardOutcomeMessage {
    pub request_id: ClipboardRequestId,
    pub generation: ClipboardSnapshotGeneration,
    pub outcome: ClipboardOutcome,
}

/// Typed adapter result. No outcome contains clipboard content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardOutcome {
    Accepted,
    Unsupported(ClipboardDiagnostic),
    Denied(ClipboardDiagnostic),
    Failed(ClipboardDiagnostic),
}

/// Whether an outcome belongs to the current immutable request snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardOutcomeDisposition {
    Current(ClipboardOutcome),
    Stale,
}

/// Matches a later result to the exact request without mutating selection state.
pub fn classify_clipboard_outcome(
    request: &ClipboardRequest,
    message: ClipboardOutcomeMessage,
) -> ClipboardOutcomeDisposition {
    if request.id == message.request_id && request.generation == message.generation {
        ClipboardOutcomeDisposition::Current(message.outcome)
    } else {
        ClipboardOutcomeDisposition::Stale
    }
}
