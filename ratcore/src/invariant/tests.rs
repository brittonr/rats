const ACTION_SAVE: &str = "file.save";
const ACTION_OPEN: &str = "file.open";
const ACTION_SOURCE: &str = "builtin";
const ACTION_SAVE_KEY: &str = "s";
const ACTION_OPEN_KEY: &str = "o";
const ACTION_MODIFIER: &str = "Ctrl";
#[test]
fn semantic_ids_preserve_text_order_hash_and_borrowed_lookup() {
    let save = crate::action_registry::ActionId::new(ACTION_SAVE);
    let open = crate::action_registry::ActionId::new(ACTION_OPEN);
    let map = std::collections::BTreeMap::from([(save.clone(), "save"), (open.clone(), "open")]);
    let hashed = std::collections::HashSet::from([save.clone(), open]);

    assert_eq!(save.as_str(), ACTION_SAVE);
    assert_eq!(save.to_string(), ACTION_SAVE);
    assert_eq!(map.get(ACTION_SAVE), Some(&"save"));
    assert!(hashed.contains(&save));
    assert_eq!(map.keys().next().map(|id| id.as_str()), Some(ACTION_OPEN));
}

#[test]
fn duplicate_action_id_reports_stable_issue_and_keeps_unrelated_action() {
    let registry = crate::action_registry::build_registry(vec![
        action(ACTION_SAVE),
        crate::action_registry::ActionDescriptor::new(ACTION_SAVE, "Save Copy", source()),
        action(ACTION_OPEN),
    ]);

    assert!(!registry.is_valid());
    assert!(registry.snapshot.action_by_raw_id(ACTION_SAVE).is_none());
    assert!(registry.snapshot.action_by_raw_id(ACTION_OPEN).is_some());
    let issue = registry
        .issues
        .iter()
        .find(|issue| issue.code == crate::action_registry::ActionRegistryIssueCode::DuplicateId)
        .expect("duplicate ID issue is reported");
    assert_eq!(issue.action_ids, vec![ACTION_SAVE.to_string()]);
    assert_eq!(issue.field.as_deref(), Some("id"));
}

fn source() -> crate::action_registry::ActionSource {
    crate::action_registry::ActionSource::new(ACTION_SOURCE)
}

fn action(id: &str) -> crate::action_registry::ActionDescriptor {
    let key = if id == ACTION_OPEN {
        ACTION_OPEN_KEY
    } else {
        ACTION_SAVE_KEY
    };
    crate::action_registry::ActionDescriptor::new(id, id, source()).with_shortcut(
        crate::action_registry::ActionShortcut::global(key, vec![ACTION_MODIFIER.to_string()]),
    )
}
