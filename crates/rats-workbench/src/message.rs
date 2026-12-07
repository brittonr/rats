//! Surface-normalized input, effects, diagnostics, and transition results.
//!
//! Physical key codes never reach the model. Each shell normalizes its own
//! keyboard facts into [`SurfaceKey`] and calls [`crate::input::apply_input`];
//! binding resolution and every state change stay model-owned.

use std::fmt::Write as _;

use crate::dataset::RecordId;
use crate::model::{DockOrientation, PanelFocus};

/// Modifier held during a logical stroke.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KeyModifier {
    /// Control.
    Control,
    /// Alt or Option.
    Alt,
    /// Shift.
    Shift,
    /// Super, Command, or Windows.
    Meta,
}

impl KeyModifier {
    /// Stable text label used by bindings, receipts, and exports.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Control => "ctrl",
            Self::Alt => "alt",
            Self::Shift => "shift",
            Self::Meta => "meta",
        }
    }
}

/// Renderer-neutral key code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SurfaceKeyCode {
    /// A printable character.
    Character(char),
    /// Enter or Return.
    Enter,
    /// Escape.
    Escape,
    /// Tab.
    Tab,
    /// Shift-Tab or Backtab.
    BackTab,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Home.
    Home,
    /// End.
    End,
    /// Page up.
    PageUp,
    /// Page down.
    PageDown,
    /// Backspace.
    Backspace,
    /// Delete.
    Delete,
}

/// One normalized logical stroke.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SurfaceKey {
    code: SurfaceKeyCode,
    modifiers: Vec<KeyModifier>,
}

impl SurfaceKey {
    /// Creates a stroke with sorted, de-duplicated modifiers.
    #[must_use]
    pub fn new(code: SurfaceKeyCode, modifiers: &[KeyModifier]) -> Self {
        let mut modifiers = modifiers.to_vec();
        modifiers.sort_unstable();
        modifiers.dedup();
        Self { code, modifiers }
    }

    /// Creates an unmodified stroke.
    #[must_use]
    pub fn plain(code: SurfaceKeyCode) -> Self {
        Self::new(code, &[])
    }

    /// Creates a character stroke.
    #[must_use]
    pub fn character(character: char) -> Self {
        Self::plain(SurfaceKeyCode::Character(character))
    }

    /// Returns the key code.
    #[must_use]
    pub const fn code(&self) -> SurfaceKeyCode {
        self.code
    }

    /// Returns the modifiers in canonical order.
    #[must_use]
    pub fn modifiers(&self) -> &[KeyModifier] {
        &self.modifiers
    }

    /// Returns true when no modifier is held.
    #[must_use]
    pub fn is_unmodified(&self) -> bool {
        self.modifiers.is_empty()
    }

    /// Canonical receipt/export encoding.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut text = String::new();
        for modifier in &self.modifiers {
            text.push_str(modifier.label());
            text.push('+');
        }
        match self.code {
            SurfaceKeyCode::Character(character) => {
                for escaped in character.escape_default() {
                    text.push(escaped);
                }
            }
            other => text.push_str(key_code_label(other)),
        }
        text
    }
}

fn key_code_label(code: SurfaceKeyCode) -> &'static str {
    match code {
        SurfaceKeyCode::Character(_) => "",
        SurfaceKeyCode::Enter => "enter",
        SurfaceKeyCode::Escape => "esc",
        SurfaceKeyCode::Tab => "tab",
        SurfaceKeyCode::BackTab => "backtab",
        SurfaceKeyCode::Up => "up",
        SurfaceKeyCode::Down => "down",
        SurfaceKeyCode::Left => "left",
        SurfaceKeyCode::Right => "right",
        SurfaceKeyCode::Home => "home",
        SurfaceKeyCode::End => "end",
        SurfaceKeyCode::PageUp => "pgup",
        SurfaceKeyCode::PageDown => "pgdn",
        SurfaceKeyCode::Backspace => "backspace",
        SurfaceKeyCode::Delete => "delete",
    }
}

/// One input after shell-owned physical normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SurfaceInput {
    /// A logical key stroke.
    Key(SurfaceKey),
    /// Committed text (IME or a text widget commit).
    Text(String),
    /// Renderer-measured viewport.
    Resize {
        /// Terminal columns or logical width.
        columns: u16,
        /// Terminal rows or logical height.
        rows: u16,
    },
    /// Pointer activation at a visible row inside a panel.
    Pointer {
        /// Panel the pointer landed in.
        panel: PanelFocus,
        /// Zero-based visible row.
        row: u32,
    },
    /// Effect completion re-entering as a message.
    EffectCompleted {
        /// Effect the shell executed.
        effect: Effect,
        /// Typed outcome.
        outcome: EffectOutcome,
    },
    /// Deterministic no-op.
    Noop,
}

impl SurfaceInput {
    /// Canonical receipt/export encoding.
    #[must_use]
    pub fn encode(&self) -> String {
        match self {
            Self::Key(key) => format!("key:{}", key.encode()),
            Self::Text(text) => format!("text:{}", escape_text(text)),
            Self::Resize { columns, rows } => format!("resize:{columns}x{rows}"),
            Self::Pointer { panel, row } => format!("pointer:{}:{row}", panel.label()),
            Self::EffectCompleted { effect, outcome } => {
                format!("effect:{}:{}", effect.encode(), outcome.label())
            }
            Self::Noop => "noop".to_string(),
        }
    }

    /// Parses the canonical encoding produced by [`Self::encode`].
    ///
    /// # Errors
    ///
    /// Returns a diagnostic when the prefix, key, or number is malformed.
    pub fn decode(text: &str) -> Result<Self, InputDecodeError> {
        if text == "noop" {
            return Ok(Self::Noop);
        }
        let (prefix, rest) = text
            .split_once(':')
            .ok_or_else(|| InputDecodeError::new(text, "missing input prefix"))?;
        match prefix {
            "key" => Ok(Self::Key(SurfaceKey::decode(rest)?)),
            "text" => Ok(Self::Text(unescape_text(rest))),
            "resize" => {
                let (columns, rows) = rest
                    .split_once('x')
                    .ok_or_else(|| InputDecodeError::new(text, "resize needs WxH"))?;
                Ok(Self::Resize {
                    columns: parse_u16(columns, text)?,
                    rows: parse_u16(rows, text)?,
                })
            }
            "pointer" => {
                let (panel, row) = rest
                    .split_once(':')
                    .ok_or_else(|| InputDecodeError::new(text, "pointer needs panel:row"))?;
                Ok(Self::Pointer {
                    panel: PanelFocus::from_label(panel)
                        .ok_or_else(|| InputDecodeError::new(text, "unknown pointer panel"))?,
                    row: parse_u32(row, text)?,
                })
            }
            "effect" => {
                let (effect, outcome) = rest
                    .rsplit_once(':')
                    .ok_or_else(|| InputDecodeError::new(text, "effect needs effect:outcome"))?;
                Ok(Self::EffectCompleted {
                    effect: Effect::decode(effect)
                        .ok_or_else(|| InputDecodeError::new(text, "unknown effect"))?,
                    outcome: EffectOutcome::decode(outcome)
                        .ok_or_else(|| InputDecodeError::new(text, "unknown effect outcome"))?,
                })
            }
            _ => Err(InputDecodeError::new(text, "unknown input prefix")),
        }
    }
}

impl SurfaceKey {
    fn decode(text: &str) -> Result<Self, InputDecodeError> {
        let mut modifiers = Vec::new();
        let mut remainder = text;
        while let Some((head, rest)) = remainder.split_once('+') {
            let modifier = match head {
                "ctrl" => KeyModifier::Control,
                "alt" => KeyModifier::Alt,
                "shift" => KeyModifier::Shift,
                "meta" => KeyModifier::Meta,
                _ => break,
            };
            modifiers.push(modifier);
            remainder = rest;
        }
        let code = match remainder {
            "enter" => SurfaceKeyCode::Enter,
            "esc" => SurfaceKeyCode::Escape,
            "tab" => SurfaceKeyCode::Tab,
            "backtab" => SurfaceKeyCode::BackTab,
            "up" => SurfaceKeyCode::Up,
            "down" => SurfaceKeyCode::Down,
            "left" => SurfaceKeyCode::Left,
            "right" => SurfaceKeyCode::Right,
            "home" => SurfaceKeyCode::Home,
            "end" => SurfaceKeyCode::End,
            "pgup" => SurfaceKeyCode::PageUp,
            "pgdn" => SurfaceKeyCode::PageDown,
            "backspace" => SurfaceKeyCode::Backspace,
            "delete" => SurfaceKeyCode::Delete,
            other => {
                let decoded = unescape_text(other);
                let mut characters = decoded.chars();
                let character = characters
                    .next()
                    .ok_or_else(|| InputDecodeError::new(text, "empty key"))?;
                if characters.next().is_some() {
                    return Err(InputDecodeError::new(text, "key has trailing characters"));
                }
                SurfaceKeyCode::Character(character)
            }
        };
        Ok(Self::new(code, &modifiers))
    }
}

/// Stable diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DiagnosticCode {
    /// No binding matches the stroke.
    UnboundKey,
    /// The key is bound but meaningless in the current focus.
    WrongPanel,
    /// Text arrived with no text-accepting focus.
    TextRejected,
    /// The pointer row is outside the visible collection.
    PointerOutOfRange,
    /// Query text contains a control character.
    MalformedQuery,
    /// Input arrived while time travel is scrubbed.
    Scrubbed,
    /// A completed effect was not pending.
    UnknownEffect,
    /// A palette action is not a Workbench command.
    UnknownCommand,
    /// The exported log is malformed.
    MalformedHistory,
}

impl DiagnosticCode {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::UnboundKey => "unbound-key",
            Self::WrongPanel => "wrong-panel",
            Self::TextRejected => "text-rejected",
            Self::PointerOutOfRange => "pointer-out-of-range",
            Self::MalformedQuery => "malformed-query",
            Self::Scrubbed => "scrubbed",
            Self::UnknownEffect => "unknown-effect",
            Self::UnknownCommand => "unknown-command",
            Self::MalformedHistory => "malformed-history",
        }
    }
}

/// Deterministic rejection or information diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    code: DiagnosticCode,
    detail: String,
}

impl Diagnostic {
    /// Creates a diagnostic.
    #[must_use]
    pub fn new(code: DiagnosticCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }

    /// Returns the stable code.
    #[must_use]
    pub const fn code(&self) -> DiagnosticCode {
        self.code
    }

    /// Returns the detail text.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// Canonical receipt encoding.
    #[must_use]
    pub fn encode(&self) -> String {
        format!("{}:{}", self.code.label(), self.detail)
    }
}

/// Declarative effect returned by a transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Persist the current docking layout through the shell.
    PersistLayout {
        /// Current orientation.
        orientation: DockOrientation,
        /// Current split percentage.
        split_percent: u16,
    },
    /// Confirm the selected record through the shell.
    ConfirmRecord {
        /// Selected record identity.
        record: RecordId,
    },
    /// Export the append-only message log.
    ExportReceipt,
}

impl Effect {
    /// Canonical encoding.
    #[must_use]
    pub fn encode(&self) -> String {
        match self {
            Self::PersistLayout {
                orientation,
                split_percent,
            } => format!("persist-layout:{}:{split_percent}", orientation.label()),
            Self::ConfirmRecord { record } => format!("confirm-record:{}", record.get()),
            Self::ExportReceipt => "export-receipt".to_string(),
        }
    }

    /// Parses a canonical effect encoding.
    #[must_use]
    pub fn decode(text: &str) -> Option<Self> {
        if text == "export-receipt" {
            return Some(Self::ExportReceipt);
        }
        let (kind, rest) = text.split_once(':')?;
        match kind {
            "persist-layout" => {
                let (orientation, split) = rest.split_once(':')?;
                Some(Self::PersistLayout {
                    orientation: DockOrientation::from_label(orientation)?,
                    split_percent: split.parse().ok()?,
                })
            }
            "confirm-record" => Some(Self::ConfirmRecord {
                record: RecordId::new(rest.parse().ok()?),
            }),
            _ => None,
        }
    }
}

/// Typed completion for an executed effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectOutcome {
    /// The shell executed the effect.
    Ok,
    /// The shell rejected the effect with a short reason.
    Failed(String),
}

impl EffectOutcome {
    /// Stable receipt label.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Ok => "ok".to_string(),
            Self::Failed(reason) => format!("failed({})", escape_text(reason)),
        }
    }

    /// Parses a label produced by [`Self::label`].
    #[must_use]
    pub fn decode(text: &str) -> Option<Self> {
        if text == "ok" {
            return Some(Self::Ok);
        }
        let inner = text.strip_prefix("failed(")?.strip_suffix(')')?;
        Some(Self::Failed(unescape_text(inner)))
    }
}

/// Result of one pure transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    /// Whether the message changed accepted model state.
    pub accepted: bool,
    /// Effects the shell must execute.
    pub effects: Vec<Effect>,
    /// Rejection or information diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}

impl Transition {
    /// Creates an accepted transition.
    #[must_use]
    pub fn accepted() -> Self {
        Self {
            accepted: true,
            effects: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    /// Creates a rejected transition.
    #[must_use]
    pub fn rejected(diagnostic: Diagnostic) -> Self {
        Self {
            accepted: false,
            effects: Vec::new(),
            diagnostics: vec![diagnostic],
        }
    }

    /// Adds an effect.
    #[must_use]
    pub fn with_effect(mut self, effect: Effect) -> Self {
        self.effects.push(effect);
        self
    }

    /// Adds a diagnostic.
    #[must_use]
    pub fn with_diagnostic(mut self, diagnostic: Diagnostic) -> Self {
        self.diagnostics.push(diagnostic);
        self
    }

    /// Returns true when the transition has no rejection diagnostics.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// Parse failure for canonical input text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputDecodeError {
    input: String,
    reason: &'static str,
}

impl InputDecodeError {
    fn new(input: &str, reason: &'static str) -> Self {
        Self {
            input: input.to_string(),
            reason,
        }
    }

    /// Returns the malformed input.
    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }

    /// Returns the reason.
    #[must_use]
    pub const fn reason(&self) -> &'static str {
        self.reason
    }
}

impl std::fmt::Display for InputDecodeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.reason, self.input)
    }
}

impl std::error::Error for InputDecodeError {}

fn escape_text(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.chars() {
        for piece in character.escape_default() {
            escaped.push(piece);
        }
    }
    escaped
}

fn unescape_text(text: &str) -> String {
    let mut characters = text.chars();
    let mut result = String::new();
    while let Some(character) = characters.next() {
        if character != '\\' {
            result.push(character);
            continue;
        }
        match characters.next() {
            Some('n') => result.push('\n'),
            Some('r') => result.push('\r'),
            Some('t') => result.push('\t'),
            Some('\\') => result.push('\\'),
            Some('\'') => result.push('\''),
            Some('"') => result.push('"'),
            Some('u') => {
                let mut digits = String::new();
                if characters.next() == Some('{') {
                    for digit in characters.by_ref() {
                        if digit == '}' {
                            break;
                        }
                        digits.push(digit);
                    }
                }
                if let Ok(value) = u32::from_str_radix(&digits, 16)
                    && let Some(decoded) = char::from_u32(value)
                {
                    result.push(decoded);
                }
            }
            Some(other) => result.push(other),
            None => result.push('\\'),
        }
    }
    result
}

fn parse_u16(text: &str, input: &str) -> Result<u16, InputDecodeError> {
    text.parse()
        .map_err(|_| InputDecodeError::new(input, "invalid u16"))
}

fn parse_u32(text: &str, input: &str) -> Result<u32, InputDecodeError> {
    text.parse()
        .map_err(|_| InputDecodeError::new(input, "invalid u32"))
}

/// Joins diagnostics for a receipt.
#[must_use]
pub fn encode_diagnostics(diagnostics: &[Diagnostic]) -> String {
    let mut text = String::new();
    for (index, diagnostic) in diagnostics.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        let _ = write!(text, "{}", diagnostic.encode());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_input_round_trips_through_its_canonical_encoding() {
        let inputs = vec![
            SurfaceInput::Key(SurfaceKey::new(
                SurfaceKeyCode::Character('p'),
                &[KeyModifier::Control],
            )),
            SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::PageDown)),
            SurfaceInput::Key(SurfaceKey::character('\\')),
            SurfaceInput::Text("dock\tlayout".to_string()),
            SurfaceInput::Text("\u{7}".to_string()),
            SurfaceInput::Resize {
                columns: 100,
                rows: 30,
            },
            SurfaceInput::Pointer {
                panel: PanelFocus::Table,
                row: 3,
            },
            SurfaceInput::EffectCompleted {
                effect: Effect::PersistLayout {
                    orientation: DockOrientation::Horizontal,
                    split_percent: 62,
                },
                outcome: EffectOutcome::Ok,
            },
            SurfaceInput::EffectCompleted {
                effect: Effect::ConfirmRecord {
                    record: RecordId::new(7),
                },
                outcome: EffectOutcome::Failed("denied".to_string()),
            },
            SurfaceInput::Noop,
        ];
        for input in inputs {
            let encoded = input.encode();
            let decoded = SurfaceInput::decode(&encoded)
                .unwrap_or_else(|error| panic!("{encoded}: {error}"));
            assert_eq!(decoded, input, "{encoded}");
        }
    }

    #[test]
    fn modifiers_are_sorted_and_deduplicated() {
        let key = SurfaceKey::new(
            SurfaceKeyCode::Character('x'),
            &[KeyModifier::Shift, KeyModifier::Control, KeyModifier::Shift],
        );
        assert_eq!(key.modifiers(), &[KeyModifier::Control, KeyModifier::Shift]);
        assert_eq!(key.encode(), "ctrl+shift+x");
    }

    #[test]
    fn malformed_input_is_rejected_without_panicking() {
        for text in ["", "key", "key:ctrl+", "resize:axb", "pointer:nowhere:1", "effect:nope:ok"] {
            assert!(SurfaceInput::decode(text).is_err(), "{text}");
        }
    }
}
