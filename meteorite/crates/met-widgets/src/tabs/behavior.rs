use ratcore::headless_components::TabId;
use ratcore::headless_components::TabsActivationPolicy;
use ratcore::headless_components::TabsAdapterReceipt;
use ratcore::headless_components::TabsCatalog;
use ratcore::headless_components::TabsDiagnostic;
use ratcore::headless_components::TabsMessage;
use ratcore::headless_components::TabsOrientation;
use ratcore::headless_components::TabsProjection;
use ratcore::headless_components::TabsState;
use ratcore::headless_components::TabsTransition;
use ratcore::headless_components::canonical_tabs_state;
use ratcore::headless_components::project_tabs;
use ratcore::headless_components::reduce_tabs;
use ratcore::headless_components::run_tabs_adapter_script;

/// Meteorite-owned physical key vocabulary normalized before Ratcore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeteoriteTabKey {
    /// Browser left-arrow key.
    ArrowLeft,
    /// Browser right-arrow key.
    ArrowRight,
    /// Browser up-arrow key.
    ArrowUp,
    /// Browser down-arrow key.
    ArrowDown,
    /// Browser Home key.
    Home,
    /// Browser End key.
    End,
    /// Browser Enter key.
    Enter,
    /// Browser Space key.
    Space,
    /// Unhandled platform key.
    Other,
}

/// Dioxus-lifetime-owned adapter around accepted Ratcore tabs behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeteoriteTabsAdapter {
    state: TabsState,
}

impl MeteoriteTabsAdapter {
    /// Validates and constructs an adapter without storing Dioxus event objects.
    ///
    /// # Errors
    ///
    /// Returns shared catalog, selection, and focus diagnostics.
    pub fn new(
        catalog: TabsCatalog,
        selected: TabId,
        focused: TabId,
        orientation: TabsOrientation,
        activation: TabsActivationPolicy,
    ) -> Result<Self, Vec<TabsDiagnostic>> {
        TabsState::new(catalog, selected, focused, orientation, activation).map(|state| Self { state })
    }

    /// Returns the shared immutable projection consumed by RSX wrappers.
    #[must_use]
    pub fn projection(&self) -> TabsProjection {
        project_tabs(&self.state)
    }

    /// Normalizes and applies one browser key, leaving caller selection controlled.
    #[must_use]
    pub fn handle_key(&mut self, key: MeteoriteTabKey) -> Option<TabsTransition> {
        let message = normalize_meteorite_tab_key(self.state.orientation(), key)?;
        Some(reduce_tabs(&mut self.state, message))
    }

    /// Applies one primary pointer activation by stable identity.
    #[must_use]
    pub fn handle_primary_pointer(&mut self, id: TabId) -> TabsTransition {
        reduce_tabs(&mut self.state, TabsMessage::PointerActivate(id))
    }

    /// Commits a selection after the caller accepts a typed proposal.
    #[must_use]
    pub fn commit_selection(&mut self, id: TabId) -> TabsTransition {
        reduce_tabs(&mut self.state, TabsMessage::CommitSelection(id))
    }

    /// Atomically replaces the shared catalog and applies deterministic repair.
    #[must_use]
    pub fn replace_catalog(&mut self, catalog: TabsCatalog) -> TabsTransition {
        reduce_tabs(&mut self.state, TabsMessage::ReplaceCatalog(catalog))
    }
}

/// Maps Meteorite physical keys according to accepted orientation.
#[must_use]
pub const fn normalize_meteorite_tab_key(orientation: TabsOrientation, key: MeteoriteTabKey) -> Option<TabsMessage> {
    match (orientation, key) {
        (TabsOrientation::Horizontal, MeteoriteTabKey::ArrowLeft)
        | (TabsOrientation::Vertical, MeteoriteTabKey::ArrowUp) => Some(TabsMessage::MovePrevious),
        (TabsOrientation::Horizontal, MeteoriteTabKey::ArrowRight)
        | (TabsOrientation::Vertical, MeteoriteTabKey::ArrowDown) => Some(TabsMessage::MoveNext),
        (_, MeteoriteTabKey::Home) => Some(TabsMessage::MoveFirst),
        (_, MeteoriteTabKey::End) => Some(TabsMessage::MoveLast),
        (_, MeteoriteTabKey::Enter | MeteoriteTabKey::Space) => Some(TabsMessage::ActivateFocused),
        (TabsOrientation::Horizontal, MeteoriteTabKey::ArrowUp | MeteoriteTabKey::ArrowDown)
        | (TabsOrientation::Vertical, MeteoriteTabKey::ArrowLeft | MeteoriteTabKey::ArrowRight)
        | (_, MeteoriteTabKey::Other) => None,
    }
}

/// Returns deterministic Meteorite adapter evidence for cross-renderer comparison.
///
/// # Errors
///
/// Returns shared fixture diagnostics if the canonical tabs contract drifts.
pub fn meteorite_tabs_adapter_receipt() -> Result<TabsAdapterReceipt, Vec<TabsDiagnostic>> {
    let mut state = canonical_tabs_state(TabsActivationPolicy::Automatic)?;
    let orientation = state.orientation();
    let mut messages = Vec::new();
    if let Some(message) = normalize_meteorite_tab_key(orientation, MeteoriteTabKey::ArrowRight) {
        messages.push(message);
    }
    messages.push(TabsMessage::PointerActivate(TabId::new("tab.history")));
    messages.push(TabsMessage::PointerActivate(TabId::new("tab.missing")));
    Ok(run_tabs_adapter_script(&mut state, messages))
}

#[cfg(test)]
mod tests;
