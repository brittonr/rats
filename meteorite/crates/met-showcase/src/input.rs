//! Meteorite-owned catalog input for the maintained showcase actions.

use dioxus::prelude::KeyboardEvent;
use dioxus::prelude::ModifiersInteraction;
use met_widgets::MeteoriteKeyFacts;
use met_widgets::MeteoriteKeyPhase;
use ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID;
use ratcore::action_registry::ActionDescriptor;
use ratcore::action_registry::ActionRendererAdapter;
use ratcore::action_registry::ActionSource;
use ratcore::action_registry::BindingCatalogBuilder;
use ratcore::action_registry::CatalogInput;
use ratcore::action_registry::CatalogInputOutcome;

pub(crate) const ACTION_WORKSPACE_SAVE: &str = "workspace.save";
pub(crate) const ACTION_WORKSPACE_RUN_FIXTURE: &str = "workspace.run-fixture";
pub(crate) const ACTION_RUNTIME_ENTER: &str = "runtime.enter";

/// Observable result of one live gallery key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShowcaseKeyOutcome {
    /// The catalog invoked one application action.
    Invoked(ratcore::action_registry::ActionId),
    /// A valid multi-stroke prefix is pending.
    Pending,
    /// The catalog or context generation advanced past the live authority.
    Stale(String),
    /// No active binding accepted the key.
    Unbound,
    /// The renderer facts could not be normalized.
    Unsupported(String),
}

/// Converts one Dioxus key event into Meteorite-local key facts.
#[must_use]
pub fn facts_from_key(event: &KeyboardEvent) -> MeteoriteKeyFacts {
    let modifiers = event.modifiers();
    let mut names = Vec::new();
    if modifiers.contains(dioxus::prelude::Modifiers::CONTROL) {
        names.push("Control".to_string());
    }
    if modifiers.contains(dioxus::prelude::Modifiers::ALT) {
        names.push("Alt".to_string());
    }
    if modifiers.contains(dioxus::prelude::Modifiers::SHIFT) {
        names.push("Shift".to_string());
    }
    if modifiers.contains(dioxus::prelude::Modifiers::META) {
        names.push("Meta".to_string());
    }
    let mut facts = MeteoriteKeyFacts::new(event.key().to_string(), names);
    facts.phase = if event.is_composing() {
        MeteoriteKeyPhase::Composing
    } else {
        MeteoriteKeyPhase::Committed
    };
    facts.location = Some(format!("{:?}", event.location()));
    facts
}

/// Routes one live gallery key through the accepted catalog.
pub fn route_key(input: &mut CatalogInput, facts: &MeteoriteKeyFacts) -> ShowcaseKeyOutcome {
    let stroke = match met_widgets::normalize_meteorite_key(facts) {
        Ok(stroke) => stroke,
        Err(diagnostics) => return ShowcaseKeyOutcome::Unsupported(format!("{diagnostics:?}")),
    };
    match input.push_stroke(&stroke) {
        CatalogInputOutcome::Invoked { action_id, .. } => ShowcaseKeyOutcome::Invoked(action_id),
        CatalogInputOutcome::Pending(_) => ShowcaseKeyOutcome::Pending,
        CatalogInputOutcome::Stale(reason) => ShowcaseKeyOutcome::Stale(reason),
        CatalogInputOutcome::Unbound => ShowcaseKeyOutcome::Unbound,
        CatalogInputOutcome::Unsupported(reason) => ShowcaseKeyOutcome::Unsupported(reason),
        CatalogInputOutcome::Ambiguous(_) | CatalogInputOutcome::Blocked(_) => ShowcaseKeyOutcome::Unbound,
    }
}

/// Builds the accepted showcase input authority shared by keyboard delivery paths.
#[must_use]
pub fn catalog_input() -> CatalogInput {
    let actions = vec![
        ActionDescriptor::new(ACTION_WORKSPACE_SAVE, "Save workspace", ActionSource::new("met-showcase"))
            .with_category("workspace"),
        ActionDescriptor::new(ACTION_WORKSPACE_RUN_FIXTURE, "Run workspace fixture", ActionSource::new("met-showcase"))
            .with_category("workspace"),
        ActionDescriptor::new(ACTION_RUNTIME_ENTER, "Record keyboard input", ActionSource::new("met-showcase"))
            .with_category("runtime"),
    ];
    let defaults = BindingCatalogBuilder::application_defaults(1)
        .bind(APPLICATION_DEFAULT_LAYER_ID, ACTION_WORKSPACE_SAVE, "Ctrl+s")
        .expect("built-in save binding")
        .bind(APPLICATION_DEFAULT_LAYER_ID, ACTION_WORKSPACE_RUN_FIXTURE, "Ctrl+Enter")
        .expect("built-in fixture binding")
        .bind(APPLICATION_DEFAULT_LAYER_ID, ACTION_RUNTIME_ENTER, "Enter")
        .expect("built-in runtime binding");
    CatalogInput::new(actions, defaults, 1, ActionRendererAdapter::Meteorite)
        .expect("built-in showcase catalog is valid")
}

#[cfg(test)]
mod tests {
    use met_widgets::MeteoriteKeyCadence;
    use met_widgets::MeteoriteKeyPhase;
    use ratcore::action_registry::CatalogInputOutcome;
    use ratcore::action_registry::parse_key_sequence;
    use ratcore::action_registry::parse_logical_stroke;

    use super::*;

    #[test]
    fn two_stroke_save_rebinding_is_dispatched_from_the_catalog() {
        let mut input = catalog_input();
        let binding = input
            .catalog()
            .bindings()
            .iter()
            .find(|binding| binding.action_id.as_str() == ACTION_WORKSPACE_SAVE)
            .expect("save binding")
            .id
            .clone();
        let outcome = input.rebind(&binding, parse_key_sequence("g s").expect("two-stroke sequence"));
        assert!(outcome.accepted, "{:?}", outcome.diagnostics);

        assert_eq!(
            input.push_stroke(&parse_logical_stroke("Ctrl+s").expect("old chord")),
            CatalogInputOutcome::Unbound
        );
        assert!(matches!(input.push_stroke(&parse_logical_stroke("g").expect("g")), CatalogInputOutcome::Pending(_)));
        let invoked = input.push_stroke(&parse_logical_stroke("s").expect("s"));
        assert!(matches!(
            invoked,
            CatalogInputOutcome::Invoked { ref action_id, .. }
                if action_id.as_str() == ACTION_WORKSPACE_SAVE
        ));
    }

    #[test]
    fn live_gallery_keyboard_routes_event_facts_through_the_catalog() {
        let mut input = catalog_input();
        let enter = MeteoriteKeyFacts::new("Enter", Vec::new());
        let save = MeteoriteKeyFacts::new("s", vec!["Control".to_string()]);
        let run = MeteoriteKeyFacts::new("Enter", vec!["Control".to_string()]);

        assert_eq!(
            route_key(&mut input, &enter),
            ShowcaseKeyOutcome::Invoked(ratcore::action_registry::ActionId::new(ACTION_RUNTIME_ENTER))
        );
        assert_eq!(
            route_key(&mut input, &save),
            ShowcaseKeyOutcome::Invoked(ratcore::action_registry::ActionId::new(ACTION_WORKSPACE_SAVE))
        );
        assert_eq!(
            route_key(&mut input, &run),
            ShowcaseKeyOutcome::Invoked(ratcore::action_registry::ActionId::new(ACTION_WORKSPACE_RUN_FIXTURE))
        );
    }

    #[test]
    fn live_gallery_rebinding_retires_the_old_chord() {
        let mut input = catalog_input();
        let binding = input
            .catalog()
            .bindings()
            .iter()
            .find(|binding| binding.action_id.as_str() == ACTION_WORKSPACE_SAVE)
            .expect("save binding")
            .id
            .clone();
        let edit = input.rebind(&binding, parse_key_sequence("g s").expect("two-stroke sequence"));
        assert!(edit.accepted, "{:?}", edit.diagnostics);

        let old = MeteoriteKeyFacts::new("s", vec!["Control".to_string()]);
        assert_eq!(route_key(&mut input, &old), ShowcaseKeyOutcome::Unbound);
        assert_eq!(route_key(&mut input, &MeteoriteKeyFacts::new("g", Vec::new())), ShowcaseKeyOutcome::Pending);
        assert_eq!(
            route_key(&mut input, &MeteoriteKeyFacts::new("s", Vec::new())),
            ShowcaseKeyOutcome::Invoked(ratcore::action_registry::ActionId::new(ACTION_WORKSPACE_SAVE))
        );
    }

    #[test]
    fn composition_and_repeat_facts_are_never_dispatched() {
        let mut input = catalog_input();
        let mut composing = MeteoriteKeyFacts::new("s", vec!["Control".to_string()]);
        composing.phase = MeteoriteKeyPhase::Composing;
        assert!(matches!(route_key(&mut input, &composing), ShowcaseKeyOutcome::Unsupported(_)));

        let mut repeat = MeteoriteKeyFacts::new("s", vec!["Control".to_string()]);
        repeat.cadence = MeteoriteKeyCadence::Repeat;
        assert!(matches!(route_key(&mut input, &repeat), ShowcaseKeyOutcome::Unsupported(_)));
    }
}
