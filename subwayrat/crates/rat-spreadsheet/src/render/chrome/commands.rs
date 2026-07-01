//! Header command intent projection for spreadsheet chrome.

const DIAGNOSTIC_HEADER_TARGET_OUT_OF_BOUNDS: &str = "header target is outside the grid";
const DIAGNOSTIC_HEADER_RESIZE_TOO_NARROW: &str = "header resize width is too narrow";
const DIAGNOSTIC_UNSUPPORTED_HEADER_COMMAND: &str = "header command is unsupported";

/// Header command projected before an application shell mutates grid state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderCommand {
    Select,
    Resize { width_cells: u16 },
    InsertBefore,
    InsertAfter,
    Delete,
    Clear,
    Freeze,
    Unfreeze,
}

impl HeaderCommand {
    fn is_destructive(self) -> bool {
        matches!(
            self,
            Self::InsertBefore | Self::InsertAfter | Self::Delete | Self::Clear
        )
    }
}

/// Renderer-neutral request for projecting a row/column header command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderCommandRequest {
    pub kind: super::HeaderAffordanceKind,
    pub index: u64,
    pub command: HeaderCommand,
    pub allow_destructive: bool,
}

impl HeaderCommandRequest {
    #[must_use]
    pub fn new(kind: super::HeaderAffordanceKind, index: u64, command: HeaderCommand) -> Self {
        Self {
            kind,
            index,
            command,
            allow_destructive: true,
        }
    }

    #[must_use]
    pub fn without_destructive_support(mut self) -> Self {
        self.allow_destructive = false;
        self
    }
}

/// Typed header command intent emitted by projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderCommandIntent {
    pub kind: super::HeaderAffordanceKind,
    pub index: u64,
    pub command: HeaderCommand,
}

/// Result of projecting a row/column header command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderCommandProjection {
    pub intent: Option<HeaderCommandIntent>,
    pub diagnostic: Option<super::Diagnostic>,
}

pub(super) fn project(
    state: &super::super::model::SpreadsheetState,
    request: HeaderCommandRequest,
) -> HeaderCommandProjection {
    debug_assert!(state.grid.col_count() <= max_public_index());
    debug_assert!(state.grid.row_count() <= max_public_index());
    if !header_target_in_grid(state, request.kind, request.index) {
        return rejected(CommandIssue::TargetOutOfBounds);
    }
    if resize_is_too_narrow(request.command) {
        return rejected(CommandIssue::ResizeTooNarrow);
    }
    if command_is_unsupported(request) {
        return rejected(CommandIssue::Unsupported);
    }
    HeaderCommandProjection {
        intent: Some(HeaderCommandIntent {
            kind: request.kind,
            index: request.index,
            command: request.command,
        }),
        diagnostic: None,
    }
}

fn header_target_in_grid(
    state: &super::super::model::SpreadsheetState,
    kind: super::HeaderAffordanceKind,
    index: u64,
) -> bool {
    match kind {
        super::HeaderAffordanceKind::Column => index < u64_from_usize(state.grid.col_count()),
        super::HeaderAffordanceKind::Row => index < u64_from_usize(state.grid.row_count()),
    }
}

fn resize_is_too_narrow(command: HeaderCommand) -> bool {
    match command {
        HeaderCommand::Resize { width_cells } => width_cells < super::super::core::MIN_COLUMN_WIDTH,
        HeaderCommand::Select
        | HeaderCommand::InsertBefore
        | HeaderCommand::InsertAfter
        | HeaderCommand::Delete
        | HeaderCommand::Clear
        | HeaderCommand::Freeze
        | HeaderCommand::Unfreeze => false,
    }
}

fn command_is_unsupported(request: HeaderCommandRequest) -> bool {
    if matches!(request.command, HeaderCommand::Resize { .. })
        && request.kind != super::HeaderAffordanceKind::Column
    {
        return true;
    }
    request.command.is_destructive() && !request.allow_destructive
}

fn rejected(issue: CommandIssue) -> HeaderCommandProjection {
    HeaderCommandProjection {
        intent: None,
        diagnostic: Some(super::Diagnostic {
            code: issue.code(),
            message: issue.message(),
        }),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CommandIssue {
    TargetOutOfBounds,
    ResizeTooNarrow,
    Unsupported,
}

impl CommandIssue {
    fn code(self) -> super::DiagnosticCode {
        match self {
            Self::TargetOutOfBounds => super::DiagnosticCode::HeaderTargetOutOfBounds,
            Self::ResizeTooNarrow => super::DiagnosticCode::HeaderResizeTooNarrow,
            Self::Unsupported => super::DiagnosticCode::UnsupportedHeaderCommand,
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::TargetOutOfBounds => DIAGNOSTIC_HEADER_TARGET_OUT_OF_BOUNDS,
            Self::ResizeTooNarrow => DIAGNOSTIC_HEADER_RESIZE_TOO_NARROW,
            Self::Unsupported => DIAGNOSTIC_UNSUPPORTED_HEADER_COMMAND,
        }
    }
}

fn u64_from_usize(value: usize) -> u64 {
    match u64::try_from(value) {
        Ok(converted) => converted,
        Err(_) => u64::MAX,
    }
}

fn max_public_index() -> usize {
    usize::from(u16::MAX)
}
