use dioxus::prelude::*;
use met_layout::VStack;
use met_widgets::Badge;
use met_widgets::Card;
use met_widgets::CardBody;
use met_widgets::CardHeader;
use met_widgets::MobileActionRole as Role;
use met_widgets::MobileActionSheet;
use met_widgets::MobileActionSheetInput;
use met_widgets::MobileActionSpec;
use met_widgets::MobileAppBar;
use met_widgets::MobileAppBarInput;
use met_widgets::MobileBottomNavigation;
use met_widgets::MobileBottomNavigationInput;
use met_widgets::MobileBottomSheet;
use met_widgets::MobileBottomSheetInput;
use met_widgets::MobileChipsInput;
use met_widgets::MobileFilterChips;
use met_widgets::MobileFloatingActionButton;
use met_widgets::MobileFloatingActionInput;
use met_widgets::MobileIntent as Intent;
use met_widgets::MobileKeyboardAvoidingView;
use met_widgets::MobileOptionSpec;
use met_widgets::MobilePrimitiveKind as Kind;
use met_widgets::MobileProjection as Projection;
use met_widgets::MobilePullToRefresh;
use met_widgets::MobileRefreshInput;
use met_widgets::MobileSafeArea;
use met_widgets::MobileSafeAreaInput;
use met_widgets::MobileSearchBar;
use met_widgets::MobileSearchInput;
use met_widgets::MobileSegmentedControl;
use met_widgets::MobileSegmentedInput;
use met_widgets::MobileSignedInsets;
use met_widgets::MobileSuggestionSpec;
use met_widgets::MobileSwipeInput;
use met_widgets::MobileSwipeableListItem;
use met_widgets::MobileViewport;
use met_widgets::project_mobile_action_sheet;
use met_widgets::project_mobile_app_bar;
use met_widgets::project_mobile_bottom_navigation;
use met_widgets::project_mobile_bottom_sheet;
use met_widgets::project_mobile_chips;
use met_widgets::project_mobile_floating_action;
use met_widgets::project_mobile_refresh;
use met_widgets::project_mobile_safe_area;
use met_widgets::project_mobile_search;
use met_widgets::project_mobile_segmented;
use met_widgets::project_mobile_swipe;

const VIEWPORT_WIDTH_PX: u32 = 390;
const VIEWPORT_HEIGHT_PX: u32 = 720;
const SAFE_TOP_PX: i32 = 24;
const SAFE_BOTTOM_PX: i32 = 20;
const KEYBOARD_HEIGHT_PX: u32 = 280;
const FOCUSED_BOTTOM_PX: u32 = 640;
const DETENT_COLLAPSED_PX: u32 = 220;
const DETENT_EXPANDED_PX: u32 = 620;
const REFRESH_PULL_PX: u32 = 96;
const REFRESH_THRESHOLD_PX: u32 = 80;
const SWIPE_TRAVEL_PX: i32 = -96;
const SWIPE_LIMIT_PX: u32 = 144;
const SWIPE_THRESHOLD_PX: u32 = 72;

#[component]
pub fn Demo() -> Element {
    let mut last_intent = use_signal(|| "none".to_string());
    let projections = showcase_projections();

    rsx! {
        VStack {
            Badge { "Last mobile intent: {last_intent}" }
            for projection in projections {
                ProjectionCard {
                    projection: projection,
                    on_intent: move |intent: Intent| last_intent.set(format!("{intent:?}")),
                }
            }
            Card {
                CardHeader { "Mobile evidence" }
                CardBody { "Ready, active, disabled, invalid, tiny-viewport, keyboard, safe-area, and accessibility states use the same renderer-neutral projection data as tests." }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct ProjectionCardProps {
    projection: Projection,
    on_intent: EventHandler<Intent>,
}

#[component]
fn ProjectionCard(props: ProjectionCardProps) -> Element {
    let title = format!("{:?}", props.projection.kind);
    let projection = props.projection.clone();

    rsx! {
        Card {
            CardHeader { {title.to_string()} }
            CardBody {
                ProjectionShell { projection: projection, on_intent: props.on_intent }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct ProjectionShellProps {
    projection: Projection,
    on_intent: EventHandler<Intent>,
}

#[component]
fn ProjectionShell(props: ProjectionShellProps) -> Element {
    match props.projection.kind {
        Kind::ActionSheet => rsx! { MobileActionSheet { projection: props.projection, on_intent: props.on_intent } },
        Kind::AppBar => rsx! { MobileAppBar { projection: props.projection, on_intent: props.on_intent } },
        Kind::BottomNavigation => {
            rsx! { MobileBottomNavigation { projection: props.projection, on_intent: props.on_intent } }
        }
        Kind::BottomSheet => rsx! { MobileBottomSheet { projection: props.projection, on_intent: props.on_intent } },
        Kind::FloatingActionButton => {
            rsx! { MobileFloatingActionButton { projection: props.projection, on_intent: props.on_intent } }
        }
        Kind::PullToRefresh => {
            rsx! { MobilePullToRefresh { projection: props.projection, on_intent: props.on_intent } }
        }
        Kind::SafeArea => rsx! { MobileSafeArea { projection: props.projection, on_intent: props.on_intent } },
        Kind::KeyboardAvoidingView => {
            rsx! { MobileKeyboardAvoidingView { projection: props.projection, on_intent: props.on_intent } }
        }
        Kind::SearchBar => rsx! { MobileSearchBar { projection: props.projection, on_intent: props.on_intent } },
        Kind::SegmentedControl => {
            rsx! { MobileSegmentedControl { projection: props.projection, on_intent: props.on_intent } }
        }
        Kind::FilterChips => rsx! { MobileFilterChips { projection: props.projection, on_intent: props.on_intent } },
        Kind::SwipeableListItem => {
            rsx! { MobileSwipeableListItem { projection: props.projection, on_intent: props.on_intent } }
        }
    }
}

fn showcase_projections() -> Vec<Projection> {
    vec![
        project_mobile_safe_area(&safe_input()),
        project_mobile_app_bar(&app_input()),
        project_mobile_bottom_navigation(&nav_input()),
        project_mobile_action_sheet(&sheet_input()),
        project_mobile_bottom_sheet(&detent_input()),
        project_mobile_floating_action(&launcher_input()),
        project_mobile_segmented(&segmented_input()),
        project_mobile_chips(&chips_input()),
        project_mobile_search(&search_input()),
        project_mobile_refresh(&refresh_input()),
        project_mobile_swipe(&swipe_input()),
    ]
}

fn safe_input() -> MobileSafeAreaInput {
    MobileSafeAreaInput {
        viewport: viewport(),
        insets: MobileSignedInsets {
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

fn app_input() -> MobileAppBarInput {
    MobileAppBarInput {
        viewport_width_px: VIEWPORT_WIDTH_PX,
        safe_top_px: u32_from_i32(SAFE_TOP_PX),
        title: "Inbox".to_string(),
        subtitle: Some("Mobile workflow".to_string()),
        wants_back: true,
        can_go_back: true,
        actions: vec![action("compose", Role::Primary), action("more", Role::Secondary)],
    }
}

fn nav_input() -> MobileBottomNavigationInput {
    MobileBottomNavigationInput {
        viewport_width_px: VIEWPORT_WIDTH_PX,
        safe_bottom_px: u32_from_i32(SAFE_BOTTOM_PX),
        selected_id: "home".to_string(),
        routes: vec![option("home").badge("3"), option("search"), option("settings")],
    }
}

fn sheet_input() -> MobileActionSheetInput {
    MobileActionSheetInput {
        groups: vec![vec![
            action("share", Role::Normal),
            action("delete", Role::Destructive),
            action("cancel", Role::Cancel),
        ]],
        selected_id: Some("share".to_string()),
        require_cancel: true,
        safe_bottom_px: u32_from_i32(SAFE_BOTTOM_PX),
    }
}

fn detent_input() -> MobileBottomSheetInput {
    MobileBottomSheetInput {
        viewport_height_px: VIEWPORT_HEIGHT_PX,
        detents_px: vec![DETENT_COLLAPSED_PX, DETENT_EXPANDED_PX],
        current_detent_px: DETENT_COLLAPSED_PX,
        content_min_px: DETENT_COLLAPSED_PX,
        pointer_active: true,
        drag_delta_px: i32::default(),
    }
}

fn launcher_input() -> MobileFloatingActionInput {
    MobileFloatingActionInput {
        viewport: viewport(),
        primary: action("create", Role::Primary),
        secondary: vec![action("scan", Role::Secondary), action("template", Role::Secondary)],
        expanded: true,
        safe_bottom_px: u32_from_i32(SAFE_BOTTOM_PX),
        bottom_navigation_height_px: u32_from_i32(SAFE_BOTTOM_PX),
        bottom_sheet_top_px: None,
    }
}

fn segmented_input() -> MobileSegmentedInput {
    MobileSegmentedInput {
        options: vec![option("all"), option("open"), option("closed").disabled()],
        selected_id: Some("open".to_string()),
        required: true,
        viewport_width_px: VIEWPORT_WIDTH_PX,
    }
}

fn chips_input() -> MobileChipsInput {
    MobileChipsInput {
        chips: vec![option("bug").badge("2"), option("docs"), option("blocked").disabled()],
        active_ids: vec!["bug".to_string()],
        allow_wrap: true,
        viewport_width_px: VIEWPORT_WIDTH_PX,
    }
}

fn search_input() -> MobileSearchInput {
    MobileSearchInput {
        query: "Note".to_string(),
        focused: true,
        suggestions: vec![MobileSuggestionSpec::new("note-1", "Note one", "note")],
        recent_queries: vec!["recent".to_string()],
        selected_id: Some("note-1".to_string()),
        min_query_chars: u32::default(),
        max_query_chars: VIEWPORT_WIDTH_PX,
        allow_empty_submit: false,
        keyboard_top_px: VIEWPORT_HEIGHT_PX,
        list_bottom_px: DETENT_COLLAPSED_PX,
    }
}

fn refresh_input() -> MobileRefreshInput {
    MobileRefreshInput {
        enabled: true,
        at_start_edge: true,
        primary_pointer: true,
        refresh_in_flight: false,
        canceled: false,
        pull_distance_px: REFRESH_PULL_PX,
        threshold_px: REFRESH_THRESHOLD_PX,
    }
}

fn swipe_input() -> MobileSwipeInput {
    MobileSwipeInput {
        disabled: false,
        pointer_active: true,
        stale_capture: false,
        travel_px: SWIPE_TRAVEL_PX,
        max_travel_px: SWIPE_LIMIT_PX,
        threshold_px: SWIPE_THRESHOLD_PX,
        leading_actions: vec![action("pin", Role::Secondary)],
        trailing_actions: vec![action("archive", Role::Secondary)],
        commit_action_id: Some("archive".to_string()),
    }
}

fn viewport() -> MobileViewport {
    MobileViewport {
        width_px: VIEWPORT_WIDTH_PX,
        height_px: VIEWPORT_HEIGHT_PX,
    }
}

fn action(id: &str, role: Role) -> MobileActionSpec {
    MobileActionSpec::new(id, id, role)
}

fn option(id: &str) -> MobileOptionSpec {
    MobileOptionSpec::new(id, id)
}

fn u32_from_i32(value_px: i32) -> u32 {
    u32::try_from(value_px).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED_PROJECTION_COUNT: usize = 11;

    #[test]
    fn projection_set_covers_mobile_showcase() {
        let projections = showcase_projections();

        assert_eq!(projections.len(), EXPECTED_PROJECTION_COUNT);
        assert!(projections.iter().any(|projection| projection.kind == Kind::SearchBar));
    }
}
