use super::*;

const VIEWPORT_WIDTH_PX: u32 = 360;
const VIEWPORT_HEIGHT_PX: u32 = 640;
const SAFE_TOP_PX: i32 = 24;
const SAFE_BOTTOM_PX: i32 = 16;
const KEYBOARD_HEIGHT_PX: u32 = 260;
const FOCUSED_BOTTOM_PX: u32 = 520;
const NARROW_WIDTH_PX: u32 = 80;
const SHORT_VIEWPORT_PX: u32 = 120;
const DETENT_COLLAPSED_PX: u32 = 180;
const DETENT_MIDDLE_PX: u32 = 360;
const DETENT_EXPANDED_PX: u32 = 560;
const CONTENT_MIN_PX: u32 = 160;
const DRAG_DELTA_PX: i32 = 20;
const PULL_DISTANCE_PX: u32 = 96;
const PULL_THRESHOLD_PX: u32 = 80;
const SWIPE_TRAVEL_PX: i32 = -96;
const SWIPE_MAX_PX: u32 = 144;
const SWIPE_THRESHOLD_PX: u32 = 72;
const ZERO_PX: u32 = 0;
const DUPLICATE_ID: &str = "duplicate";
const HOME_ID: &str = "home";
const SEARCH_QUERY: &str = "Note";
const NORMALIZED_QUERY: &str = "note";

#[test]
fn insets_and_keyboard_projection_reports_bounds() {
    let input = safe_input();

    let projection = project_safe_area(&input);

    assert_eq!(projection.kind, PrimitiveKind::KeyboardAvoidingView);
    assert_eq!(projection.padding.top_px, u32_from_i32(SAFE_TOP_PX));
    assert_eq!(projection.padding.bottom_px, u32_from_i32(SAFE_BOTTOM_PX));
    assert!(projection.bounds.height_px < VIEWPORT_HEIGHT_PX);
    assert!(diagnostic_absent(&projection, DiagnosticCode::InvalidGeometry));
}

#[test]
fn insets_reject_invalid_or_zero_viewports() {
    let mut input = safe_input();
    input.viewport.height_px = ZERO_PX;
    input.insets.top_px = -SAFE_TOP_PX;

    let projection = project_safe_area(&input);

    assert!(diagnostic_present(&projection, DiagnosticCode::TinyViewport));
    assert!(diagnostic_present(&projection, DiagnosticCode::InvalidGeometry));
    assert!(diagnostic_present(&projection, DiagnosticCode::KeyboardOccludesContent));
}

#[test]
fn bars_project_actions_routes_and_diagnostics() {
    let app_projection = project_app_bar(&AppBarInput {
        viewport_width_px: VIEWPORT_WIDTH_PX,
        safe_top_px: u32_from_i32(SAFE_TOP_PX),
        title: "Inbox".to_string(),
        subtitle: Some("Today".to_string()),
        wants_back: true,
        can_go_back: true,
        actions: vec![action("compose", ActionRole::Primary)],
    });
    let nav_projection = project_bottom_navigation(&BottomNavigationInput {
        viewport_width_px: VIEWPORT_WIDTH_PX,
        safe_bottom_px: u32_from_i32(SAFE_BOTTOM_PX),
        selected_id: HOME_ID.to_string(),
        routes: vec![option(HOME_ID), option("search"), option("settings")],
    });

    assert_eq!(app_projection.intents.first(), Some(&Intent::Navigate("back".to_string())));
    assert_eq!(nav_projection.items.len(), route_count());
    assert!(nav_projection.items.iter().any(|item| item.active && item.id == HOME_ID));
    assert!(diagnostic_absent(&nav_projection, DiagnosticCode::Overflow));
}

#[test]
fn bars_reject_missing_titles_duplicate_routes_and_overflow() {
    let app_projection = project_app_bar(&AppBarInput {
        viewport_width_px: NARROW_WIDTH_PX,
        safe_top_px: ZERO_PX,
        title: String::new(),
        subtitle: None,
        wants_back: true,
        can_go_back: false,
        actions: vec![
            action(DUPLICATE_ID, ActionRole::Normal),
            action(DUPLICATE_ID, ActionRole::Normal),
        ],
    });
    let nav_projection = project_bottom_navigation(&BottomNavigationInput {
        viewport_width_px: NARROW_WIDTH_PX,
        safe_bottom_px: ZERO_PX,
        selected_id: "hidden".to_string(),
        routes: vec![
            option(HOME_ID),
            option("hidden").hidden(),
            option(DUPLICATE_ID),
            option(DUPLICATE_ID),
        ],
    });

    assert!(diagnostic_present(&app_projection, DiagnosticCode::MissingTitle));
    assert!(diagnostic_present(&app_projection, DiagnosticCode::CannotNavigateBack));
    assert!(diagnostic_present(&nav_projection, DiagnosticCode::DuplicateIdentifier));
    assert!(diagnostic_present(&nav_projection, DiagnosticCode::Overflow));
}

#[test]
fn overlays_project_actions_detents_and_fab_intents() {
    let sheet = project_action_sheet(&ActionSheetInput {
        groups: vec![vec![
            action("share", ActionRole::Normal),
            action("cancel", ActionRole::Cancel),
        ]],
        selected_id: Some("share".to_string()),
        require_cancel: true,
        safe_bottom_px: u32_from_i32(SAFE_BOTTOM_PX),
    });
    let detent = project_bottom_sheet(&BottomSheetInput {
        viewport_height_px: VIEWPORT_HEIGHT_PX,
        detents_px: vec![DETENT_COLLAPSED_PX, DETENT_MIDDLE_PX, DETENT_EXPANDED_PX],
        current_detent_px: DETENT_MIDDLE_PX,
        content_min_px: CONTENT_MIN_PX,
        pointer_active: true,
        drag_delta_px: DRAG_DELTA_PX,
    });
    let launcher = project_floating_action(&FloatingActionInput {
        viewport: viewport(),
        primary: action("create", ActionRole::Primary),
        secondary: vec![action("scan", ActionRole::Secondary)],
        expanded: true,
        safe_bottom_px: u32_from_i32(SAFE_BOTTOM_PX),
        bottom_navigation_height_px: u32_from_i32(SAFE_BOTTOM_PX),
        bottom_sheet_top_px: None,
    });

    assert!(sheet.items.iter().any(|item| item.active));
    assert_eq!(detent.state_label, "dragging");
    assert!(launcher.intents.contains(&Intent::Activate("create".to_string())));
    assert!(launcher.items.len() > single_item_count());
}

#[test]
fn overlays_reject_malformed_actions_detents_and_collisions() {
    let sheet = project_action_sheet(&ActionSheetInput {
        groups: vec![vec![action("delete-row", ActionRole::Normal).disabled("locked")]],
        selected_id: Some("missing".to_string()),
        require_cancel: true,
        safe_bottom_px: ZERO_PX,
    });
    let detent = project_bottom_sheet(&BottomSheetInput {
        viewport_height_px: SHORT_VIEWPORT_PX,
        detents_px: vec![DETENT_MIDDLE_PX, DETENT_COLLAPSED_PX],
        current_detent_px: DETENT_COLLAPSED_PX,
        content_min_px: CONTENT_MIN_PX,
        pointer_active: false,
        drag_delta_px: DRAG_DELTA_PX,
    });
    let launcher = project_floating_action(&FloatingActionInput {
        viewport: viewport(),
        primary: action("create", ActionRole::Primary).disabled("offline"),
        secondary: vec![
            action(DUPLICATE_ID, ActionRole::Secondary),
            action(DUPLICATE_ID, ActionRole::Secondary),
        ],
        expanded: true,
        safe_bottom_px: ZERO_PX,
        bottom_navigation_height_px: ZERO_PX,
        bottom_sheet_top_px: Some(VIEWPORT_HEIGHT_PX),
    });

    assert!(diagnostic_present(&sheet, DiagnosticCode::MissingCancelAction));
    assert!(diagnostic_present(&sheet, DiagnosticCode::MissingRoleMetadata));
    assert!(diagnostic_present(&detent, DiagnosticCode::StaleInteraction));
    assert!(diagnostic_present(&launcher, DiagnosticCode::DisabledInteraction));
}

#[test]
fn choice_search_and_gesture_scenarios_project_intents() {
    let segmented = project_segmented(&SegmentedInput {
        options: vec![option("all"), option("open"), option("closed")],
        selected_id: Some("open".to_string()),
        required: true,
        viewport_width_px: VIEWPORT_WIDTH_PX,
    });
    let chips = project_chips(&ChipsInput {
        chips: vec![option("bug").badge("2"), option("docs")],
        active_ids: vec!["bug".to_string()],
        allow_wrap: true,
        viewport_width_px: VIEWPORT_WIDTH_PX,
    });
    let search = project_search(&search_input(NORMALIZED_QUERY));
    let refresh = project_refresh(&RefreshInput {
        enabled: true,
        at_start_edge: true,
        primary_pointer: true,
        refresh_in_flight: false,
        canceled: false,
        pull_distance_px: PULL_DISTANCE_PX,
        threshold_px: PULL_THRESHOLD_PX,
    });
    let swipe = project_swipe(&swipe_input(Some("archive")));

    assert!(segmented.items.iter().any(|item| item.active && item.id == "open"));
    assert_eq!(chips.items.first().and_then(|item| item.badge.as_deref()), Some("2"));
    assert!(search.intents.contains(&Intent::Submit(NORMALIZED_QUERY.to_string())));
    assert_eq!(refresh.intents, vec![Intent::Refresh]);
    assert_eq!(swipe.intents, vec![Intent::Commit("archive".to_string())]);
}

#[test]
fn choice_search_and_gesture_validation_reports_failures() {
    let segmented = project_segmented(&SegmentedInput {
        options: vec![option(DUPLICATE_ID), option(DUPLICATE_ID).disabled()],
        selected_id: Some(DUPLICATE_ID.to_string()),
        required: true,
        viewport_width_px: NARROW_WIDTH_PX,
    });
    let chips = project_chips(&ChipsInput {
        chips: vec![option("bug").disabled()],
        active_ids: vec!["missing".to_string(), "bug".to_string()],
        allow_wrap: false,
        viewport_width_px: NARROW_WIDTH_PX,
    });
    let mut search_input = search_input("old");
    search_input.query = SEARCH_QUERY.to_string();
    search_input.keyboard_top_px = SHORT_VIEWPORT_PX;
    search_input.list_bottom_px = VIEWPORT_HEIGHT_PX;
    let search = project_search(&search_input);
    let refresh = project_refresh(&RefreshInput {
        enabled: false,
        at_start_edge: false,
        primary_pointer: false,
        refresh_in_flight: true,
        canceled: true,
        pull_distance_px: ZERO_PX,
        threshold_px: PULL_THRESHOLD_PX,
    });
    let swipe = project_swipe(&swipe_input(Some("missing")));

    assert!(diagnostic_present(&segmented, DiagnosticCode::DuplicateIdentifier));
    assert!(diagnostic_present(&chips, DiagnosticCode::MissingSelectedIdentifier));
    assert!(diagnostic_present(&search, DiagnosticCode::KeyboardOccludesContent));
    assert!(diagnostic_present(&refresh, DiagnosticCode::InFlight));
    assert!(diagnostic_present(&swipe, DiagnosticCode::MissingSelectedIdentifier));
}

#[test]
fn a_stale_or_out_of_range_swipe_reports_a_diagnostic_and_commits_nothing() {
    let mut stale = swipe_input(Some("archive"));
    stale.stale_capture = true;
    let mut overshoot = swipe_input(Some("archive"));
    overshoot.travel_px = -i32::try_from(SWIPE_MAX_PX + 1).expect("test bound fits i32");

    let stale = project_swipe(&stale);
    let overshoot = project_swipe(&overshoot);

    assert!(diagnostic_present(&stale, DiagnosticCode::StaleInteraction));
    assert_eq!(stale.intents, vec![Intent::Cancel]);
    assert!(diagnostic_present(&overshoot, DiagnosticCode::OutOfBounds));
    assert_eq!(overshoot.intents, vec![Intent::Cancel]);
}

#[test]
fn shell_class_helpers_reflect_projection_and_item_state() {
    let projection = project_segmented(&SegmentedInput {
        options: vec![option("all"), option("open").disabled()],
        selected_id: Some("all".to_string()),
        required: true,
        viewport_width_px: VIEWPORT_WIDTH_PX,
    });
    let classes = projection_classes(&projection, "consumer");
    let item_classes_text = item_classes(&projection.items[usize::default()]);

    assert!(classes.contains("met-mobile-segmented-control"));
    assert!(classes.contains("consumer"));
    assert!(item_classes_text.contains("met-mobile-active"));
}

/// What a click on every item of `projection` emits, in item order.
fn clicked_intents(projection: &Projection) -> Vec<Option<Intent>> {
    projection.items.iter().map(|item| shell::intent_for_item(&projection.intents, item)).collect()
}

#[test]
fn action_sheet_cancel_button_emits_the_cancel_intent() {
    let sheet = project_action_sheet(&ActionSheetInput {
        groups: vec![vec![
            action("share", ActionRole::Normal),
            action("cancel", ActionRole::Cancel),
        ]],
        selected_id: None,
        require_cancel: true,
        safe_bottom_px: ZERO_PX,
    });

    assert_eq!(clicked_intents(&sheet), vec![Some(Intent::Activate("share".to_string())), Some(Intent::Cancel)]);
}

#[test]
fn app_bar_back_and_action_buttons_emit_intents() {
    let app_bar = project_app_bar(&AppBarInput {
        viewport_width_px: VIEWPORT_WIDTH_PX,
        safe_top_px: ZERO_PX,
        title: "Inbox".to_string(),
        subtitle: None,
        wants_back: true,
        can_go_back: true,
        actions: vec![
            action("compose", ActionRole::Primary),
            action("archive", ActionRole::Normal).disabled("nothing to archive"),
        ],
    });

    let labels: Vec<_> = app_bar.items.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(labels, vec!["back", "compose", "archive"]);
    // A disabled action stays visible but offers no intent.
    let expected = vec![
        Some(Intent::Navigate("back".to_string())),
        Some(Intent::Activate("compose".to_string())),
        None,
    ];
    assert_eq!(clicked_intents(&app_bar), expected);
}

#[test]
fn app_bar_without_back_has_no_back_button() {
    let app_bar = project_app_bar(&AppBarInput {
        viewport_width_px: VIEWPORT_WIDTH_PX,
        safe_top_px: ZERO_PX,
        title: "Inbox".to_string(),
        subtitle: None,
        wants_back: false,
        can_go_back: true,
        actions: vec![action("compose", ActionRole::Primary)],
    });

    assert_eq!(clicked_intents(&app_bar), vec![Some(Intent::Activate("compose".to_string()))]);
}

#[test]
fn every_search_suggestion_and_recent_row_emits_a_select_intent() {
    let mut input = search_input(NORMALIZED_QUERY);
    input.suggestions.push(SuggestionSpec::new("note-2", "Note two", NORMALIZED_QUERY));
    input.selected_id = None;

    let results = project_search(&input);
    let expected = vec![
        Some(Intent::Select("note-1".to_string())),
        Some(Intent::Select("note-2".to_string())),
    ];
    assert_eq!(clicked_intents(&results), expected);

    // With an empty query the recent rows are listed instead.
    input.query = String::new();
    input.allow_empty_submit = true;
    input.suggestions = Vec::new();
    let recents = project_search(&input);
    assert_eq!(clicked_intents(&recents), vec![Some(Intent::Select("recent:recent".to_string()))]);
}

fn safe_input() -> SafeAreaInput {
    SafeAreaInput {
        viewport: viewport(),
        insets: SignedInsets {
            top_px: SAFE_TOP_PX,
            right_px: i32::default(),
            bottom_px: SAFE_BOTTOM_PX,
            left_px: i32::default(),
        },
        protect_top: true,
        protect_right: false,
        protect_bottom: true,
        protect_left: false,
        keyboard_height_px: KEYBOARD_HEIGHT_PX,
        keyboard_open: true,
        focused_bottom_px: FOCUSED_BOTTOM_PX,
        avoid_keyboard: true,
    }
}

fn search_input(suggestion_query: &str) -> SearchInput {
    SearchInput {
        query: SEARCH_QUERY.to_string(),
        focused: true,
        suggestions: vec![SuggestionSpec::new("note-1", "Note one", suggestion_query)],
        recent_queries: vec!["recent".to_string()],
        selected_id: Some("note-1".to_string()),
        min_query_chars: u32::default(),
        max_query_chars: VIEWPORT_WIDTH_PX,
        allow_empty_submit: false,
        keyboard_top_px: VIEWPORT_HEIGHT_PX,
        list_bottom_px: SHORT_VIEWPORT_PX,
    }
}

fn swipe_input(commit_action_id: Option<&str>) -> SwipeInput {
    SwipeInput {
        disabled: false,
        pointer_active: true,
        stale_capture: false,
        travel_px: SWIPE_TRAVEL_PX,
        max_travel_px: SWIPE_MAX_PX,
        threshold_px: SWIPE_THRESHOLD_PX,
        leading_actions: vec![action("pin", ActionRole::Secondary)],
        trailing_actions: vec![action("archive", ActionRole::Secondary)],
        commit_action_id: commit_action_id.map(ToString::to_string),
    }
}

fn viewport() -> Viewport {
    Viewport {
        width_px: VIEWPORT_WIDTH_PX,
        height_px: VIEWPORT_HEIGHT_PX,
    }
}

fn action(id: &str, role: ActionRole) -> ActionSpec {
    ActionSpec::new(id, id, role)
}

fn option(id: &str) -> OptionSpec {
    OptionSpec::new(id, id)
}

fn diagnostic_present(projection: &Projection, code: DiagnosticCode) -> bool {
    projection.diagnostics.iter().any(|diagnostic| diagnostic.code == code)
}

fn diagnostic_absent(projection: &Projection, code: DiagnosticCode) -> bool {
    !diagnostic_present(projection, code)
}

fn route_count() -> usize {
    3
}

fn single_item_count() -> usize {
    1
}

fn u32_from_i32(value_px: i32) -> u32 {
    u32::try_from(value_px).unwrap_or_default()
}
