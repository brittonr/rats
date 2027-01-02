mod fixtures;
mod keys;
mod pointer;

use std::time::Duration;

use rat_agenda::{AgendaItem, AgendaState};
use rat_datepicker::{CalendarGridState, RepeaterInputState, TimeInputState};
use rat_editor::Editor;
use rat_keymap::Keymap;
use rat_outline::OutlineState;
use rat_scrolltile::{Strip, StripConfig, WindowId};
use rat_spinner::{SpinnerPreset, SpinnerSpec, SpinnerState};
use rat_spreadsheet::{Clipboard as SheetClipboard, SpreadsheetState};
use rat_table::DataTable;
use rat_tree::{SimpleTree, TreeAction, TreeState as RatTreeState};
use rat_widgets::{
    ConfirmDialog, GridSelect, Notification, NotificationMoment, ScrollableList, SelectList,
    TabBar, TextInput, TreeView, WidgetTheme,
};
use ratatui::style::{Color, Modifier, Style};

use crate::application;
use crate::extras;
use crate::interaction_surface;
use crate::tab_shell;
use crate::terminal_ide::{TerminalIdeShowcaseState, app_catalog_input};
#[cfg(feature = "typst")]
use crate::typst_panel;

pub(crate) use pointer::{SHEET_GRID_TARGET_ID, TAB_BAR_TARGET_ID};

const LOADER_PRESETS: &[SpinnerPreset] = &[
    SpinnerPreset::Dots,
    SpinnerPreset::Line,
    SpinnerPreset::Pulse,
    SpinnerPreset::Arrow,
    SpinnerPreset::Bounce,
];

const CUSTOM_LOADER_FRAMES: &[&str] = &["[   ]", "[=  ]", "[== ]", "[===]", "[ ==]", "[  =]"];

pub(crate) struct App {
    pub(crate) tab_bar: TabBar,
    pub(crate) theme: WidgetTheme,
    pub(crate) running: bool,
    pub(crate) tick: u64,
    pub(crate) focus: usize,

    /// Viewport accepted from the last resize message; the extent every draw
    /// works inside.
    pub(crate) viewport: ratcore::viewport::Viewport,

    /// Retained renderer-owned interaction surface from the last successful
    /// draw; the only geometry pointer input routes through.
    pub(crate) interaction: interaction_surface::RetainedSurfaceState,
    /// One accepted application catalog for terminal IDE and tree actions.
    pub(crate) catalog_input: ratcore::action_registry::CatalogInput,

    // Widgets tab
    pub(crate) progress: f64,
    pub(crate) progress_dir: f64,
    pub(crate) slider_val: f64,
    pub(crate) loader: SpinnerState,
    pub(crate) custom_loader: SpinnerState,
    pub(crate) loader_preset: SpinnerPreset,
    pub(crate) loader_reversed: bool,
    pub(crate) loader_interval: Duration,
    pub(crate) scrollable: ScrollableList,
    pub(crate) notifications: Vec<Notification>,
    pub(crate) notification_epoch: std::time::Instant,

    // Inputs tab
    pub(crate) text_input: TextInput,
    pub(crate) select_list: SelectList,
    pub(crate) grid: GridSelect,

    // Table tab
    pub(crate) data_table: DataTable,

    // Spreadsheet tab
    pub(crate) sheet_state: SpreadsheetState,
    pub(crate) sheet_clip: SheetClipboard,

    // Editor tab
    pub(crate) editor: Editor,

    // Dialogs tab
    pub(crate) confirm: ConfirmDialog,
    pub(crate) input_dialog: rat_widgets::InputDialog,
    pub(crate) tree_view: TreeView,

    // Tree tab
    pub(crate) rat_tree_data: SimpleTree,
    pub(crate) rat_tree_state: RatTreeState,
    pub(crate) rat_tree_keymap: Keymap<TreeAction, ()>,

    // Tiler tab
    pub(crate) tiler_strip: Strip,
    pub(crate) tiler_windows: Vec<(WindowId, String, Color)>,
    pub(crate) tiler_next_panel: usize,

    // Outline tab
    pub(crate) outline_state: OutlineState,

    // Agenda tab
    pub(crate) agenda_state: AgendaState,
    pub(crate) agenda_items: Vec<AgendaItem>,

    // DatePicker tab
    pub(crate) calendar_state: CalendarGridState,
    pub(crate) time_state: TimeInputState,
    pub(crate) repeater_state: RepeaterInputState,

    // Terminal IDE tab
    pub(crate) terminal_ide_state: TerminalIdeShowcaseState,

    // Misc tab
    pub(crate) last_key: String,

    // Extras tab
    pub(crate) extras: extras::ExtrasState,

    /// Observable platform motion preference supplied by the shell.
    pub(crate) motion: ratcore::animation_parity::AnimationMotionPreference,
    /// Whether the one-shot motion observation has been delivered.
    pub(crate) motion_observed: bool,

    /// Default-off Typst preview tab. Compiles only on the update path.
    #[cfg(feature = "typst")]
    pub(crate) typst: typst_panel::TypstPreviewPanel,
}

impl App {
    pub(crate) fn new() -> Self {
        let (rat_tree_data, rat_tree_state, rat_tree_keymap) = fixtures::build_rat_tree();
        let (agenda_state, agenda_items) = fixtures::build_agenda();
        let (calendar_state, time_state, repeater_state) = fixtures::build_datepicker();

        Self {
            tab_bar: TabBar::new(tab_shell::tab_labels())
                .with_active_style(
                    Style::default()
                        .fg(Color::Rgb(100, 149, 237))
                        .add_modifier(Modifier::BOLD),
                )
                .with_inactive_style(Style::default().fg(Color::Rgb(140, 140, 140)))
                .with_border_color(Color::Rgb(100, 149, 237)),
            theme: fixtures::default_theme(),
            running: true,
            tick: 0,
            focus: 0,
            viewport: ratcore::viewport::Viewport::default(),
            interaction: interaction_surface::RetainedSurfaceState::new(),
            catalog_input: app_catalog_input(),
            progress: 0.0,
            progress_dir: 0.004,
            slider_val: 0.35,
            loader: SpinnerState::new(),
            custom_loader: SpinnerState::new(),
            loader_preset: SpinnerPreset::Dots,
            loader_reversed: false,
            loader_interval: Duration::from_millis(80),
            scrollable: fixtures::build_scrollable(),
            notifications: Vec::new(),
            notification_epoch: std::time::Instant::now(),
            text_input: fixtures::build_text_input(),
            select_list: fixtures::build_select_list(),
            grid: fixtures::build_grid(),
            data_table: fixtures::build_data_table(),
            sheet_state: fixtures::build_sheet_state(),
            sheet_clip: SheetClipboard::default(),
            editor: fixtures::build_editor(),
            confirm: ConfirmDialog::new("Apply changes to the configuration?"),
            input_dialog: rat_widgets::InputDialog::new("Search"),
            tree_view: fixtures::build_tree_view(),
            rat_tree_data,
            rat_tree_state,
            rat_tree_keymap,
            tiler_strip: Strip::new(StripConfig::default()),
            tiler_windows: Vec::new(),
            tiler_next_panel: 0,
            outline_state: fixtures::build_outline_state(),
            agenda_state,
            agenda_items,
            calendar_state,
            time_state,
            repeater_state,
            terminal_ide_state: TerminalIdeShowcaseState::default(),
            last_key: String::new(),
            extras: extras::ExtrasState::new(),
            motion: ratcore::animation_parity::AnimationMotionPreference::FullMotion,
            motion_observed: false,
            #[cfg(feature = "typst")]
            typst: typst_panel::TypstPreviewPanel::new(),
        }
    }

    pub(crate) fn loader_spinner(&self) -> SpinnerSpec<'static> {
        SpinnerSpec::new(self.loader_preset)
            .with_interval(self.loader_interval)
            .with_reversed(self.loader_reversed)
    }

    pub(crate) fn custom_loader_spinner() -> SpinnerSpec<'static> {
        SpinnerSpec::custom(CUSTOM_LOADER_FRAMES).with_interval(Duration::from_millis(120))
    }

    pub(crate) fn cycle_loader_preset(&mut self, forward: bool) {
        let current = LOADER_PRESETS
            .iter()
            .position(|preset| *preset == self.loader_preset)
            .unwrap_or(0);
        let len = LOADER_PRESETS.len();
        let next = if forward {
            (current + 1) % len
        } else {
            (current + len - 1) % len
        };
        self.loader_preset = LOADER_PRESETS[next];
        self.loader.reset();
    }

    pub(crate) fn adjust_loader_interval(&mut self, faster: bool) {
        let current = self.loader_interval.as_millis() as u64;
        let next = if faster {
            current.saturating_sub(10).max(20)
        } else {
            (current + 10).min(240)
        };
        self.loader_interval = Duration::from_millis(next);
    }

    pub(crate) fn tick(&mut self, elapsed: Duration, observed_at: std::time::Instant) {
        let notification_observed = self.notification_moment(observed_at);
        self.tick = self.tick.saturating_add(1);
        self.loader.advance(&self.loader_spinner(), elapsed);
        self.custom_loader
            .advance(&Self::custom_loader_spinner(), elapsed);

        let frame_scale = elapsed.as_secs_f64() / application::FRAME_INTERVAL.as_secs_f64();
        self.progress += self.progress_dir * frame_scale;
        if self.progress >= 1.0 {
            self.progress = 1.0;
            self.progress_dir = -0.004;
        } else if self.progress <= 0.0 {
            self.progress = 0.0;
            self.progress_dir = 0.004;
        }

        self.notifications
            .retain(|notification| !notification.is_expired_at(notification_observed));
    }

    pub(crate) fn notification_moment(
        &self,
        observed_at: std::time::Instant,
    ) -> NotificationMoment {
        let milliseconds = observed_at
            .saturating_duration_since(self.notification_epoch)
            .as_millis();
        NotificationMoment::from_millis(u64::try_from(milliseconds).unwrap_or(u64::MAX))
    }

    pub(crate) fn has_active_animation(&self) -> bool {
        self.running
            && self.motion == ratcore::animation_parity::AnimationMotionPreference::FullMotion
            && matches!(
                tab_shell::key_route_for_index(self.tab_bar.active_index()),
                tab_shell::TabKeyRoute::Widgets
            )
    }

    /// Whether the frame timer must keep running: the Widgets tab animates, and a pending
    /// toast (drawn on every tab) only expires in `tick`.
    pub(crate) fn needs_ticks(&self) -> bool {
        self.has_active_animation() || (self.running && !self.notifications.is_empty())
    }

    pub(crate) fn focusable_count(&self) -> usize {
        tab_shell::focusable_count(self.tab_bar.active_index())
    }

    pub(crate) fn switch_tab(&mut self, idx: usize) {
        if let Some(idx) = tab_shell::valid_tab_index(idx) {
            while self.tab_bar.active_index() != idx {
                self.tab_bar.select_next();
            }
            self.focus = 0;
            self.after_tab_change();
        }
    }

    pub(crate) fn after_tab_change(&mut self) {
        #[cfg(feature = "typst")]
        if self.tab_bar.active_index() == tab_shell::TYPST_TAB_INDEX {
            self.typst.ensure_ready();
        }
    }
}
