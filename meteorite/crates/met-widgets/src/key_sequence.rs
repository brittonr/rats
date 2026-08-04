//! Meteorite-local keyboard facts and shared logical-key normalization.

/// Composition phase reported by the Dioxus/DOM adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeteoriteKeyPhase {
    /// Committed keyboard input eligible for shortcut classification.
    Committed,
    /// Uncommitted IME composition input.
    Composing,
}

/// Repeat cadence reported by the Dioxus/DOM adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeteoriteKeyCadence {
    /// Initial press.
    Initial,
    /// Backend repeat event.
    Repeat,
}

/// Renderer-local facts extracted from a Meteorite keyboard event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeteoriteKeyFacts {
    /// DOM/Dioxus key value.
    pub key: String,
    /// Available modifier names.
    pub modifiers: Vec<String>,
    /// Composition phase.
    pub phase: MeteoriteKeyPhase,
    /// Repeat cadence.
    pub cadence: MeteoriteKeyCadence,
    /// Optional DOM physical location label, retained only in this adapter.
    pub location: Option<String>,
}

impl MeteoriteKeyFacts {
    /// Creates committed initial-press facts.
    #[must_use]
    pub fn new(key: impl Into<String>, modifiers: Vec<String>) -> Self {
        Self {
            key: key.into(),
            modifiers,
            phase: MeteoriteKeyPhase::Committed,
            cadence: MeteoriteKeyCadence::Initial,
            location: None,
        }
    }
}

/// Converts Meteorite-local facts into one shared logical keystroke.
///
/// # Errors
///
/// Returns explicit capability, composition, repeat, or logical-key diagnostics.
pub fn normalize_meteorite_key(
    facts: &MeteoriteKeyFacts,
) -> Result<ratcore::action_registry::LogicalKeystroke, Vec<ratcore::action_registry::KeyAdapterDiagnostic>> {
    let input = ratcore::action_registry::RendererKeyInput {
        key: facts.key.clone(),
        modifiers: facts.modifiers.clone(),
        composing: facts.phase == MeteoriteKeyPhase::Composing,
        repeat: facts.cadence == MeteoriteKeyCadence::Repeat,
        location: facts.location.clone(),
    };
    ratcore::action_registry::normalize_renderer_key_input(
        &input,
        &ratcore::action_registry::RendererKeyCapabilities::meteorite(),
    )
}

#[cfg(test)]
mod tests {
    use super::MeteoriteKeyFacts;
    use super::MeteoriteKeyPhase;
    use super::normalize_meteorite_key;

    #[test]
    fn normalizes_committed_input_and_rejects_composition() {
        let accepted = normalize_meteorite_key(&MeteoriteKeyFacts::new("k", vec!["Control".to_string()]));
        let mut composing = MeteoriteKeyFacts::new("Dead", Vec::new());
        composing.phase = MeteoriteKeyPhase::Composing;

        assert!(accepted.is_ok());
        assert!(normalize_meteorite_key(&composing).is_err());
    }
}
