//! Thin terminal adapters for shared menu and dialog projections.
//!
//! The adapter owns presentation conversion only. Applications resolve typed
//! action identities from reducer intents before any callback or effect.

use ratcore::headless_components as shared;

/// Convert the current shared menu level into terminal menu entries.
#[must_use]
pub fn menu_items_from_projection(projection: &shared::MenuProjection) -> Vec<crate::MenuItem> {
    projection
        .items
        .iter()
        .map(|item| match item.role {
            shared::MenuSemanticRole::Separator => crate::MenuItem::separator(),
            shared::MenuSemanticRole::Submenu if item.enabled => {
                crate::MenuItem::submenu(item.label.clone(), Vec::new())
            }
            shared::MenuSemanticRole::Submenu => {
                crate::MenuItem::disabled_submenu(item.label.clone(), Vec::new())
            }
            shared::MenuSemanticRole::MenuItem if item.enabled => {
                crate::MenuItem::action(item.label.clone())
            }
            shared::MenuSemanticRole::MenuItem => {
                crate::MenuItem::disabled_action(item.label.clone())
            }
            shared::MenuSemanticRole::Menu => crate::MenuItem::separator(),
        })
        .collect()
}

/// Convert shared dialog controls into the existing terminal frame model.
#[must_use]
pub fn dialog_model_from_projection(projection: &shared::DialogProjection) -> crate::DialogModel {
    let mut model = crate::DialogModel::new(
        projection.title.clone(),
        projection
            .controls
            .iter()
            .map(|control| control.label.clone()),
    );
    model.focused_button = projection
        .controls
        .iter()
        .position(|control| control.focused)
        .unwrap_or_default();
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_adapter_preserves_order_disabled_state_and_separator() {
        let projection = shared::MenuProjection {
            generation: shared::OverlayGeneration::new(1),
            open: true,
            role: shared::MenuSemanticRole::Menu,
            focused: None,
            open_path: Vec::new(),
            items: vec![
                shared::MenuItemProjection {
                    id: shared::MenuItemId::new("disabled"),
                    label: "Disabled".into(),
                    role: shared::MenuSemanticRole::MenuItem,
                    focused: false,
                    enabled: false,
                    action: Some(shared::MenuActionId::new("action")),
                    parent: None,
                    position: 1,
                    set_size: 2,
                    has_popup: false,
                },
                shared::MenuItemProjection {
                    id: shared::MenuItemId::new("separator"),
                    label: String::new(),
                    role: shared::MenuSemanticRole::Separator,
                    focused: false,
                    enabled: false,
                    action: None,
                    parent: None,
                    position: 2,
                    set_size: 2,
                    has_popup: false,
                },
            ],
        };
        let items = menu_items_from_projection(&projection);
        assert!(!items[0].is_enabled());
        assert!(items[1].is_separator());
    }
}
