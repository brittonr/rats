//! Catalog-backed leader overlay for Dioxus.
//!
//! The menu is projected from the accepted catalog's transient leader layer and
//! selections are routed through Ratcore's generation-bound leader dispatch.
//! Stale generations report [`CatalogLeaderOutcome::Stale`] and never call the
//! action callback.

use dioxus::prelude::*;
use ratcore::action_registry::ActionId;
use ratcore::action_registry::ActionRendererAdapter;
use ratcore::action_registry::CatalogInput;
use ratcore::action_registry::CatalogLeader;
use ratcore::action_registry::CatalogLeaderOutcome;
use ratcore::leaderkey::MenuInput;

use crate::overlay::key_to_input;

/// Routes one catalog leader input through the application authority.
///
/// The function is the pure adapter the mounted component uses for every key.
pub fn apply_catalog_menu_input(
    leader: &mut CatalogLeader,
    input: MenuInput,
    authority: &CatalogInput,
) -> CatalogLeaderOutcome {
    leader.handle_input(
        input,
        authority.routing(),
        authority.catalog(),
        authority.active(),
        ActionRendererAdapter::Meteorite,
    )
}

/// Properties for [`CatalogLeaderOverlay`].
#[derive(Props, Clone, PartialEq)]
pub struct CatalogLeaderOverlayProps {
    /// The catalog leader controller (caller owns the Signal).
    pub leader: Signal<CatalogLeader>,
    /// The accepted application input authority used for generation checks.
    pub authority: Signal<CatalogInput>,
    /// Called only when a selection passed contextual dispatch.
    #[props(default)]
    pub on_action: EventHandler<ActionId>,
    /// Called with the shared stale diagnostic instead of an action.
    #[props(default)]
    pub on_stale: EventHandler<String>,
    #[props(default)]
    pub class: String,
}

/// Leader overlay driven by the accepted catalog.
#[component]
pub fn CatalogLeaderOverlay(props: CatalogLeaderOverlayProps) -> Element {
    let mut leader = props.leader;

    // `autofocus` only runs on initial document load; focus the dynamically
    // mounted backdrop so its key handler receives Escape and menu keys.
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        if leader.read().visible() {
            let _ = dioxus::document::eval("document.querySelector('.met-leader-backdrop')?.focus();");
        }
    });

    if !leader.read().visible() {
        return rsx! {};
    }

    let current_items: Vec<(char, String, bool)> = leader
        .read()
        .current()
        .map(|def| {
            def.items
                .iter()
                .map(|item| {
                    let is_submenu = matches!(item.action, ratcore::leaderkey::LeaderAction::Submenu(_));
                    (item.key, item.label.clone(), is_submenu)
                })
                .collect()
        })
        .unwrap_or_default();

    let breadcrumb = leader.read().breadcrumb().to_vec();
    let title = if breadcrumb.is_empty() {
        "Space".to_string()
    } else {
        format!("Space › {}", breadcrumb.join(" › "))
    };
    let depth = leader.read().depth();
    let hint = if depth > 0 { "esc back" } else { "esc close" };
    let authority = props.authority;

    rsx! {
        div {
            class: "met-leader-backdrop {props.class}",
            tabindex: "0",
            autofocus: true,

            onkeydown: move |evt: KeyboardEvent| {
                evt.prevent_default();
                evt.stop_propagation();
                let Some(input) = key_to_input(&evt.key(), evt.modifiers()) else {
                    return;
                };
                let outcome = {
                    let mut leader_guard = leader.write();
                    let authority_guard = authority.read();
                    apply_catalog_menu_input(&mut leader_guard, input, &authority_guard)
                };
                match outcome {
                    CatalogLeaderOutcome::Invoked { action_id, .. } => {
                        props.on_action.call(action_id);
                    }
                    CatalogLeaderOutcome::Stale(reason) => {
                        props.on_stale.call(reason);
                    }
                    CatalogLeaderOutcome::Consumed | CatalogLeaderOutcome::Unbound => {}
                }
            },

            onclick: move |_| {
                leader.write().close();
            },

            div {
                class: "met-leader-panel",
                onclick: move |evt: MouseEvent| evt.stop_propagation(),

                div {
                    class: "met-leader-title",
                    "{title}"
                }

                div {
                    class: "met-leader-items",
                    for (key, label, is_submenu) in current_items {
                        div {
                            class: "met-leader-item",
                            onclick: {
                                move |_| {
                                    let outcome = {
                                        let mut leader_guard = leader.write();
                                        let authority_guard = authority.read();
                                        apply_catalog_menu_input(
                                            &mut leader_guard,
                                            MenuInput::Char(key),
                                            &authority_guard,
                                        )
                                    };
                                    match outcome {
                                        CatalogLeaderOutcome::Invoked { action_id, .. } => {
                                            props.on_action.call(action_id);
                                        }
                                        CatalogLeaderOutcome::Stale(reason) => {
                                            props.on_stale.call(reason);
                                        }
                                        CatalogLeaderOutcome::Consumed
                                        | CatalogLeaderOutcome::Unbound => {}
                                    }
                                }
                            },
                            span { class: "met-leader-key", "{key}" }
                            span { class: "met-leader-label",
                                "{label}"
                                if is_submenu { "…" }
                            }
                        }
                    }
                }

                div {
                    class: "met-leader-hint",
                    "{hint}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID;
    use ratcore::action_registry::ActionDescriptor;
    use ratcore::action_registry::ActionSource;
    use ratcore::action_registry::BindingCatalogBuilder;
    use ratcore::action_registry::LEADER_TRANSIENT_LAYER_ID;
    use ratcore::action_registry::parse_key_sequence;

    use super::*;

    fn authority() -> CatalogInput {
        let actions = vec![
            ActionDescriptor::new("workspace.save", "Save", ActionSource::new("test")),
            ActionDescriptor::new("workspace.open", "Open", ActionSource::new("test")),
        ];
        let defaults = BindingCatalogBuilder::application_defaults(1)
            .with_leader_layer()
            .bind(APPLICATION_DEFAULT_LAYER_ID, "workspace.save", "Ctrl+s")
            .expect("default save binding")
            .bind(LEADER_TRANSIENT_LAYER_ID, "workspace.save", "s")
            .expect("leader save binding")
            .bind(LEADER_TRANSIENT_LAYER_ID, "workspace.open", "o")
            .expect("leader open binding");
        CatalogInput::new(actions, defaults, 1, ActionRendererAdapter::Meteorite).expect("accepted showcase authority")
    }

    fn open(authority: &CatalogInput) -> CatalogLeader {
        CatalogLeader::open(authority.catalog(), authority.registry(), authority.active()).expect("leader menu")
    }

    #[test]
    fn catalog_leader_selection_dispatches_an_action_id() {
        let authority = authority();
        let mut leader = open(&authority);

        let outcome = apply_catalog_menu_input(&mut leader, MenuInput::Char('s'), &authority);

        assert_eq!(outcome.invoked_action().map(ActionId::as_str), Some("workspace.save"));
        assert!(outcome.dispatch().is_some());
    }

    #[test]
    fn stale_generation_selection_emits_no_action_callback() {
        let mut authority = authority();
        let mut leader = open(&authority);
        let binding = authority
            .catalog()
            .bindings()
            .iter()
            .find(|binding| binding.action_id.as_str() == "workspace.save")
            .expect("save binding")
            .id
            .clone();
        let edit = authority.rebind(&binding, parse_key_sequence("g s").expect("two-stroke sequence"));
        assert!(edit.accepted, "{:?}", edit.diagnostics);
        let mut callbacks: Vec<ActionId> = Vec::new();

        let outcome = apply_catalog_menu_input(&mut leader, MenuInput::Char('s'), &authority);
        if let Some(action_id) = outcome.invoked_action() {
            callbacks.push(action_id.clone());
        }

        assert!(callbacks.is_empty(), "{callbacks:?}");
        assert!(matches!(outcome, CatalogLeaderOutcome::Stale(_)), "{outcome:?}");
    }
}
