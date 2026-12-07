use super::*;

const SAVE_ID: &str = "file.save";
const OPEN_ID: &str = "file.open";
const QUIT_ID: &str = "app.quit";
const SOURCE_NAME: &str = "builtin";
const FILE_CATEGORY: &str = "file";
const APP_CATEGORY: &str = "app";
const DISABLED_REASON: &str = "workspace is read-only";

fn source() -> ActionSource {
    ActionSource::new(SOURCE_NAME).with_kind("core")
}

fn save_action() -> ActionDescriptor {
    ActionDescriptor::new(SAVE_ID, "Save", source())
        .with_description("Save the current file")
        .with_category(FILE_CATEGORY)
        .with_icon("save")
}

fn open_action() -> ActionDescriptor {
    ActionDescriptor::new(OPEN_ID, "Open", source()).with_category(FILE_CATEGORY)
}

fn quit_action() -> ActionDescriptor {
    ActionDescriptor::new(QUIT_ID, "Quit", source())
        .with_category(APP_CATEGORY)
        .with_enablement(ActionEnablement::Disabled {
            reason: DISABLED_REASON.to_string(),
        })
}

fn bindings() -> BindingCommandViews {
    let build = build_registry(vec![save_action(), open_action(), quit_action()]);
    assert!(build.is_valid(), "issues: {:?}", build.issues);
    let catalog = match accept_binding_catalog(
        BindingCatalogBuilder::application_defaults(1)
            .bind(APPLICATION_DEFAULT_LAYER_ID, SAVE_ID, "Ctrl+s")
            .expect("save binding")
            .bind(APPLICATION_DEFAULT_LAYER_ID, OPEN_ID, "Ctrl+o")
            .expect("open binding")
            .candidate(),
        &build.snapshot,
        None,
    )
    .snapshot
    {
        Some(catalog) => catalog,
        None => panic!("built-in bindings must be valid"),
    };
    let active = catalog
        .activate(
            1,
            vec![ActiveBindingLayer::new(APPLICATION_DEFAULT_LAYER_ID, 1)],
        )
        .expect("active defaults");
    project_binding_command_views(
        &catalog,
        &build.snapshot,
        &active,
        &RendererKeyCapabilities::subwayrat(),
    )
}

#[test]
fn snapshot_preserves_valid_metadata() {
    let build = build_registry(vec![save_action(), quit_action()]);
    assert!(build.is_valid(), "issues: {:?}", build.issues);
    let save = build.snapshot.action_by_raw_id(SAVE_ID).unwrap();
    assert_eq!(save.label, "Save");
    assert_eq!(save.description.as_deref(), Some("Save the current file"));
    assert_eq!(save.icon.as_deref(), Some("save"));
    assert_eq!(save.category, FILE_CATEGORY);
    assert_eq!(save.source.name, SOURCE_NAME);
    assert_eq!(save.source.kind.as_deref(), Some("core"));
    let quit = build.snapshot.action_by_raw_id(QUIT_ID).unwrap();
    assert_eq!(quit.enablement.disabled_reason(), Some(DISABLED_REASON));
}

#[test]
fn projections_keep_order_and_enablement() {
    let build = build_registry(vec![save_action(), quit_action(), open_action()]);
    assert!(build.is_valid(), "issues: {:?}", build.issues);
    let views = bindings();
    let palette_items = super::project_command_palette_items(&views);
    assert_eq!(palette_items[0].action_id, QUIT_ID);
    assert!(!palette_items[0].enabled);
    assert_eq!(
        palette_items[0].disabled_reason.as_deref(),
        Some(DISABLED_REASON)
    );
    assert_eq!(palette_items[1].action_id, OPEN_ID);
    assert!(palette_items[1].enabled);
    assert_eq!(palette_items[2].action_id, SAVE_ID);
    let keymap = super::project_keymap_bindings(&views);
    assert_eq!(keymap.len(), 2);
    assert!(keymap.iter().any(|binding| binding.action_id == SAVE_ID));
    assert!(keymap.iter().all(|binding| binding.action_id != QUIT_ID));
    let help = super::project_shortcut_help_sections(&views);
    assert_eq!(help.len(), 1);
    assert_eq!(help[0].category, FILE_CATEGORY);
    assert_eq!(help[0].entries.len(), 2);
}

#[test]
fn duplicate_ids_are_reported_and_omitted() {
    let duplicate = ActionDescriptor::new(SAVE_ID, "Save Copy", source());
    let build = build_registry(vec![save_action(), duplicate]);
    assert!(!build.is_valid());
    assert!(
        build
            .issues
            .iter()
            .any(|issue| issue.code == ActionRegistryIssueCode::DuplicateId)
    );
    assert!(build.snapshot.action_by_raw_id(SAVE_ID).is_none());
}

#[test]
fn ids_with_surrounding_whitespace_are_not_registered() {
    let padded = |label: &str| ActionDescriptor::new(" file.save", label, source());
    let build = build_registry(vec![padded("Save"), padded("Save Copy")]);
    assert!(!build.is_valid());
    assert!(
        build
            .issues
            .iter()
            .any(|issue| issue.code == ActionRegistryIssueCode::MalformedId)
    );
    assert!(build.snapshot.actions().is_empty(), "{:?}", build.snapshot);

    let trailing = ActionDescriptor::new("file.save ", "Save Copy", source());
    let build = build_registry(vec![save_action(), trailing]);
    assert!(!build.is_valid());
    let ids = build
        .snapshot
        .actions()
        .iter()
        .map(|action| action.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, [SAVE_ID]);
}

#[test]
fn malformed_descriptor_reports_field_diagnostics() {
    let malformed = ActionDescriptor::new("", "", ActionSource::new("")).with_category("");
    let build = build_registry(vec![malformed]);
    assert!(!build.is_valid());
    let codes = build
        .issues
        .iter()
        .map(|issue| issue.code)
        .collect::<std::collections::BTreeSet<_>>();
    assert!(codes.contains(&ActionRegistryIssueCode::EmptyId));
    assert!(codes.contains(&ActionRegistryIssueCode::EmptyLabel));
    assert!(codes.contains(&ActionRegistryIssueCode::EmptyCategory));
    assert!(codes.contains(&ActionRegistryIssueCode::EmptySource));
    assert!(build.snapshot.actions().is_empty());
}

#[test]
fn disabled_actions_stay_visible_without_bindings() {
    let views = bindings();
    let disabled_item = super::project_command_palette_items(&views)
        .into_iter()
        .find(|item| item.action_id == QUIT_ID)
        .unwrap();
    assert!(!disabled_item.enabled);
    assert_eq!(
        disabled_item.disabled_reason.as_deref(),
        Some(DISABLED_REASON)
    );
    assert!(disabled_item.bindings.is_empty());
}
