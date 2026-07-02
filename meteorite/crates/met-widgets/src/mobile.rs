//! Meteorite mobile UI primitives.
//!
//! The module splits each primitive into a pure projection core plus a thin
//! Dioxus shell that renders projection output and emits typed intents.

mod base;
mod choices;
mod find;
mod gesture;
mod layout;
mod overlays;
mod shell;

pub use base::ActionRole;
pub use base::ActionSpec;
pub use base::Bounds;
pub use base::Diagnostic;
pub use base::DiagnosticCode;
pub use base::Insets;
pub use base::Intent;
pub use base::ItemProjection;
pub use base::OptionSpec;
pub use base::PrimitiveKind;
pub use base::Projection;
pub use base::SignedInsets;
pub use base::Viewport;
pub use choices::ChipsInput;
pub use choices::SegmentedInput;
pub use choices::project_chips;
pub use choices::project_segmented;
pub use find::SearchInput;
pub use find::SuggestionSpec;
pub use find::project_search;
pub use gesture::RefreshInput;
pub use gesture::SwipeInput;
pub use gesture::project_refresh;
pub use gesture::project_swipe;
pub use layout::AppBarInput;
pub use layout::BottomNavigationInput;
pub use layout::SafeAreaInput;
pub use layout::project_app_bar;
pub use layout::project_bottom_navigation;
pub use layout::project_safe_area;
pub use overlays::ActionSheetInput;
pub use overlays::BottomSheetInput;
pub use overlays::FloatingActionInput;
pub use overlays::project_action_sheet;
pub use overlays::project_bottom_sheet;
pub use overlays::project_floating_action;
pub use shell::ActionSheet;
pub use shell::AppBar;
pub use shell::BottomNavigation;
pub use shell::BottomSheet;
pub use shell::FilterChips;
pub use shell::FloatingActionButton;
pub use shell::KeyboardAvoidingView;
pub use shell::PrimitiveProps;
pub use shell::PullToRefresh;
pub use shell::SafeArea;
pub use shell::SearchBar;
pub use shell::SegmentedControl;
pub use shell::SwipeableListItem;
pub use shell::item_classes;
pub use shell::projection_classes;

#[cfg(test)]
mod tests;
