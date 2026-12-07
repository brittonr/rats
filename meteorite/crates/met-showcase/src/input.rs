//! Meteorite-owned catalog input for the maintained showcase actions.

use ratcore::action_registry::{
    APPLICATION_DEFAULT_LAYER_ID, ActionDescriptor, ActionRendererAdapter, ActionSource,
    BindingCatalogBuilder, CatalogInput,
};

const ACTION_WORKSPACE_SAVE: &str = "workspace.save";
const ACTION_WORKSPACE_RUN_FIXTURE: &str = "workspace.run-fixture";

/// Builds the accepted showcase input authority shared by keyboard delivery paths.
#[must_use]
pub fn catalog_input() -> CatalogInput {
    let actions = vec![
        ActionDescriptor::new(
            ACTION_WORKSPACE_SAVE,
            "Save workspace",
            ActionSource::new("met-showcase"),
        )
        .with_category("workspace"),
        ActionDescriptor::new(
            ACTION_WORKSPACE_RUN_FIXTURE,
            "Run workspace fixture",
            ActionSource::new("met-showcase"),
        )
        .with_category("workspace"),
    ];
    let defaults = BindingCatalogBuilder::application_defaults(1)
        .bind(APPLICATION_DEFAULT_LAYER_ID, ACTION_WORKSPACE_SAVE, "Ctrl+s")
        .expect("built-in save binding")
        .bind(
            APPLICATION_DEFAULT_LAYER_ID,
            ACTION_WORKSPACE_RUN_FIXTURE,
            "Ctrl+Enter",
        )
        .expect("built-in fixture binding");
    CatalogInput::new(actions, defaults, 1, ActionRendererAdapter::Meteorite)
        .expect("built-in showcase catalog is valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::action_registry::{
        CatalogInputOutcome, parse_key_sequence, parse_logical_stroke,
    };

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
        let outcome = input.rebind(
            &binding,
            parse_key_sequence("g s").expect("two-stroke sequence"),
        );
        assert!(outcome.accepted, "{:?}", outcome.diagnostics);

        assert_eq!(
            input.push_stroke(&parse_logical_stroke("Ctrl+s").expect("old chord")),
            CatalogInputOutcome::Unbound
        );
        assert!(matches!(
            input.push_stroke(&parse_logical_stroke("g").expect("g")),
            CatalogInputOutcome::Pending(_)
        ));
        let invoked = input.push_stroke(&parse_logical_stroke("s").expect("s"));
        assert!(matches!(
            invoked,
            CatalogInputOutcome::Invoked { ref action_id, .. }
                if action_id.as_str() == ACTION_WORKSPACE_SAVE
        ));
    }
}
