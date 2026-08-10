//! Pure local spreadsheet interaction model.
//!
//! This module owns cursor, selection, draft, and pending-operation facts. It
//! does not own grid values, formulas, validators, history, renderer state,
//! callbacks, a system clipboard, persistence, or application authority.

use crate::{CellAddr, CellRange, ColumnCount, ColumnIndex, RowCount, RowIndex};

/// Maximum accepted edit draft size in bytes.
pub const MAX_DRAFT_BYTES: usize = 1_048_576;
/// Maximum accepted clipboard result size in bytes.
pub const MAX_CLIPBOARD_BYTES: usize = 8_388_608;
/// Maximum cells in one selected or proposed range.
pub const MAX_RANGE_CELLS: usize = 1_000_000;

/// Revision of caller-owned spreadsheet domain state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DomainRevision(u64);

impl DomainRevision {
    /// Creates a revision from its backing value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the backing value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Identity of one interaction request or domain proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProposalId(u64);

impl ProposalId {
    /// Returns the backing value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Bounded interaction policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpreadsheetInteractionPolicy {
    /// Maximum edit draft size in bytes.
    pub max_draft_bytes: usize,
    /// Maximum supplied clipboard content in bytes.
    pub max_clipboard_bytes: usize,
    /// Maximum cells in a range.
    pub max_range_cells: usize,
}

impl Default for SpreadsheetInteractionPolicy {
    fn default() -> Self {
        Self {
            max_draft_bytes: MAX_DRAFT_BYTES,
            max_clipboard_bytes: MAX_CLIPBOARD_BYTES,
            max_range_cells: MAX_RANGE_CELLS,
        }
    }
}

/// Source of an active edit draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditSource {
    /// Inline cell editor.
    Cell,
    /// Formula bar editor.
    FormulaBar,
}

/// Revision-bound edit draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditDraft {
    /// Cell that will receive a commit proposal.
    pub target: CellAddr,
    /// Raw caller-supplied cell text.
    pub text: String,
    /// UTF-8 byte cursor on a character boundary.
    pub cursor: usize,
    /// UI surface that owns text input.
    pub source: EditSource,
}

/// Kind of pending caller work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingKind {
    /// Domain validation and mutation for a proposal.
    Domain(DomainProposalKind),
    /// Application-owned clipboard read.
    ClipboardRead,
}

/// Revision-bound pending operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingOperation {
    /// Stable request identity.
    pub id: ProposalId,
    /// Domain revision observed when requested.
    pub revision: DomainRevision,
    /// Requested operation kind.
    pub kind: PendingKind,
}

/// Pure interaction state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpreadsheetInteraction {
    domain_revision: DomainRevision,
    columns: ColumnCount,
    rows: RowCount,
    cursor: CellAddr,
    anchor: Option<CellAddr>,
    edit: Option<EditDraft>,
    pending: Option<PendingOperation>,
    next_proposal_id: u64,
    policy: SpreadsheetInteractionPolicy,
}

impl SpreadsheetInteraction {
    /// Creates interaction state for non-empty domain dimensions.
    pub fn try_new(
        domain_revision: DomainRevision,
        columns: ColumnCount,
        rows: RowCount,
    ) -> Result<Self, SpreadsheetDiagnostic> {
        Self::with_policy(
            domain_revision,
            columns,
            rows,
            SpreadsheetInteractionPolicy::default(),
        )
    }

    /// Creates interaction state with explicit bounds.
    pub fn with_policy(
        domain_revision: DomainRevision,
        columns: ColumnCount,
        rows: RowCount,
        policy: SpreadsheetInteractionPolicy,
    ) -> Result<Self, SpreadsheetDiagnostic> {
        if columns.host() == 0 || rows.host() == 0 {
            return Err(SpreadsheetDiagnostic::MissingCell);
        }
        if policy.max_draft_bytes > MAX_DRAFT_BYTES
            || policy.max_clipboard_bytes > MAX_CLIPBOARD_BYTES
            || policy.max_range_cells > MAX_RANGE_CELLS
        {
            return Err(SpreadsheetDiagnostic::PolicyLimitExceeded);
        }
        Ok(Self {
            domain_revision,
            columns,
            rows,
            cursor: CellAddr::new(ColumnIndex::ZERO, RowIndex::ZERO),
            anchor: None,
            edit: None,
            pending: None,
            next_proposal_id: 1,
            policy,
        })
    }

    /// Current caller-owned domain revision.
    #[must_use]
    pub const fn domain_revision(&self) -> DomainRevision {
        self.domain_revision
    }

    /// Current typed cursor.
    #[must_use]
    pub const fn cursor(&self) -> CellAddr {
        self.cursor
    }

    /// Current normalized selection, if any.
    #[must_use]
    pub fn selection(&self) -> Option<CellRange> {
        self.anchor
            .map(|anchor| CellRange::new(anchor, self.cursor))
    }

    /// Current edit draft.
    #[must_use]
    pub const fn edit(&self) -> Option<&EditDraft> {
        self.edit.as_ref()
    }

    /// Current pending operation.
    #[must_use]
    pub const fn pending(&self) -> Option<&PendingOperation> {
        self.pending.as_ref()
    }

    /// Accepted domain dimensions.
    #[must_use]
    pub const fn dimensions(&self) -> (ColumnCount, RowCount) {
        (self.columns, self.rows)
    }
}

/// Logical cursor movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpreadsheetMove {
    /// One row up.
    Up,
    /// One row down.
    Down,
    /// One column left.
    Left,
    /// One column right.
    Right,
    /// First column on the current row.
    Home,
    /// Last column on the current row.
    End,
    /// First cell.
    HomeAll,
    /// Last cell in accepted dimensions.
    EndAll,
    /// Move by a typed visible row count.
    PageUp(RowCount),
    /// Move by a typed visible row count.
    PageDown(RowCount),
    /// Move right and wrap to the next row.
    Tab,
    /// Move left and wrap to the previous row.
    TabBack,
    /// Direct typed target.
    To(CellAddr),
}

/// Edit-buffer operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftMessage {
    /// Replace all draft text.
    SetText(String),
    /// Insert one character.
    Insert(char),
    /// Remove the previous character.
    Backspace,
    /// Remove the next character.
    Delete,
    /// Move one character left.
    CursorLeft,
    /// Move one character right.
    CursorRight,
}

/// Message payload. [`SpreadsheetMessage`] binds every payload to an observed
/// domain revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpreadsheetMessageKind {
    /// Navigate, optionally extending selection from the prior cursor.
    Navigate {
        /// Logical movement.
        movement: SpreadsheetMove,
        /// Preserve or create an anchor when true.
        extend_selection: bool,
    },
    /// Begin selection at the cursor.
    StartSelection,
    /// Clear the current selection.
    ClearSelection,
    /// Start cell or formula-bar editing with caller-supplied raw text.
    StartEdit {
        /// Raw accepted cell input.
        initial: String,
        /// Input surface.
        source: EditSource,
    },
    /// Change the formula-bar target while formula-bar editing is active.
    SetFormulaBarTarget {
        /// New typed target.
        target: CellAddr,
        /// Raw accepted input at the new target.
        initial: String,
    },
    /// Modify the active draft.
    Draft(DraftMessage),
    /// Return a typed cell mutation proposal.
    CommitEdit,
    /// Discard the draft.
    CancelEdit,
    /// Return a typed delete proposal for selection or cursor.
    Delete,
    /// Request bounded clipboard write data for selection or cursor.
    Copy,
    /// Request application-owned clipboard content.
    RequestPaste,
    /// Use explicitly supplied local clipboard content.
    PasteContent(String),
    /// Deliver an application-owned clipboard read result.
    ClipboardResult {
        /// Request identity.
        request: ProposalId,
        /// Clipboard result.
        result: ClipboardReadResult,
    },
    /// Return a typed undo proposal.
    Undo,
    /// Deliver a domain owner's atomic proposal result.
    DomainResult {
        /// Proposal identity.
        proposal: ProposalId,
        /// Result from current domain validation.
        result: DomainProposalResult,
    },
    /// Synchronize to caller-owned replacement dimensions and revision.
    SyncDomain {
        /// New accepted domain revision.
        revision: DomainRevision,
        /// New column count.
        columns: ColumnCount,
        /// New row count.
        rows: RowCount,
    },
    /// Cancel pending caller work without changing domain state.
    CancelPending,
}

/// Revision-bound typed message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpreadsheetMessage {
    /// Domain revision observed by the sender.
    pub expected_revision: DomainRevision,
    /// Message payload.
    pub kind: SpreadsheetMessageKind,
}

impl SpreadsheetMessage {
    /// Creates a revision-bound message.
    #[must_use]
    pub const fn new(expected_revision: DomainRevision, kind: SpreadsheetMessageKind) -> Self {
        Self {
            expected_revision,
            kind,
        }
    }
}

/// Domain proposal category retained in pending state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainProposalKind {
    /// Commit raw input to one cell.
    Commit,
    /// Delete a typed range.
    Delete,
    /// Paste supplied content at one origin.
    Paste,
    /// Apply current domain undo policy.
    Undo,
}

/// Typed proposal that cannot mutate domain state by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpreadsheetDomainProposal {
    /// Validate, parse, and commit raw cell input.
    CommitCell {
        /// Proposal identity.
        id: ProposalId,
        /// Expected domain revision.
        expected_revision: DomainRevision,
        /// Typed target.
        target: CellAddr,
        /// Raw input for validator and formula policy.
        input: String,
    },
    /// Delete a typed inclusive range.
    DeleteRange {
        /// Proposal identity.
        id: ProposalId,
        /// Expected domain revision.
        expected_revision: DomainRevision,
        /// Typed target range.
        range: CellRange,
    },
    /// Parse and paste bounded supplied content.
    Paste {
        /// Proposal identity.
        id: ProposalId,
        /// Expected domain revision.
        expected_revision: DomainRevision,
        /// Typed paste origin.
        origin: CellAddr,
        /// Caller-supplied content.
        content: String,
    },
    /// Apply caller-owned undo policy.
    Undo {
        /// Proposal identity.
        id: ProposalId,
        /// Expected domain revision.
        expected_revision: DomainRevision,
    },
}

/// Atomic domain owner result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainProposalResult {
    /// Proposal applied and produced this new revision.
    Applied {
        /// New domain revision.
        new_revision: DomainRevision,
    },
    /// Proposal was rejected without domain mutation.
    Rejected(DomainRejection),
}

/// Domain-owned rejection reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainRejection {
    /// Current domain validation rejected raw input.
    Validation,
    /// Formula parsing or dependency validation failed.
    Formula,
    /// Target was outside current domain bounds.
    Bounds,
    /// Current application policy rejected the mutation.
    Policy,
    /// Undo history was empty or unavailable.
    UndoUnavailable,
    /// Supplied clipboard content was malformed.
    MalformedClipboard,
}

/// Application-owned clipboard read outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardReadResult {
    /// Explicit supplied content.
    Content(String),
    /// Permission was denied.
    PermissionDenied,
    /// No clipboard mechanism is available.
    Unsupported,
    /// Clipboard content was malformed before delivery.
    Malformed,
}

/// Typed caller intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpreadsheetIntent {
    /// Ask the domain owner to validate and apply a proposal atomically.
    Domain(SpreadsheetDomainProposal),
    /// Ask the application to serialize current range data and write it.
    ClipboardWrite {
        /// Request identity.
        request: ProposalId,
        /// Expected domain revision.
        expected_revision: DomainRevision,
        /// Typed range to serialize.
        range: CellRange,
    },
    /// Ask the application for bounded clipboard content.
    ClipboardRead {
        /// Request identity.
        request: ProposalId,
        /// Expected domain revision.
        expected_revision: DomainRevision,
        /// Maximum accepted bytes.
        max_bytes: usize,
    },
}

/// Transition classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpreadsheetDisposition {
    /// Interaction state changed or a caller intent was produced.
    Accepted,
    /// Valid input produced no change or proposal.
    Ignored,
    /// Invalid input preserved all accepted interaction state.
    Rejected,
}

/// Deterministic interaction diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpreadsheetDiagnostic {
    /// Message observed a stale domain revision.
    StaleRevision {
        /// Revision supplied by the message.
        expected: DomainRevision,
        /// Current accepted revision.
        actual: DomainRevision,
    },
    /// Cursor, target, or range is outside accepted dimensions.
    MissingCell,
    /// Selection or proposal range exceeds policy.
    RangeLimitExceeded,
    /// Edit draft exceeds policy.
    DraftLimitExceeded,
    /// Message is invalid in the current edit phase.
    InvalidEditPhase,
    /// Message is invalid while another request is pending.
    PendingOperation,
    /// Result does not match pending identity or kind.
    MismatchedResult,
    /// Clipboard content exceeds policy.
    ClipboardLimitExceeded,
    /// Clipboard access failed.
    ClipboardUnavailable,
    /// Supplied clipboard content is malformed.
    MalformedClipboard,
    /// Domain owner rejected the proposal.
    DomainRejected(DomainRejection),
    /// New domain revision does not advance current accepted facts.
    InvalidDomainRevision,
    /// Proposal identity cannot advance.
    ProposalOverflow,
    /// Configured policy exceeds crate limits.
    PolicyLimitExceeded,
    /// Projection uses stale domain facts.
    StaleProjection,
}

/// Logical invalidation facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpreadsheetInvalidation {
    /// Cursor changed.
    Cursor,
    /// Selection changed.
    Selection,
    /// Edit draft changed.
    Edit,
    /// Pending work changed.
    Pending,
    /// Domain facts changed.
    Domain,
    /// Formula bar projection changed.
    FormulaBar,
    /// Renderer should derive new viewport facts.
    Renderer,
}

/// Result of one pure reducer call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpreadsheetTransition {
    /// Complete accepted interaction state after the message.
    pub interaction: SpreadsheetInteraction,
    /// Transition class.
    pub disposition: SpreadsheetDisposition,
    /// Deterministic diagnostics.
    pub diagnostics: Vec<SpreadsheetDiagnostic>,
    /// Caller-owned intents.
    pub intents: Vec<SpreadsheetIntent>,
    /// Logical invalidation.
    pub invalidation: Vec<SpreadsheetInvalidation>,
}

impl SpreadsheetTransition {
    fn accepted(
        interaction: SpreadsheetInteraction,
        intents: Vec<SpreadsheetIntent>,
        invalidation: Vec<SpreadsheetInvalidation>,
    ) -> Self {
        Self {
            interaction,
            disposition: SpreadsheetDisposition::Accepted,
            diagnostics: Vec::new(),
            intents,
            invalidation,
        }
    }

    fn ignored(interaction: &SpreadsheetInteraction) -> Self {
        Self {
            interaction: interaction.clone(),
            disposition: SpreadsheetDisposition::Ignored,
            diagnostics: Vec::new(),
            intents: Vec::new(),
            invalidation: Vec::new(),
        }
    }

    fn rejected(interaction: &SpreadsheetInteraction, diagnostic: SpreadsheetDiagnostic) -> Self {
        Self {
            interaction: interaction.clone(),
            disposition: SpreadsheetDisposition::Rejected,
            diagnostics: vec![diagnostic],
            intents: Vec::new(),
            invalidation: Vec::new(),
        }
    }
}

/// Applies one typed message without domain, renderer, clipboard, or
/// application effects.
#[must_use]
pub fn update_interaction(
    interaction: &SpreadsheetInteraction,
    message: SpreadsheetMessage,
) -> SpreadsheetTransition {
    if message.expected_revision != interaction.domain_revision {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::StaleRevision {
                expected: message.expected_revision,
                actual: interaction.domain_revision,
            },
        );
    }
    match message.kind {
        SpreadsheetMessageKind::Navigate {
            movement,
            extend_selection,
        } => navigate(interaction, movement, extend_selection),
        SpreadsheetMessageKind::StartSelection => start_selection(interaction),
        SpreadsheetMessageKind::ClearSelection => clear_selection(interaction),
        SpreadsheetMessageKind::StartEdit { initial, source } => {
            start_edit(interaction, initial, source)
        }
        SpreadsheetMessageKind::SetFormulaBarTarget { target, initial } => {
            set_formula_target(interaction, target, initial)
        }
        SpreadsheetMessageKind::Draft(message) => update_draft(interaction, message),
        SpreadsheetMessageKind::CommitEdit => propose_commit(interaction),
        SpreadsheetMessageKind::CancelEdit => cancel_edit(interaction),
        SpreadsheetMessageKind::Delete => propose_delete(interaction),
        SpreadsheetMessageKind::Copy => request_copy(interaction),
        SpreadsheetMessageKind::RequestPaste => request_paste(interaction),
        SpreadsheetMessageKind::PasteContent(content) => propose_paste(interaction, content),
        SpreadsheetMessageKind::ClipboardResult { request, result } => {
            consume_clipboard_result(interaction, request, result)
        }
        SpreadsheetMessageKind::Undo => propose_undo(interaction),
        SpreadsheetMessageKind::DomainResult { proposal, result } => {
            consume_domain_result(interaction, proposal, result)
        }
        SpreadsheetMessageKind::SyncDomain {
            revision,
            columns,
            rows,
        } => sync_domain(interaction, revision, columns, rows),
        SpreadsheetMessageKind::CancelPending => cancel_pending(interaction),
    }
}

fn in_bounds(interaction: &SpreadsheetInteraction, address: CellAddr) -> bool {
    address.column().is_within(interaction.columns) && address.row().is_within(interaction.rows)
}

fn ensure_available(interaction: &SpreadsheetInteraction) -> Result<(), SpreadsheetDiagnostic> {
    if interaction.pending.is_some() {
        Err(SpreadsheetDiagnostic::PendingOperation)
    } else {
        Ok(())
    }
}

fn navigate(
    interaction: &SpreadsheetInteraction,
    movement: SpreadsheetMove,
    extend_selection: bool,
) -> SpreadsheetTransition {
    if interaction.edit.is_some() {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    }
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    let mut candidate = interaction.clone();
    let previous = candidate.cursor;
    let next = match movement {
        SpreadsheetMove::Up => {
            previous.with_row(RowIndex::from_host(previous.row().host().saturating_sub(1)))
        }
        SpreadsheetMove::Down => previous.with_row(RowIndex::from_host(
            previous
                .row()
                .host()
                .saturating_add(1)
                .min(candidate.rows.host() - 1),
        )),
        SpreadsheetMove::Left => previous.with_column(ColumnIndex::from_host(
            previous.column().host().saturating_sub(1),
        )),
        SpreadsheetMove::Right => previous.with_column(ColumnIndex::from_host(
            previous
                .column()
                .host()
                .saturating_add(1)
                .min(candidate.columns.host() - 1),
        )),
        SpreadsheetMove::Home => previous.with_column(ColumnIndex::ZERO),
        SpreadsheetMove::End => {
            previous.with_column(ColumnIndex::from_host(candidate.columns.host() - 1))
        }
        SpreadsheetMove::HomeAll => CellAddr::new(ColumnIndex::ZERO, RowIndex::ZERO),
        SpreadsheetMove::EndAll => {
            CellAddr::from_host(candidate.columns.host() - 1, candidate.rows.host() - 1)
        }
        SpreadsheetMove::PageUp(rows) => previous.with_row(RowIndex::from_host(
            previous.row().host().saturating_sub(rows.host()),
        )),
        SpreadsheetMove::PageDown(rows) => previous.with_row(RowIndex::from_host(
            previous
                .row()
                .host()
                .saturating_add(rows.host())
                .min(candidate.rows.host() - 1),
        )),
        SpreadsheetMove::Tab if previous.column().host() + 1 < candidate.columns.host() => {
            previous.with_column(ColumnIndex::from_host(previous.column().host() + 1))
        }
        SpreadsheetMove::Tab if previous.row().host() + 1 < candidate.rows.host() => CellAddr::new(
            ColumnIndex::ZERO,
            RowIndex::from_host(previous.row().host() + 1),
        ),
        SpreadsheetMove::Tab => previous,
        SpreadsheetMove::TabBack if previous.column().host() > 0 => {
            previous.with_column(ColumnIndex::from_host(previous.column().host() - 1))
        }
        SpreadsheetMove::TabBack if previous.row().host() > 0 => {
            CellAddr::from_host(candidate.columns.host() - 1, previous.row().host() - 1)
        }
        SpreadsheetMove::TabBack => previous,
        SpreadsheetMove::To(target) => {
            if !in_bounds(&candidate, target) {
                return SpreadsheetTransition::rejected(
                    interaction,
                    SpreadsheetDiagnostic::MissingCell,
                );
            }
            target
        }
    };
    if next == previous && extend_selection == candidate.anchor.is_some() {
        return SpreadsheetTransition::ignored(interaction);
    }
    if extend_selection {
        candidate.anchor.get_or_insert(previous);
    } else {
        candidate.anchor = None;
    }
    candidate.cursor = next;
    if candidate.selection().is_some_and(|range| {
        range_cell_count(range).is_none_or(|count| count > candidate.policy.max_range_cells)
    }) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::RangeLimitExceeded,
        );
    }
    SpreadsheetTransition::accepted(
        candidate,
        Vec::new(),
        vec![
            SpreadsheetInvalidation::Cursor,
            SpreadsheetInvalidation::Selection,
            SpreadsheetInvalidation::FormulaBar,
            SpreadsheetInvalidation::Renderer,
        ],
    )
}

fn start_selection(interaction: &SpreadsheetInteraction) -> SpreadsheetTransition {
    if interaction.edit.is_some() {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    }
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    if interaction.anchor.is_some() {
        return SpreadsheetTransition::ignored(interaction);
    }
    let mut candidate = interaction.clone();
    candidate.anchor = Some(candidate.cursor);
    SpreadsheetTransition::accepted(
        candidate,
        Vec::new(),
        vec![SpreadsheetInvalidation::Selection],
    )
}

fn clear_selection(interaction: &SpreadsheetInteraction) -> SpreadsheetTransition {
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    if interaction.anchor.is_none() {
        return SpreadsheetTransition::ignored(interaction);
    }
    let mut candidate = interaction.clone();
    candidate.anchor = None;
    SpreadsheetTransition::accepted(
        candidate,
        Vec::new(),
        vec![SpreadsheetInvalidation::Selection],
    )
}

fn valid_bounded_text(text: &str, maximum: usize) -> bool {
    text.len() <= maximum && !text.contains('\0')
}

fn start_edit(
    interaction: &SpreadsheetInteraction,
    initial: String,
    source: EditSource,
) -> SpreadsheetTransition {
    if interaction.edit.is_some() {
        return SpreadsheetTransition::ignored(interaction);
    }
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    if !valid_bounded_text(&initial, interaction.policy.max_draft_bytes) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::DraftLimitExceeded,
        );
    }
    let mut candidate = interaction.clone();
    candidate.anchor = None;
    candidate.edit = Some(EditDraft {
        target: candidate.cursor,
        cursor: initial.len(),
        text: initial,
        source,
    });
    SpreadsheetTransition::accepted(
        candidate,
        Vec::new(),
        vec![
            SpreadsheetInvalidation::Edit,
            SpreadsheetInvalidation::Selection,
            SpreadsheetInvalidation::FormulaBar,
        ],
    )
}

fn set_formula_target(
    interaction: &SpreadsheetInteraction,
    target: CellAddr,
    initial: String,
) -> SpreadsheetTransition {
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    let Some(edit) = interaction.edit.as_ref() else {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    };
    if edit.source != EditSource::FormulaBar {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    }
    if !in_bounds(interaction, target) {
        return SpreadsheetTransition::rejected(interaction, SpreadsheetDiagnostic::MissingCell);
    }
    if !valid_bounded_text(&initial, interaction.policy.max_draft_bytes) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::DraftLimitExceeded,
        );
    }
    let mut candidate = interaction.clone();
    candidate.cursor = target;
    candidate.anchor = None;
    candidate.edit = Some(EditDraft {
        target,
        cursor: initial.len(),
        text: initial,
        source: EditSource::FormulaBar,
    });
    SpreadsheetTransition::accepted(
        candidate,
        Vec::new(),
        vec![
            SpreadsheetInvalidation::Cursor,
            SpreadsheetInvalidation::Selection,
            SpreadsheetInvalidation::Edit,
            SpreadsheetInvalidation::FormulaBar,
        ],
    )
}

fn update_draft(
    interaction: &SpreadsheetInteraction,
    message: DraftMessage,
) -> SpreadsheetTransition {
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    let Some(current) = interaction.edit.as_ref() else {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    };
    let mut draft = current.clone();
    match message {
        DraftMessage::SetText(text) => {
            if !valid_bounded_text(&text, interaction.policy.max_draft_bytes) {
                return SpreadsheetTransition::rejected(
                    interaction,
                    SpreadsheetDiagnostic::DraftLimitExceeded,
                );
            }
            draft.cursor = text.len();
            draft.text = text;
        }
        DraftMessage::Insert(character) => {
            if draft.text.len().saturating_add(character.len_utf8())
                > interaction.policy.max_draft_bytes
            {
                return SpreadsheetTransition::rejected(
                    interaction,
                    SpreadsheetDiagnostic::DraftLimitExceeded,
                );
            }
            draft.text.insert(draft.cursor, character);
            draft.cursor += character.len_utf8();
        }
        DraftMessage::Backspace if draft.cursor > 0 => {
            let previous = previous_boundary(&draft.text, draft.cursor);
            draft.text.drain(previous..draft.cursor);
            draft.cursor = previous;
        }
        DraftMessage::Backspace => return SpreadsheetTransition::ignored(interaction),
        DraftMessage::Delete if draft.cursor < draft.text.len() => {
            let next = next_boundary(&draft.text, draft.cursor);
            draft.text.drain(draft.cursor..next);
        }
        DraftMessage::Delete => return SpreadsheetTransition::ignored(interaction),
        DraftMessage::CursorLeft if draft.cursor > 0 => {
            draft.cursor = previous_boundary(&draft.text, draft.cursor);
        }
        DraftMessage::CursorLeft => return SpreadsheetTransition::ignored(interaction),
        DraftMessage::CursorRight if draft.cursor < draft.text.len() => {
            draft.cursor = next_boundary(&draft.text, draft.cursor);
        }
        DraftMessage::CursorRight => return SpreadsheetTransition::ignored(interaction),
    }
    let mut candidate = interaction.clone();
    candidate.edit = Some(draft);
    SpreadsheetTransition::accepted(
        candidate,
        Vec::new(),
        vec![
            SpreadsheetInvalidation::Edit,
            SpreadsheetInvalidation::FormulaBar,
        ],
    )
}

fn previous_boundary(text: &str, cursor: usize) -> usize {
    text[..cursor]
        .char_indices()
        .next_back()
        .map_or(0, |(index, _)| index)
}

fn next_boundary(text: &str, cursor: usize) -> usize {
    text[cursor..]
        .char_indices()
        .nth(1)
        .map_or(text.len(), |(index, _)| cursor + index)
}

fn next_id(candidate: &mut SpreadsheetInteraction) -> Result<ProposalId, SpreadsheetDiagnostic> {
    let id = ProposalId(candidate.next_proposal_id);
    candidate.next_proposal_id = candidate
        .next_proposal_id
        .checked_add(1)
        .ok_or(SpreadsheetDiagnostic::ProposalOverflow)?;
    Ok(id)
}

fn set_pending_domain(
    candidate: &mut SpreadsheetInteraction,
    id: ProposalId,
    kind: DomainProposalKind,
) {
    candidate.pending = Some(PendingOperation {
        id,
        revision: candidate.domain_revision,
        kind: PendingKind::Domain(kind),
    });
}

fn propose_commit(interaction: &SpreadsheetInteraction) -> SpreadsheetTransition {
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    let Some(edit) = interaction.edit.as_ref() else {
        return SpreadsheetTransition::ignored(interaction);
    };
    let mut candidate = interaction.clone();
    let id = match next_id(&mut candidate) {
        Ok(id) => id,
        Err(diagnostic) => return SpreadsheetTransition::rejected(interaction, diagnostic),
    };
    set_pending_domain(&mut candidate, id, DomainProposalKind::Commit);
    SpreadsheetTransition::accepted(
        candidate,
        vec![SpreadsheetIntent::Domain(
            SpreadsheetDomainProposal::CommitCell {
                id,
                expected_revision: interaction.domain_revision,
                target: edit.target,
                input: edit.text.clone(),
            },
        )],
        vec![SpreadsheetInvalidation::Pending],
    )
}

fn cancel_edit(interaction: &SpreadsheetInteraction) -> SpreadsheetTransition {
    if interaction.edit.is_none() {
        return SpreadsheetTransition::ignored(interaction);
    }
    if interaction.pending.is_some() {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::PendingOperation,
        );
    }
    let mut candidate = interaction.clone();
    candidate.edit = None;
    SpreadsheetTransition::accepted(
        candidate,
        Vec::new(),
        vec![
            SpreadsheetInvalidation::Edit,
            SpreadsheetInvalidation::FormulaBar,
        ],
    )
}

fn selected_or_cursor_range(interaction: &SpreadsheetInteraction) -> CellRange {
    interaction
        .selection()
        .unwrap_or_else(|| CellRange::new(interaction.cursor, interaction.cursor))
}

fn range_cell_count(range: CellRange) -> Option<usize> {
    let columns = range
        .end()
        .column()
        .host()
        .checked_sub(range.start().column().host())?
        .checked_add(1)?;
    let rows = range
        .end()
        .row()
        .host()
        .checked_sub(range.start().row().host())?
        .checked_add(1)?;
    columns.checked_mul(rows)
}

fn propose_delete(interaction: &SpreadsheetInteraction) -> SpreadsheetTransition {
    if interaction.edit.is_some() {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    }
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    let range = selected_or_cursor_range(interaction);
    if range_cell_count(range).is_none_or(|count| count > interaction.policy.max_range_cells) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::RangeLimitExceeded,
        );
    }
    let mut candidate = interaction.clone();
    let id = match next_id(&mut candidate) {
        Ok(id) => id,
        Err(diagnostic) => return SpreadsheetTransition::rejected(interaction, diagnostic),
    };
    set_pending_domain(&mut candidate, id, DomainProposalKind::Delete);
    SpreadsheetTransition::accepted(
        candidate,
        vec![SpreadsheetIntent::Domain(
            SpreadsheetDomainProposal::DeleteRange {
                id,
                expected_revision: interaction.domain_revision,
                range,
            },
        )],
        vec![SpreadsheetInvalidation::Pending],
    )
}

fn request_copy(interaction: &SpreadsheetInteraction) -> SpreadsheetTransition {
    if interaction.edit.is_some() {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    }
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    let range = selected_or_cursor_range(interaction);
    if range_cell_count(range).is_none_or(|count| count > interaction.policy.max_range_cells) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::RangeLimitExceeded,
        );
    }
    let mut candidate = interaction.clone();
    let request = match next_id(&mut candidate) {
        Ok(id) => id,
        Err(diagnostic) => return SpreadsheetTransition::rejected(interaction, diagnostic),
    };
    SpreadsheetTransition::accepted(
        candidate,
        vec![SpreadsheetIntent::ClipboardWrite {
            request,
            expected_revision: interaction.domain_revision,
            range,
        }],
        Vec::new(),
    )
}

fn request_paste(interaction: &SpreadsheetInteraction) -> SpreadsheetTransition {
    if interaction.edit.is_some() {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    }
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    let mut candidate = interaction.clone();
    let request = match next_id(&mut candidate) {
        Ok(id) => id,
        Err(diagnostic) => return SpreadsheetTransition::rejected(interaction, diagnostic),
    };
    candidate.pending = Some(PendingOperation {
        id: request,
        revision: candidate.domain_revision,
        kind: PendingKind::ClipboardRead,
    });
    SpreadsheetTransition::accepted(
        candidate,
        vec![SpreadsheetIntent::ClipboardRead {
            request,
            expected_revision: interaction.domain_revision,
            max_bytes: interaction.policy.max_clipboard_bytes,
        }],
        vec![SpreadsheetInvalidation::Pending],
    )
}

fn propose_paste(interaction: &SpreadsheetInteraction, content: String) -> SpreadsheetTransition {
    if interaction.edit.is_some() {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    }
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    if !valid_bounded_text(&content, interaction.policy.max_clipboard_bytes) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::ClipboardLimitExceeded,
        );
    }
    if malformed_tabular_content(&content) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::MalformedClipboard,
        );
    }
    let mut candidate = interaction.clone();
    let id = match next_id(&mut candidate) {
        Ok(id) => id,
        Err(diagnostic) => return SpreadsheetTransition::rejected(interaction, diagnostic),
    };
    set_pending_domain(&mut candidate, id, DomainProposalKind::Paste);
    SpreadsheetTransition::accepted(
        candidate,
        vec![SpreadsheetIntent::Domain(
            SpreadsheetDomainProposal::Paste {
                id,
                expected_revision: interaction.domain_revision,
                origin: interaction.cursor,
                content,
            },
        )],
        vec![SpreadsheetInvalidation::Pending],
    )
}

fn malformed_tabular_content(content: &str) -> bool {
    content.contains('\0') || content.contains('\r')
}

fn consume_clipboard_result(
    interaction: &SpreadsheetInteraction,
    request: ProposalId,
    result: ClipboardReadResult,
) -> SpreadsheetTransition {
    let Some(pending) = interaction.pending.as_ref() else {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::MismatchedResult,
        );
    };
    if pending.id != request || pending.kind != PendingKind::ClipboardRead {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::MismatchedResult,
        );
    }
    let content = match result {
        ClipboardReadResult::Content(content) => content,
        ClipboardReadResult::PermissionDenied | ClipboardReadResult::Unsupported => {
            return SpreadsheetTransition::rejected(
                interaction,
                SpreadsheetDiagnostic::ClipboardUnavailable,
            );
        }
        ClipboardReadResult::Malformed => {
            return SpreadsheetTransition::rejected(
                interaction,
                SpreadsheetDiagnostic::MalformedClipboard,
            );
        }
    };
    if !valid_bounded_text(&content, interaction.policy.max_clipboard_bytes) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::ClipboardLimitExceeded,
        );
    }
    if malformed_tabular_content(&content) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::MalformedClipboard,
        );
    }
    let mut candidate = interaction.clone();
    candidate.pending = Some(PendingOperation {
        id: request,
        revision: candidate.domain_revision,
        kind: PendingKind::Domain(DomainProposalKind::Paste),
    });
    SpreadsheetTransition::accepted(
        candidate,
        vec![SpreadsheetIntent::Domain(
            SpreadsheetDomainProposal::Paste {
                id: request,
                expected_revision: interaction.domain_revision,
                origin: interaction.cursor,
                content,
            },
        )],
        vec![SpreadsheetInvalidation::Pending],
    )
}

fn propose_undo(interaction: &SpreadsheetInteraction) -> SpreadsheetTransition {
    if interaction.edit.is_some() {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidEditPhase,
        );
    }
    if let Err(diagnostic) = ensure_available(interaction) {
        return SpreadsheetTransition::rejected(interaction, diagnostic);
    }
    let mut candidate = interaction.clone();
    let id = match next_id(&mut candidate) {
        Ok(id) => id,
        Err(diagnostic) => return SpreadsheetTransition::rejected(interaction, diagnostic),
    };
    set_pending_domain(&mut candidate, id, DomainProposalKind::Undo);
    SpreadsheetTransition::accepted(
        candidate,
        vec![SpreadsheetIntent::Domain(SpreadsheetDomainProposal::Undo {
            id,
            expected_revision: interaction.domain_revision,
        })],
        vec![SpreadsheetInvalidation::Pending],
    )
}

fn consume_domain_result(
    interaction: &SpreadsheetInteraction,
    proposal: ProposalId,
    result: DomainProposalResult,
) -> SpreadsheetTransition {
    let Some(pending) = interaction.pending.as_ref() else {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::MismatchedResult,
        );
    };
    if pending.id != proposal || !matches!(pending.kind, PendingKind::Domain(_)) {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::MismatchedResult,
        );
    }
    match result {
        DomainProposalResult::Rejected(reason) => SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::DomainRejected(reason),
        ),
        DomainProposalResult::Applied { new_revision }
            if new_revision <= interaction.domain_revision =>
        {
            SpreadsheetTransition::rejected(
                interaction,
                SpreadsheetDiagnostic::InvalidDomainRevision,
            )
        }
        DomainProposalResult::Applied { new_revision } => {
            let mut candidate = interaction.clone();
            candidate.domain_revision = new_revision;
            candidate.pending = None;
            if matches!(
                pending.kind,
                PendingKind::Domain(DomainProposalKind::Commit)
            ) {
                candidate.edit = None;
            }
            SpreadsheetTransition::accepted(
                candidate,
                Vec::new(),
                vec![
                    SpreadsheetInvalidation::Domain,
                    SpreadsheetInvalidation::Pending,
                    SpreadsheetInvalidation::Edit,
                    SpreadsheetInvalidation::FormulaBar,
                    SpreadsheetInvalidation::Renderer,
                ],
            )
        }
    }
}

fn sync_domain(
    interaction: &SpreadsheetInteraction,
    revision: DomainRevision,
    columns: ColumnCount,
    rows: RowCount,
) -> SpreadsheetTransition {
    if revision < interaction.domain_revision {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::InvalidDomainRevision,
        );
    }
    if columns.host() == 0 || rows.host() == 0 {
        return SpreadsheetTransition::rejected(interaction, SpreadsheetDiagnostic::MissingCell);
    }
    if interaction.pending.is_some() || interaction.edit.is_some() {
        return SpreadsheetTransition::rejected(
            interaction,
            SpreadsheetDiagnostic::PendingOperation,
        );
    }
    if revision == interaction.domain_revision
        && columns == interaction.columns
        && rows == interaction.rows
    {
        return SpreadsheetTransition::ignored(interaction);
    }
    let mut candidate = interaction.clone();
    candidate.domain_revision = revision;
    candidate.columns = columns;
    candidate.rows = rows;
    candidate.cursor = CellAddr::new(
        ColumnIndex::from_host(candidate.cursor.column().host().min(columns.host() - 1)),
        RowIndex::from_host(candidate.cursor.row().host().min(rows.host() - 1)),
    );
    candidate.anchor = candidate
        .anchor
        .filter(|address| in_bounds(&candidate, *address));
    SpreadsheetTransition::accepted(
        candidate,
        Vec::new(),
        vec![
            SpreadsheetInvalidation::Domain,
            SpreadsheetInvalidation::Cursor,
            SpreadsheetInvalidation::Selection,
            SpreadsheetInvalidation::FormulaBar,
            SpreadsheetInvalidation::Renderer,
        ],
    )
}

fn cancel_pending(interaction: &SpreadsheetInteraction) -> SpreadsheetTransition {
    if interaction.pending.is_none() {
        return SpreadsheetTransition::ignored(interaction);
    }
    let mut candidate = interaction.clone();
    candidate.pending = None;
    SpreadsheetTransition::accepted(
        candidate,
        Vec::new(),
        vec![SpreadsheetInvalidation::Pending],
    )
}

/// Caller-supplied domain facts needed by immutable projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpreadsheetDomainFacts {
    /// Domain revision represented by these facts.
    pub revision: DomainRevision,
    /// Raw current cell input when there is no interaction draft.
    pub active_raw_input: String,
    /// Whether current domain history can accept undo.
    pub can_undo: bool,
}

/// Logical actions exposed to renderers and replay tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpreadsheetEligibleAction {
    /// Navigation is available.
    Navigate,
    /// Editing is available.
    Edit,
    /// Current draft can propose commit.
    Commit,
    /// Current draft can be cancelled.
    Cancel,
    /// Selection or cursor can be copied.
    Copy,
    /// Clipboard paste can be requested.
    Paste,
    /// Selection or cursor can propose delete.
    Delete,
    /// Domain history can propose undo.
    Undo,
}

/// Immutable semantic projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpreadsheetInteractionProjection {
    /// Accepted domain revision.
    pub domain_revision: DomainRevision,
    /// Typed cursor.
    pub cursor: CellAddr,
    /// Typed normalized selection.
    pub selection: Option<CellRange>,
    /// Active edit draft.
    pub edit: Option<EditDraft>,
    /// Pending operation identity.
    pub pending: Option<PendingOperation>,
    /// Formula-bar target.
    pub formula_bar_target: CellAddr,
    /// Formula-bar raw text.
    pub formula_bar_text: String,
    /// Eligible logical actions.
    pub eligible_actions: Vec<SpreadsheetEligibleAction>,
    /// Projection diagnostics.
    pub diagnostics: Vec<SpreadsheetDiagnostic>,
    /// Logical invalidation represented by projection.
    pub invalidation: Vec<SpreadsheetInvalidation>,
}

/// Projects accepted interaction and caller-supplied domain facts without a
/// frame, geometry, callback, hit map, clipboard, or mutation.
#[must_use]
pub fn project_interaction(
    interaction: &SpreadsheetInteraction,
    domain: &SpreadsheetDomainFacts,
) -> SpreadsheetInteractionProjection {
    let stale = domain.revision != interaction.domain_revision;
    let mut eligible_actions = Vec::new();
    if interaction.pending.is_none() {
        if interaction.edit.is_some() {
            eligible_actions.extend([
                SpreadsheetEligibleAction::Commit,
                SpreadsheetEligibleAction::Cancel,
            ]);
        } else {
            eligible_actions.extend([
                SpreadsheetEligibleAction::Navigate,
                SpreadsheetEligibleAction::Edit,
                SpreadsheetEligibleAction::Copy,
                SpreadsheetEligibleAction::Paste,
                SpreadsheetEligibleAction::Delete,
            ]);
            if domain.can_undo && !stale {
                eligible_actions.push(SpreadsheetEligibleAction::Undo);
            }
        }
    }
    let formula_bar_text = interaction
        .edit
        .as_ref()
        .map_or_else(|| domain.active_raw_input.clone(), |edit| edit.text.clone());
    SpreadsheetInteractionProjection {
        domain_revision: interaction.domain_revision,
        cursor: interaction.cursor,
        selection: interaction.selection(),
        edit: interaction.edit.clone(),
        pending: interaction.pending.clone(),
        formula_bar_target: interaction
            .edit
            .as_ref()
            .map_or(interaction.cursor, |edit| edit.target),
        formula_bar_text,
        eligible_actions,
        diagnostics: stale
            .then_some(SpreadsheetDiagnostic::StaleProjection)
            .into_iter()
            .collect(),
        invalidation: vec![SpreadsheetInvalidation::Renderer],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(value: u64) -> (ColumnCount, RowCount) {
        (
            ColumnCount::try_from(value).unwrap(),
            RowCount::try_from(value).unwrap(),
        )
    }

    fn model() -> SpreadsheetInteraction {
        let (columns, rows) = count(4);
        SpreadsheetInteraction::try_new(DomainRevision::new(1), columns, rows).unwrap()
    }

    fn message(kind: SpreadsheetMessageKind) -> SpreadsheetMessage {
        SpreadsheetMessage::new(DomainRevision::new(1), kind)
    }

    fn accepted(
        interaction: &SpreadsheetInteraction,
        kind: SpreadsheetMessageKind,
    ) -> SpreadsheetInteraction {
        let transition = update_interaction(interaction, message(kind));
        assert_eq!(transition.disposition, SpreadsheetDisposition::Accepted);
        transition.interaction
    }

    #[test]
    fn valid_model_uses_typed_coordinates_and_rejects_empty_domain() {
        let model = model();
        assert_eq!(model.cursor(), CellAddr::from_zero_based_u64(0, 0).unwrap());
        assert_eq!(
            SpreadsheetInteraction::try_new(
                DomainRevision::new(0),
                ColumnCount::ZERO,
                RowCount::ZERO
            ),
            Err(SpreadsheetDiagnostic::MissingCell)
        );
    }

    #[test]
    fn navigation_selection_and_missing_target_are_classified() {
        let model = model();
        let moved = accepted(
            &model,
            SpreadsheetMessageKind::Navigate {
                movement: SpreadsheetMove::Right,
                extend_selection: true,
            },
        );
        assert_eq!(moved.cursor(), CellAddr::from_zero_based_u64(1, 0).unwrap());
        assert_eq!(
            moved.selection(),
            Some(CellRange::new(
                CellAddr::from_zero_based_u64(0, 0).unwrap(),
                CellAddr::from_zero_based_u64(1, 0).unwrap()
            ))
        );
        let rejected = update_interaction(
            &moved,
            message(SpreadsheetMessageKind::Navigate {
                movement: SpreadsheetMove::To(CellAddr::from_zero_based_u64(99, 99).unwrap()),
                extend_selection: false,
            }),
        );
        assert_eq!(rejected.disposition, SpreadsheetDisposition::Rejected);
        assert_eq!(rejected.interaction, moved);
    }

    #[test]
    fn stale_message_preserves_complete_interaction() {
        let model = model();
        let transition = update_interaction(
            &model,
            SpreadsheetMessage::new(
                DomainRevision::new(0),
                SpreadsheetMessageKind::StartSelection,
            ),
        );
        assert_eq!(transition.disposition, SpreadsheetDisposition::Rejected);
        assert_eq!(transition.interaction, model);
        assert!(matches!(
            transition.diagnostics.as_slice(),
            [SpreadsheetDiagnostic::StaleRevision { .. }]
        ));
    }

    #[test]
    fn edit_commit_is_a_revision_bound_proposal() {
        let model = accepted(
            &model(),
            SpreadsheetMessageKind::StartEdit {
                initial: "1".into(),
                source: EditSource::Cell,
            },
        );
        let model = accepted(
            &model,
            SpreadsheetMessageKind::Draft(DraftMessage::Insert('0')),
        );
        let transition = update_interaction(&model, message(SpreadsheetMessageKind::CommitEdit));
        assert_eq!(transition.disposition, SpreadsheetDisposition::Accepted);
        assert_eq!(transition.intents.len(), 1);
        assert_eq!(transition.interaction.edit().unwrap().text, "10");
        assert!(matches!(
            transition.intents.as_slice(),
            [SpreadsheetIntent::Domain(SpreadsheetDomainProposal::CommitCell {
                expected_revision: DomainRevision(1),
                input,
                ..
            })] if input == "10"
        ));
    }

    #[test]
    fn applied_result_advances_revision_and_closes_edit() {
        let editing = accepted(
            &model(),
            SpreadsheetMessageKind::StartEdit {
                initial: "=A1".into(),
                source: EditSource::FormulaBar,
            },
        );
        let proposed = update_interaction(&editing, message(SpreadsheetMessageKind::CommitEdit));
        let proposal = proposed.interaction.pending().unwrap().id;
        let applied = update_interaction(
            &proposed.interaction,
            SpreadsheetMessage::new(
                DomainRevision::new(1),
                SpreadsheetMessageKind::DomainResult {
                    proposal,
                    result: DomainProposalResult::Applied {
                        new_revision: DomainRevision::new(2),
                    },
                },
            ),
        );
        assert_eq!(applied.disposition, SpreadsheetDisposition::Accepted);
        assert_eq!(
            applied.interaction.domain_revision(),
            DomainRevision::new(2)
        );
        assert!(applied.interaction.edit().is_none());
        assert!(applied.interaction.pending().is_none());
    }

    #[test]
    fn rejected_and_mismatched_results_preserve_state() {
        let proposed = update_interaction(&model(), message(SpreadsheetMessageKind::Delete));
        let proposal = proposed.interaction.pending().unwrap().id;
        let rejected = update_interaction(
            &proposed.interaction,
            message(SpreadsheetMessageKind::DomainResult {
                proposal,
                result: DomainProposalResult::Rejected(DomainRejection::Validation),
            }),
        );
        assert_eq!(rejected.disposition, SpreadsheetDisposition::Rejected);
        assert_eq!(rejected.interaction, proposed.interaction);
        let mismatch = update_interaction(
            &proposed.interaction,
            message(SpreadsheetMessageKind::DomainResult {
                proposal: ProposalId(99),
                result: DomainProposalResult::Applied {
                    new_revision: DomainRevision::new(2),
                },
            }),
        );
        assert_eq!(mismatch.interaction, proposed.interaction);
        assert_eq!(
            mismatch.diagnostics,
            vec![SpreadsheetDiagnostic::MismatchedResult]
        );
    }

    #[test]
    fn delete_paste_and_undo_never_mutate_domain() {
        for kind in [
            SpreadsheetMessageKind::Delete,
            SpreadsheetMessageKind::PasteContent("a\tb".into()),
            SpreadsheetMessageKind::Undo,
        ] {
            let transition = update_interaction(&model(), message(kind));
            assert_eq!(transition.disposition, SpreadsheetDisposition::Accepted);
            assert_eq!(transition.intents.len(), 1);
            assert_eq!(
                transition.interaction.domain_revision(),
                DomainRevision::new(1)
            );
        }
    }

    #[test]
    fn clipboard_read_is_bounded_revision_bound_and_fail_closed() {
        let requested = update_interaction(&model(), message(SpreadsheetMessageKind::RequestPaste));
        let request = requested.interaction.pending().unwrap().id;
        assert!(matches!(
            requested.intents.as_slice(),
            [SpreadsheetIntent::ClipboardRead {
                expected_revision: DomainRevision(1),
                ..
            }]
        ));
        let denied = update_interaction(
            &requested.interaction,
            message(SpreadsheetMessageKind::ClipboardResult {
                request,
                result: ClipboardReadResult::PermissionDenied,
            }),
        );
        assert_eq!(denied.disposition, SpreadsheetDisposition::Rejected);
        assert_eq!(denied.interaction, requested.interaction);
        let supplied = update_interaction(
            &requested.interaction,
            message(SpreadsheetMessageKind::ClipboardResult {
                request,
                result: ClipboardReadResult::Content("a\tb".into()),
            }),
        );
        assert_eq!(supplied.disposition, SpreadsheetDisposition::Accepted);
        assert!(matches!(
            supplied.intents.as_slice(),
            [SpreadsheetIntent::Domain(
                SpreadsheetDomainProposal::Paste { .. }
            )]
        ));
    }

    #[test]
    fn oversized_and_malformed_clipboard_results_preserve_state() {
        let policy = SpreadsheetInteractionPolicy {
            max_clipboard_bytes: 3,
            ..SpreadsheetInteractionPolicy::default()
        };
        let (columns, rows) = count(2);
        let model =
            SpreadsheetInteraction::with_policy(DomainRevision::new(1), columns, rows, policy)
                .unwrap();
        for content in ["four".to_string(), "a\rb".to_string()] {
            let transition = update_interaction(
                &model,
                message(SpreadsheetMessageKind::PasteContent(content)),
            );
            assert_eq!(transition.disposition, SpreadsheetDisposition::Rejected);
            assert_eq!(transition.interaction, model);
        }
    }

    #[test]
    fn formula_bar_target_and_cancel_are_explicit() {
        let model = accepted(
            &model(),
            SpreadsheetMessageKind::StartEdit {
                initial: "old".into(),
                source: EditSource::FormulaBar,
            },
        );
        let target = CellAddr::from_zero_based_u64(2, 2).unwrap();
        let model = accepted(
            &model,
            SpreadsheetMessageKind::SetFormulaBarTarget {
                target,
                initial: "=A1".into(),
            },
        );
        assert_eq!(model.cursor(), target);
        assert_eq!(model.edit().unwrap().target, target);
        let cancelled = accepted(&model, SpreadsheetMessageKind::CancelEdit);
        assert!(cancelled.edit().is_none());
    }

    #[test]
    fn draft_and_selection_bounds_preserve_previous_state() {
        let policy = SpreadsheetInteractionPolicy {
            max_draft_bytes: 3,
            max_range_cells: 2,
            ..SpreadsheetInteractionPolicy::default()
        };
        let (columns, rows) = count(4);
        let model =
            SpreadsheetInteraction::with_policy(DomainRevision::new(1), columns, rows, policy)
                .unwrap();
        let draft = update_interaction(
            &model,
            message(SpreadsheetMessageKind::StartEdit {
                initial: "four".into(),
                source: EditSource::Cell,
            }),
        );
        assert_eq!(draft.disposition, SpreadsheetDisposition::Rejected);
        assert_eq!(draft.interaction, model);

        let selected = accepted(
            &model,
            SpreadsheetMessageKind::Navigate {
                movement: SpreadsheetMove::Right,
                extend_selection: true,
            },
        );
        let excessive = update_interaction(
            &selected,
            message(SpreadsheetMessageKind::Navigate {
                movement: SpreadsheetMove::Right,
                extend_selection: true,
            }),
        );
        assert_eq!(excessive.disposition, SpreadsheetDisposition::Rejected);
        assert_eq!(excessive.interaction, selected);
    }

    #[test]
    fn pending_work_freezes_interaction_until_cancelled() {
        let proposed = update_interaction(&model(), message(SpreadsheetMessageKind::Delete));
        let frozen = update_interaction(
            &proposed.interaction,
            message(SpreadsheetMessageKind::StartSelection),
        );
        assert_eq!(frozen.disposition, SpreadsheetDisposition::Rejected);
        assert_eq!(frozen.interaction, proposed.interaction);
        let cancelled = update_interaction(
            &proposed.interaction,
            message(SpreadsheetMessageKind::CancelPending),
        );
        assert_eq!(cancelled.disposition, SpreadsheetDisposition::Accepted);
        assert!(cancelled.interaction.pending().is_none());
    }

    #[test]
    fn utf8_draft_cursor_remains_on_boundaries() {
        let model = accepted(
            &model(),
            SpreadsheetMessageKind::StartEdit {
                initial: String::new(),
                source: EditSource::Cell,
            },
        );
        let model = accepted(
            &model,
            SpreadsheetMessageKind::Draft(DraftMessage::Insert('é')),
        );
        assert_eq!(model.edit().unwrap().cursor, 2);
        let model = accepted(
            &model,
            SpreadsheetMessageKind::Draft(DraftMessage::Backspace),
        );
        assert_eq!(model.edit().unwrap().cursor, 0);
        assert!(model.edit().unwrap().text.is_empty());
    }

    #[test]
    fn projection_is_deterministic_and_does_not_mutate_inputs() {
        let model = accepted(
            &model(),
            SpreadsheetMessageKind::StartEdit {
                initial: "=SUM(A1:A2)".into(),
                source: EditSource::FormulaBar,
            },
        );
        let domain = SpreadsheetDomainFacts {
            revision: DomainRevision::new(1),
            active_raw_input: "ignored".into(),
            can_undo: true,
        };
        let before = model.clone();
        let first = project_interaction(&model, &domain);
        let second = project_interaction(&model, &domain);
        assert_eq!(first, second);
        assert_eq!(model, before);
        assert_eq!(first.formula_bar_text, "=SUM(A1:A2)");
        assert!(first.diagnostics.is_empty());
    }

    #[test]
    fn stale_projection_and_domain_sync_are_deterministic() {
        let model = model();
        let projection = project_interaction(
            &model,
            &SpreadsheetDomainFacts {
                revision: DomainRevision::new(0),
                active_raw_input: String::new(),
                can_undo: true,
            },
        );
        assert_eq!(
            projection.diagnostics,
            vec![SpreadsheetDiagnostic::StaleProjection]
        );
        let synced = update_interaction(
            &model,
            message(SpreadsheetMessageKind::SyncDomain {
                revision: DomainRevision::new(2),
                columns: ColumnCount::try_from(2).unwrap(),
                rows: RowCount::try_from(2).unwrap(),
            }),
        );
        assert_eq!(synced.disposition, SpreadsheetDisposition::Accepted);
        assert_eq!(synced.interaction.domain_revision(), DomainRevision::new(2));
    }
}
