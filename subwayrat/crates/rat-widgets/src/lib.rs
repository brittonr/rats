//! Small reusable TUI widgets for ratatui.

pub mod command_history;
pub mod command_palette;
pub mod confirm;
pub mod grid_select;
pub mod input;
pub mod loader;
pub mod notification;
pub mod notification_paint;
pub mod path_complete;
mod popup_chrome;
pub mod progress_bar;
pub mod scroll;
pub mod scrollable_list;
pub mod select_list;
pub mod slider;
pub mod tab_bar;
pub mod text_input;
pub mod theme;
pub mod tree_view;

pub use command_history::{
    COMMAND_HISTORY_CODEC_VERSION, CommandHistory, CommandHistoryApplyResult,
    CommandHistoryDiagnostic, CommandHistoryLoadOutcome, CommandHistorySaveOutcome,
    CommandHistorySnapshot,
};
pub use command_palette::{
    TerminalCommandPalette, TerminalPaletteKey, TerminalPaletteOutcome,
};
pub use confirm::ConfirmDialog;
pub use grid_select::{GridItem, GridSelect, GridSelectModel};
pub use input::{InputDialog, InputDialogModel};
pub use loader::{Loader, LoaderStyle};
pub use notification::{Notification, NotificationLevel, NotificationMoment};
pub use notification_paint::{
    NotificationStackIntent, NotificationStackLayout, NotificationStackOptions,
    NotificationStackWidget, NotificationToastLayout, layout_notification_stack,
    notification_stack_command, notification_stack_hit,
};
pub use path_complete::{
    CompletionCandidate, CompletionCasePolicy, CompletionDiagnostic, CompletionEntryEligibility,
    CompletionEntryId, CompletionEntrySnapshot, CompletionInputError, CompletionProjection,
    CompletionQuery, CompletionSnapshot, CompletionSnapshotState, MAX_COMPLETION_ENTRIES,
    MAX_COMPLETION_RESULTS, MAX_COMPLETION_TEXT_BYTES, project_path_completions,
};
pub use popup_chrome::semantics::{
    TerminalSemanticNode, TerminalSemanticProjection, project_terminal_semantics,
};
pub use progress_bar::ProgressBar;
pub use scroll::ScrollAnchor;
pub use scrollable_list::{ScrollableList, ScrollableListModel};
pub use select_list::{SelectList, SelectListModel};
pub use slider::Slider;
pub use tab_bar::{
    ProjectedTabBar, SubwayTabsAdapter, Tab, TabBar, TabBarModel, TerminalTabKey,
    normalize_terminal_tab_key, subway_tabs_adapter_receipt,
};
pub use text_input::{Completer, TextInput, TextInputModel};
pub use theme::WidgetTheme;
pub use tree_view::{TreeNode, TreeView, TreeViewModel};
