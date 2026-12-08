use std::collections::HashMap;

use dioxus::document;
use dioxus::prelude::*;
use met_core::Size;
use met_core::Theme;
use met_core::ThemeProvider;
use met_core::Variant;
use met_core::use_theme_signal;
use met_layout::HStack;
use met_layout::Panel;
use met_layout::VStack;
use met_overlay::context_menu::ContextMenu;
use met_overlay::context_menu::ContextMenuContent;
use met_overlay::context_menu::ContextMenuItem;
use met_overlay::context_menu::ContextMenuTrigger;
use met_overlay::dialog::Dialog;
use met_overlay::dialog::DialogContent;
use met_overlay::dialog::DialogDescription;
use met_overlay::dialog::DialogTitle;
use met_overlay::popover::Popover;
use met_overlay::popover::PopoverContent;
use met_overlay::popover::PopoverTrigger;
use met_overlay::toast::ToastProvider;
use met_overlay::toast::ToastType;
use met_overlay::toast::use_toast;
use met_overlay::tooltip::Tooltip;
use met_overlay::tooltip::TooltipContent;
use met_overlay::tooltip::TooltipSide;
use met_overlay::tooltip::TooltipTrigger;
use met_widgets::Alert;
use met_widgets::Badge;
use met_widgets::Button;
use met_widgets::Card;
use met_widgets::CardBody;
use met_widgets::CardFooter;
use met_widgets::CardHeader;
use met_widgets::Checkbox;
use met_widgets::CheckboxState;
use met_widgets::ContentLoader;
use met_widgets::Divider;
use met_widgets::FormField;
use met_widgets::Icon;
use met_widgets::IconName;
use met_widgets::InputType;
use met_widgets::KnowledgeGraph;
use met_widgets::Loader;
use met_widgets::LoaderType;
use met_widgets::MeteoriteChromeBreadcrumbs;
use met_widgets::MeteoriteChromeDialogFrame;
use met_widgets::MeteoriteChromeMenuBar;
use met_widgets::MeteoriteChromeOverlayFrame;
use met_widgets::MeteoriteChromeStatusBar;
use met_widgets::MeteoriteChromeSurface;
use met_widgets::MeteoriteChromeTitleBar;
use met_widgets::MeteoriteChromeToolbar;
use met_widgets::ParameterDefinition;
use met_widgets::ParameterInput;
use met_widgets::ParameterInputGroup;
use met_widgets::ParameterKind;
use met_widgets::Progress;
use met_widgets::SearchableSelect;
use met_widgets::Select;
use met_widgets::Slider;
use met_widgets::Spinner;
use met_widgets::Switch;
use met_widgets::Tabs;
use met_widgets::ThemeMode;
use met_widgets::ThemeSwitcherPrimitive;
use met_widgets::ValidationState;
use met_widgets::WorkspaceShellSidebar;
use met_widgets::form::FormCheckbox;
use met_widgets::form::FormGroup;
use met_widgets::form::FormInput;
use met_widgets::form::FormLabel;
use met_widgets::loader::SkeletonLoader;
use met_widgets::select::SelectList;
use met_widgets::select::SelectOption;
use met_widgets::select::SelectTrigger;
use met_widgets::select::SelectValue;
use met_widgets::tabs::TabContent;
use met_widgets::tabs::TabList;
use met_widgets::tabs::TabTrigger;

mod animation;
mod arlan_vault;
mod browser_effects;
mod chrome;
mod collections;
mod coverage;
mod forms;
mod input;
mod knowledge;
mod layout_examples;
mod mobile;
pub mod mounted_story_comparison;
mod motion;
mod navigation;
mod overlays;
mod ratzilla_embed;
mod render_progress;
mod rich_components;
#[cfg(feature = "splat")]
mod splat;
mod state;
pub mod stories;
pub mod story_router;
mod workspace_shell;

/// Test-only section render counter used by the Elm-default render-count receipt.
///
/// Every component that subscribes to the showcase model is instrumented, and
/// `tools/check-elm-widget-default.sh` checks that the instrumented set matches
/// the source's `use_context::<Signal<state::AppModel>>()` sites. The probe is
/// compiled only under `cfg(test)`, so it adds no production work.
#[cfg(test)]
mod render_probe {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use dioxus::prelude::Signal;

    use crate::state::AppModel;

    thread_local! {
        static COUNTS: RefCell<BTreeMap<&'static str, u64>> = const { RefCell::new(BTreeMap::new()) };
        static MODEL: RefCell<Option<Signal<AppModel>>> = const { RefCell::new(None) };
    }

    pub(super) fn record(component: &'static str) {
        COUNTS.with(|counts| {
            *counts.borrow_mut().entry(component).or_insert(0) += 1;
        });
    }

    pub(super) fn remember_model(model: Signal<AppModel>) {
        MODEL.with(|slot| *slot.borrow_mut() = Some(model));
    }

    pub(super) fn take_model() -> Signal<AppModel> {
        MODEL.with(|slot| slot.borrow().expect("the showcase model was not mounted"))
    }

    pub(super) fn reset() {
        COUNTS.with(|counts| counts.borrow_mut().clear());
    }

    pub(super) fn snapshot() -> BTreeMap<&'static str, u64> {
        COUNTS.with(|counts| counts.borrow().clone())
    }
}

const SEARCHABLE_SELECT_DEFAULT_VALUE: &str = "Alpha";
const SEARCHABLE_SELECT_OPTION_ALPHA: &str = "Alpha";
const SEARCHABLE_SELECT_OPTION_BETA: &str = "Beta";
const SEARCHABLE_SELECT_OPTION_GAMMA: &str = "Gamma";
const SEARCHABLE_SELECT_OPTION_DELTA: &str = "Delta";
const PARAMETER_THRESHOLD_NAME: &str = "threshold";
const PARAMETER_COLUMN_NAME: &str = "column";
const PARAMETER_MODE_NAME: &str = "mode";
const PARAMETER_DESCRIPTION: &str = "Rows must meet this threshold";
const PARAMETER_DEFAULT_VALUE: &str = "3";
const PARAMETER_THRESHOLD_MINIMUM: i64 = 1;
const PARAMETER_THRESHOLD_MAXIMUM: i64 = 10;
const PARAMETER_COLUMN_AMOUNT: &str = "amount";
const PARAMETER_COLUMN_STATUS: &str = "status";
const PARAMETER_MODE_FAST: &str = "fast";
const PARAMETER_MODE_ACCURATE: &str = "accurate";

#[cfg(test)]
const SEARCHABLE_SELECT_OPTION_COUNT: usize = 4;
#[cfg(test)]
const PARAMETER_DEFINITION_COUNT: usize = 3;
#[cfg(test)]
const PARAMETER_COLUMN_COUNT: usize = 2;
#[cfg(test)]
const MISSING_SEARCH_OPTION: &str = "Missing";
#[cfg(test)]
const UNKNOWN_PARAMETER_KEY: &str = "unknown";

pub fn app() -> Element {
    rsx! {
        style {
            "html, body {{ margin: 0; background: var(--met-bg); color: var(--met-fg); font-family: system-ui, -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif; line-height: 1.5; }}
            .met-showcase-root {{ background: var(--met-bg); color: var(--met-fg); min-height: 100vh; padding: var(--met-space-lg); max-width: 960px; margin: 0 auto; overflow-wrap: break-word; }}
            .met-mobile-nav {{ display: none; }}
            @media (max-width: 640px) {{
                .met-showcase-root {{ padding: calc(var(--met-space-sm) + env(safe-area-inset-top, 28px)) var(--met-space-sm) calc(var(--met-space-lg) + env(safe-area-inset-bottom, 24px)); }}
                .met-hstack {{ flex-wrap: wrap; }}
                output {{ overflow-wrap: anywhere; }}
                .met-mobile-nav {{ display: flex; gap: 6px; overflow-x: auto; position: sticky; top: calc(env(safe-area-inset-top, 28px)); z-index: 20; padding: 8px 0; background: var(--met-bg); border-bottom: 1px solid var(--met-border); }}
                .met-mobile-nav a {{ color: var(--met-primary); text-decoration: none; white-space: nowrap; padding: 6px 10px; border: 1px solid var(--met-border); border-radius: 999px; }}
                [id^='met-section-'] {{ scroll-margin-top: 76px; }}
            }}"
        }
        ThemeProvider { theme: Theme::dark(),
            ToastProvider {
                Showcase {}
            }
        }
    }
}

// ── Main showcase ───────────────────────────────────────────────────

/// The splat demo, or an empty fragment when the `splat` feature is off.
///
/// `rsx!` cannot take a `#[cfg]` attribute on a component node, so the gate
/// lives on this pair of functions instead.
#[cfg(feature = "splat")]
fn splat_demo() -> Element {
    rsx! {
        splat::Demo {}
    }
}

#[cfg(not(feature = "splat"))]
fn splat_demo() -> Element {
    rsx! {}
}

/// Applies one message to the single showcase model.
fn dispatch(mut model: Signal<state::AppModel>, message: state::AppMessage) {
    model.write().apply(message);
}

#[component]
fn Showcase() -> Element {
    #[cfg(test)]
    render_probe::record("Showcase");
    let mut theme_sig = use_theme_signal();
    let model = use_signal(state::AppModel::default);
    #[cfg(test)]
    render_probe::remember_model(model);
    use_context_provider(|| model);
    use_prefers_reduced_motion(model);
    use_viewport_size(model);
    let is_dark = theme_sig.read().name == "dark";
    let story_route = use_signal(stories::initial_route_from_location);
    let story_builds = use_signal(stories::supplied_build_identities);
    let selected_route = story_route();

    if !matches!(selected_route, stories::StoryRoute::Gallery) {
        return rsx! {
            div {
                id: "met-showcase-top",
                class: "met-showcase-root",
                "data-met-showcase-ready": "true",
                "data-met-showcase-id": "met-showcase",
                "data-met-story-route": "true",
                story_router::StoryRouteView { route: selected_route, identities: story_builds() }
            }
        };
    }

    rsx! {
        div {
            id: "met-showcase-top",
            class: "met-showcase-root",
            "data-met-showcase-ready": "true",
            "data-met-showcase-id": "met-showcase",
            "data-met-showcase-theme": if is_dark { "dark" } else { "light" },

            h1 { style: "margin-bottom: var(--met-space-lg);", "☄️ meteorite showcase" }

            story_router::StoryIndex { identity: story_builds().left }

            nav { class: "met-mobile-nav", "aria-label": "Showcase sections",
                MobileNavLink { target: "met-showcase-top", label: "Top" }
                MobileNavLink { target: "met-section-vault", label: "Vault" }
                MobileNavLink { target: "met-section-splat", label: "Splat" }
                MobileNavLink { target: "met-section-mobile-ui-primitives", label: "Mobile" }
                MobileNavLink { target: "met-section-buttons", label: "Buttons" }
                MobileNavLink { target: "met-section-form-controls", label: "Forms" }
                MobileNavLink { target: "met-section-data-tables---tree", label: "Data" }
                MobileNavLink { target: "met-section-layout-primitives", label: "Layout" }
                MobileNavLink { target: "met-section-edge-states", label: "Edge" }
            }

            // Theme toggle. The marker observes the production theme provider;
            // it neither authorizes nor bypasses the component transition.
            div { "data-met-runtime-action": "theme",
                HStack {
                    Button {
                        variant: Variant::Secondary,
                        onclick: move |_| {
                            let next = if is_dark { Theme::light() } else { Theme::dark() };
                            theme_sig.set(next);
                        },
                        if is_dark { "☀️ Light mode" } else { "🌙 Dark mode" }
                    }
                    ThemeSwitcherPrimitive {
                        selected_theme: theme_mode_for_showcase_theme_name(&theme_sig.read().name),
                        on_theme_change: move |mode: ThemeMode| theme_sig.set(mode.meteorite_theme()),
                    }
                }
            }

            RuntimeEvidencePanel {}
            div { id: "met-section-vault", arlan_vault::Demo {} }
            SectionDivider { title: "Splat Canvas" }
            {splat_demo()}
            browser_effects::BrowserEffectsPilot {}

            SectionDivider { title: "Buttons" }
            ButtonDemo {}

            SectionDivider { title: "Badges" }
            BadgeDemo {}

            SectionDivider { title: "Alerts" }
            AlertDemo {}

            SectionDivider { title: "Cards" }
            CardDemo {}

            SectionDivider { title: "Desktop Chrome" }
            ChromeDemo {}

            SectionDivider { title: "Panels" }
            PanelDemo {}

            SectionDivider { title: "Icons" }
            IconDemo {}

            SectionDivider { title: "Form Controls" }
            FormControlsDemo {}

            SectionDivider { title: "Form Field" }
            FormFieldDemo {}

            SectionDivider { title: "Parameter Input" }
            ParameterInputDemo {}

            SectionDivider { title: "Checkbox & Switch" }
            CheckboxSwitchDemo {}

            SectionDivider { title: "Slider" }
            SliderDemo {}

            SectionDivider { title: "Select" }
            SelectDemo {}

            SectionDivider { title: "Searchable Select" }
            SearchableSelectDemo {}

            SectionDivider { title: "Progress" }
            ProgressDemo {}

            SectionDivider { title: "Tiled Render Progress" }
            render_progress::Demo {}

            SectionDivider { title: "Tabs" }
            TabsDemo {}

            SectionDivider { title: "Spinner & Loader" }
            SpinnerLoaderDemo {}

            SectionDivider { title: "Tooltip" }
            TooltipDemo {}

            SectionDivider { title: "Dialog" }
            DialogDemo {}

            SectionDivider { title: "Popover" }
            PopoverDemo {}

            SectionDivider { title: "Context Menu" }
            ContextMenuDemo {}

            SectionDivider { title: "Toast" }
            ToastDemo {}

            SectionDivider { title: "Divider" }
            DividerDemo {}

            SectionDivider { title: "Knowledge Workflow" }
            KnowledgeWorkflowDemo {}

            SectionDivider { title: "Workspace Shell" }
            WorkspaceShellDemo {}

            SectionDivider { title: "Mobile UI Primitives" }
            mobile::Demo {}

            SectionDivider { title: "Accordion, Date & Time, Markdown, Palette" }
            navigation::AccordionDemo {}
            navigation::DateTimeDemo {}
            navigation::MarkdownDemo {}
            navigation::CommandPaletteDemo {}

            SectionDivider { title: "Data Tables & Tree" }
            collections::BasicDataTableDemo {}
            collections::EditDataTableDemo {}
            collections::TreeDemo {}

            SectionDivider { title: "Form & Status Primitives" }
            forms::FormExtrasDemo {}
            forms::RadioGroupDemo {}
            forms::StatusExtrasDemo {}
            forms::SimpleTabsDemo {}
            forms::SizeVariantsDemo {}
            forms::ThemeSwitcherDemo {}

            SectionDivider { title: "Modal, Shortcuts & Leader Key" }
            overlays::ModalDemo {}
            overlays::ShortcutsDemo {}
            overlays::LeaderKeyDemo {}
            overlays::CatalogLeaderDemo {}
            overlays::ToastContainerDemo {}

            SectionDivider { title: "Layout Primitives" }
            layout_examples::LayoutPrimitivesDemo {}

            SectionDivider { title: "Animation Parity" }
            AnimationParityDemo {}

            SectionDivider { title: "Motion (On Twos)" }
            motion::Demo {}

            SectionDivider { title: "Embedded Ratzilla Surface" }
            RatzillaEmbeddingDemo {}

            SectionDivider { title: "Rich Icons and Status" }
            rich_components::RichIconStatusDemo {}

            SectionDivider { title: "Engineering Recipes" }
            rich_components::EngineeringRecipesDemo {}

            SectionDivider { title: "Rich Display Table" }
            rich_components::RichDataTableDemo {}

            SectionDivider { title: "Code Viewer" }
            rich_components::CodeViewerDemo {}

            SectionDivider { title: "Supplied Diff" }
            rich_components::DiffViewDemo {}

            SectionDivider { title: "Bounded Log" }
            rich_components::LogViewDemo {}

            SectionDivider { title: "Dependency Graph" }
            rich_components::DependencyGraphDemo {}

            SectionDivider { title: "Board Selection and Move Requests" }
            rich_components::BoardViewDemo {}

            SectionDivider { title: "Facts, Records and Activity" }
            rich_components::FactRecordDemo {}

            SectionDivider { title: "Record Peek" }
            rich_components::RecordPeekDemo {}

            SectionDivider { title: "Navigation Rail and Page Header" }
            rich_components::NavigationRailDemo {}

            SectionDivider { title: "Story Comparison" }
            rich_components::StoryComparisonDemo {}

            SectionDivider { title: "Fixture Parity" }
            FixtureParityDemo {}

            div { style: "height: var(--met-space-xl);" }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParitySectionRow {
    fixture_id: String,
    family: String,
    subwayrat: String,
    meteorite: String,
    docs: String,
    status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EdgeSectionRow {
    fixture_id: String,
    state_id: String,
    label: String,
    kind: String,
    subwayrat: String,
    meteorite: String,
    diagnostics: String,
}

fn fixture_parity_section_rows() -> Vec<ParitySectionRow> {
    rats_verify::showcase_fixtures::built_in_fixture_parity_summary()
        .rows
        .into_iter()
        .map(|row| ParitySectionRow {
            fixture_id: row.fixture_id.to_string(),
            family: row.family,
            subwayrat: row.subwayrat,
            meteorite: row.meteorite,
            docs: row.documentation_target,
            status: row.status,
        })
        .collect()
}

fn fixture_edge_section_rows() -> Vec<EdgeSectionRow> {
    rats_verify::showcase_fixtures::built_in_fixture_parity_summary()
        .edge_states
        .into_iter()
        .map(|row| EdgeSectionRow {
            fixture_id: row.fixture_id.to_string(),
            state_id: row.state_id.to_string(),
            label: row.label,
            kind: row.kind,
            subwayrat: row.subwayrat,
            meteorite: row.meteorite,
            diagnostics: row.diagnostics,
        })
        .collect()
}

fn fixture_parity_status_text() -> &'static str {
    if rats_verify::showcase_fixtures::built_in_fixture_parity_summary().is_valid() {
        "Parity baseline validates"
    } else {
        "Parity baseline has diagnostics"
    }
}

fn searchable_select_demo_options() -> Vec<String> {
    vec![
        SEARCHABLE_SELECT_OPTION_ALPHA.to_string(),
        SEARCHABLE_SELECT_OPTION_BETA.to_string(),
        SEARCHABLE_SELECT_OPTION_GAMMA.to_string(),
        SEARCHABLE_SELECT_OPTION_DELTA.to_string(),
    ]
}

fn parameter_demo_columns() -> Vec<String> {
    vec![PARAMETER_COLUMN_AMOUNT.to_string(), PARAMETER_COLUMN_STATUS.to_string()]
}

fn threshold_parameter_definition() -> ParameterDefinition {
    ParameterDefinition::new(
        PARAMETER_THRESHOLD_NAME,
        ParameterKind::Integer {
            min: Some(PARAMETER_THRESHOLD_MINIMUM),
            max: Some(PARAMETER_THRESHOLD_MAXIMUM),
        },
    )
    .required()
    .description(PARAMETER_DESCRIPTION)
    .default_value(PARAMETER_DEFAULT_VALUE)
}

fn parameter_demo_definitions() -> Vec<ParameterDefinition> {
    vec![
        threshold_parameter_definition(),
        ParameterDefinition::new(PARAMETER_COLUMN_NAME, ParameterKind::Column).required(),
        ParameterDefinition::new(
            PARAMETER_MODE_NAME,
            ParameterKind::Choice {
                options: vec![PARAMETER_MODE_FAST.to_string(), PARAMETER_MODE_ACCURATE.to_string()],
            },
        ),
    ]
}

fn parameter_demo_values() -> HashMap<String, String> {
    HashMap::from([
        (PARAMETER_THRESHOLD_NAME.to_string(), PARAMETER_DEFAULT_VALUE.to_string()),
        (PARAMETER_COLUMN_NAME.to_string(), PARAMETER_COLUMN_AMOUNT.to_string()),
        (PARAMETER_MODE_NAME.to_string(), PARAMETER_MODE_FAST.to_string()),
    ])
}

fn theme_mode_for_showcase_theme_name(theme_name: &str) -> ThemeMode {
    ThemeMode::from_meteorite_theme_name(theme_name)
}

/// Observes the browser's reduced-motion preference and sends it into the model.
///
/// The media query is a platform fact; it enters through the same dispatch as
/// every other message. Non-browser builds have no platform preference to read.
#[cfg(target_arch = "wasm32")]
fn use_prefers_reduced_motion(model: Signal<state::AppModel>) {
    use wasm_bindgen::JsCast;

    use_effect(move || {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Ok(Some(query)) = window.match_media("(prefers-reduced-motion: reduce)") else {
            return;
        };
        dispatch(model, state::AppMessage::ReducedMotion(query.matches()));
        let listener_query = query.clone();
        let listener = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            dispatch(model, state::AppMessage::ReducedMotion(listener_query.matches()));
        });
        let _ = query.add_event_listener_with_callback("change", listener.as_ref().unchecked_ref());
        listener.forget();
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn use_prefers_reduced_motion(_model: Signal<state::AppModel>) {}

/// Observes browser viewport resizes and sends them into the model.
#[cfg(target_arch = "wasm32")]
fn use_viewport_size(model: Signal<state::AppModel>) {
    use wasm_bindgen::JsCast;

    use_effect(move || {
        let Some(window) = web_sys::window() else {
            return;
        };
        let report_window = window.clone();
        let report = move || {
            let width = js_dimension(report_window.inner_width());
            let height = js_dimension(report_window.inner_height());
            dispatch(model, state::AppMessage::ViewportChanged { width, height });
        };
        report();
        let listener = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(move |_| report());
        let _ = window.add_event_listener_with_callback("resize", listener.as_ref().unchecked_ref());
        listener.forget();
    });
}

#[cfg(target_arch = "wasm32")]
fn js_dimension(value: Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>) -> u32 {
    value
        .ok()
        .and_then(|value| value.as_f64())
        .map(|value| value.clamp(0.0, f64::from(u32::MAX)).round() as u32)
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn use_viewport_size(_model: Signal<state::AppModel>) {}

// ── Production-linked browser runtime evidence surface ─────────────

#[component]
fn RuntimeEvidencePanel() -> Element {
    #[cfg(test)]
    render_probe::record("RuntimeEvidencePanel");
    let model = use_context::<Signal<state::AppModel>>();
    let mut catalog = use_signal(input::catalog_input);
    let pointer_count = model.read().runtime_pointer;
    let keyboard_count = model.read().runtime_keyboard;
    let selected_tab = model.read().runtime_tab.clone();
    let dialog_open = model.read().runtime_dialog_open;
    let rejected_count = model.read().runtime_rejected;
    let runtime_command = model.read().runtime_command.clone();
    let reduced_motion = model.read().reduced_motion;
    let viewport_width = model.read().viewport_width;
    let viewport_height = model.read().viewport_height;

    rsx! {
        Card {
            div {
                "data-met-runtime-panel": "true",
                "data-met-runtime-pointer": "{pointer_count}",
                "data-met-runtime-keyboard": "{keyboard_count}",
                "data-met-runtime-tab": "{selected_tab}",
                "data-met-runtime-dialog": if dialog_open { "open" } else { "closed" },
                "data-met-runtime-rejected": "{rejected_count}",
                "data-met-runtime-command": "{runtime_command}",
                "data-met-runtime-reduced-motion": if reduced_motion { "true" } else { "false" },
                "data-met-runtime-viewport": "{viewport_width}x{viewport_height}",
                tabindex: 0,
                onkeydown: move |event: KeyboardEvent| {
                    let facts = input::facts_from_key(&event);
                    let outcome = {
                        let mut authority = catalog.write();
                        input::route_key(&mut authority, &facts)
                    };
                    match outcome {
                        input::ShowcaseKeyOutcome::Invoked(action_id) => {
                            if action_id.as_str() == input::ACTION_RUNTIME_ENTER {
                                dispatch(model, state::AppMessage::EnterPressed);
                            } else {
                                dispatch(
                                    model,
                                    state::AppMessage::CatalogActionInvoked(
                                        action_id.as_str().to_string(),
                                    ),
                                );
                            }
                        }
                        input::ShowcaseKeyOutcome::Stale(reason) => {
                            dispatch(model, state::AppMessage::CatalogInputStale(reason));
                        }
                        input::ShowcaseKeyOutcome::Pending
                        | input::ShowcaseKeyOutcome::Unbound
                        | input::ShowcaseKeyOutcome::Unsupported(_) => {}
                    }
                },
                CardHeader { "Mounted runtime evidence" }
                CardBody {
                    HStack {
                        div { "data-met-runtime-action": "pointer",
                            Button {
                                onclick: move |_| dispatch(model, state::AppMessage::PointerPressed),
                                "Pointer transition"
                            }
                        }
                        div { "data-met-runtime-action": "tab",
                            Button {
                                onclick: move |_| {
                                    dispatch(model, state::AppMessage::TabSelected("details".to_string()));
                                },
                                "Select details"
                            }
                        }
                        div { "data-met-runtime-action": "dialog-open",
                            Button {
                                onclick: move |_| dispatch(model, state::AppMessage::DialogOpened(true)),
                                "Open evidence dialog"
                            }
                        }
                        div { "data-met-runtime-action": "disabled",
                            Button {
                                disabled: true,
                                onclick: move |_| dispatch(model, state::AppMessage::RejectedAction),
                                "Rejected disabled action"
                            }
                        }
                    }
                    output { "data-met-runtime-status": "true",
                        "pointer={pointer_count};keyboard={keyboard_count};tab={selected_tab};dialog={dialog_open};rejected={rejected_count};command={runtime_command}"
                    }
                }
            }
            Dialog {
                open: dialog_open,
                on_open_change: move |open| dispatch(model, state::AppMessage::DialogOpened(open)),
                DialogContent {
                    DialogTitle { "Runtime evidence dialog" }
                    DialogDescription { "Production met-overlay lifecycle." }
                    div { "data-met-runtime-action": "dialog-close",
                        Button {
                            onclick: move |_| dispatch(model, state::AppMessage::DialogOpened(false)),
                            "Close evidence dialog"
                        }
                    }
                }
            }
        }
    }
}

// ── Section divider helper ──────────────────────────────────────────

#[component]
fn MobileNavLink(target: String, label: String) -> Element {
    let click_target = target.clone();
    rsx! {
        a {
            href: "#{target}",
            onclick: move |event: MouseEvent| {
                event.prevent_default();
                let target = click_target.clone();
                spawn(async move {
                    let script = format!(
                        "document.getElementById('{target}')?.scrollIntoView({{behavior: 'smooth', block: 'center'}});"
                    );
                    let _ = document::eval(&script).await;
                });
            },
            "{label}"
        }
    }
}

#[component]
fn SectionDivider(title: String) -> Element {
    let id = format!("met-section-{}", coverage::section_slug(&title));
    rsx! {
        div { id: id, style: "margin-top: var(--met-space-xl);",
            Divider { text: title }
        }
    }
}

// ── Demos ───────────────────────────────────────────────────────────

#[component]
fn ButtonDemo() -> Element {
    #[cfg(test)]
    render_probe::record("ButtonDemo");
    let model = use_context::<Signal<state::AppModel>>();
    let count = model.read().button_clicks;

    rsx! {
        VStack {
            HStack {
                Button {
                    onclick: move |_| dispatch(model, state::AppMessage::ButtonClicked),
                    "Clicked {count} times"
                }
                Button { variant: Variant::Primary, "Primary" }
                Button { variant: Variant::Success, "Success" }
                Button { variant: Variant::Warning, "Warning" }
                Button { variant: Variant::Danger, "Danger" }
                Button { variant: Variant::Ghost, "Ghost" }
            }
            HStack {
                Button { size: Size::Sm, "Small" }
                Button { "Medium" }
                Button { size: Size::Lg, "Large" }
                Button { disabled: true, "Disabled" }
                Button { loading: true, "Loading" }
            }
        }
    }
}

#[component]
fn BadgeDemo() -> Element {
    rsx! {
        HStack {
            Badge { "Default" }
            Badge { variant: Variant::Primary, "Primary" }
            Badge { variant: Variant::Success, "Success" }
            Badge { variant: Variant::Warning, "Warning" }
            Badge { variant: Variant::Danger, "Error" }
        }
    }
}

#[component]
fn AlertDemo() -> Element {
    rsx! {
        VStack {
            Alert { variant: Variant::Success, title: "Done!".to_string(), "Operation completed." }
            Alert { variant: Variant::Warning, title: "Heads up".to_string(), "This might take a while." }
            Alert { variant: Variant::Danger, title: "Error".to_string(), dismissible: true, "Something went wrong." }
            Alert { "Informational alert with no title." }
        }
    }
}

#[component]
fn CardDemo() -> Element {
    rsx! {
        HStack { gap: "var(--met-space-md)".to_string(),
            Card {
                CardHeader { "Card Title" }
                CardBody { "Some content inside the card body." }
                CardFooter {
                    Button { size: Size::Sm, variant: Variant::Primary, "Action" }
                }
            }
            Card { variant: Variant::Primary, hoverable: true,
                CardBody { "Hoverable primary card." }
            }
            Card { padding: Size::Lg,
                CardBody { "Large padding card." }
            }
        }
    }
}

#[component]
fn ChromeDemo() -> Element {
    #[cfg(test)]
    render_probe::record("ChromeDemo");
    let projection = chrome::projection();
    let model = use_context::<Signal<state::AppModel>>();
    let last_intent = model.read().chrome_intent.clone();
    let models = projection.models.clone();
    let rows = projection.rows.clone();

    rsx! {
        VStack {
            Badge { variant: Variant::Primary, "Last chrome intent: {last_intent}" }
            if let Some(generic) = models.first().cloned() {
                div { "data-met-showcase-component": "chrome-surface",
                    MeteoriteChromeSurface {
                        model: generic,
                        on_intent: move |intent: String| dispatch(model, state::AppMessage::ChromeIntent(intent)),
                        "Caller-owned generic Surface body"
                    }
                }
            }
            for surface in models {
                ChromeSurfaceDemo {
                    model: surface,
                    on_intent: move |intent: String| dispatch(model, state::AppMessage::ChromeIntent(intent)),
                }
            }
            Card {
                CardHeader { "Chrome parity evidence" }
                CardBody {
                    VStack {
                        for row in rows {
                            code { "{row.surface_id} [{row.kind}] slot={row.slot} actions={row.actions} diagnostics={row.diagnostics}" }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct ChromeSurfaceDemoProps {
    model: ratcore::chrome_primitives::MeteoriteChromeModel,
    on_intent: EventHandler<String>,
}

#[component]
fn ChromeSurfaceDemo(props: ChromeSurfaceDemoProps) -> Element {
    match props.model.kind {
        ratcore::chrome_primitives::ChromeSurfaceKind::TitleBar => rsx! {
            MeteoriteChromeTitleBar { model: props.model, on_intent: props.on_intent, "Caller-owned title body" }
        },
        ratcore::chrome_primitives::ChromeSurfaceKind::MenuBar => rsx! {
            MeteoriteChromeMenuBar { model: props.model, on_intent: props.on_intent, "Caller-owned menu body" }
        },
        ratcore::chrome_primitives::ChromeSurfaceKind::Toolbar => rsx! {
            MeteoriteChromeToolbar { model: props.model, on_intent: props.on_intent, "Caller-owned toolbar body" }
        },
        ratcore::chrome_primitives::ChromeSurfaceKind::StatusBar => rsx! {
            MeteoriteChromeStatusBar { model: props.model, on_intent: props.on_intent, "Caller-owned status body" }
        },
        ratcore::chrome_primitives::ChromeSurfaceKind::Breadcrumbs => rsx! {
            MeteoriteChromeBreadcrumbs { model: props.model, on_intent: props.on_intent, "Caller-owned breadcrumb body" }
        },
        ratcore::chrome_primitives::ChromeSurfaceKind::OverlayFrame => rsx! {
            MeteoriteChromeOverlayFrame { model: props.model, on_intent: props.on_intent, "Caller-owned overlay body" }
        },
        ratcore::chrome_primitives::ChromeSurfaceKind::DialogFrame => rsx! {
            MeteoriteChromeDialogFrame { model: props.model, on_intent: props.on_intent, "Caller-owned dialog body" }
        },
    }
}

#[component]
fn PanelDemo() -> Element {
    rsx! {
        HStack { gap: "var(--met-space-md)".to_string(),
            Panel { title: Some("Validated panel".to_string()),
                "Panel uses the Seaglass-derived shell with Meteorite class names."
            }
            Panel { title: Some("Flat panel".to_string()), has_shadow: false,
                "Shadow can be disabled for embedded surfaces."
            }
        }
    }
}

#[component]
fn IconDemo() -> Element {
    let icons = [
        IconName::Search,
        IconName::Settings,
        IconName::Home,
        IconName::Edit,
        IconName::Delete,
        IconName::Save,
        IconName::Check,
        IconName::Close,
        IconName::Download,
        IconName::Upload,
        IconName::Eye,
        IconName::Filter,
        IconName::Play,
        IconName::Pause,
        IconName::Refresh,
    ];

    rsx! {
        HStack { gap: "var(--met-space-md)".to_string(),
            for name in icons {
                Icon { icon: name }
            }
        }
        HStack { gap: "var(--met-space-md)".to_string(),
            Icon { icon: IconName::Info, size: Size::Xs }
            Icon { icon: IconName::Info, size: Size::Sm }
            Icon { icon: IconName::Info, size: Size::Md }
            Icon { icon: IconName::Info, size: Size::Lg }
            Icon { icon: IconName::Info, size: Size::Xl }
        }
    }
}

#[component]
fn FormControlsDemo() -> Element {
    #[cfg(test)]
    render_probe::record("FormControlsDemo");
    let model = use_context::<Signal<state::AppModel>>();
    let text = model.read().text_input.clone();

    rsx! {
        VStack {
            FormGroup {
                FormLabel { text: "Text Input".to_string(), required: true }
                FormInput {
                    value: text,
                    onchange: move |v: String| dispatch(model, state::AppMessage::TextInputChanged(v)),
                    placeholder: "Type something...".to_string(),
                }
            }
            FormGroup {
                FormLabel { text: "Disabled Input".to_string() }
                FormInput {
                    value: "Can't edit this".to_string(),
                    onchange: move |_: String| {},
                    disabled: true,
                }
            }
            FormGroup {
                FormLabel { text: "Checkbox".to_string() }
                FormCheckbox {
                    checked: false,
                    onchange: move |_: bool| {},
                    label: "Accept terms".to_string(),
                }
            }
        }
    }
}

#[component]
fn FormFieldDemo() -> Element {
    #[cfg(test)]
    render_probe::record("FormFieldDemo");
    let model = use_context::<Signal<state::AppModel>>();
    let name = model.read().name.clone();
    let email = model.read().email.clone();

    rsx! {
        VStack {
            FormField {
                label: "Name".to_string(),
                value: name,
                input_type: InputType::Text,
                on_change: move |v: String| dispatch(model, state::AppMessage::NameChanged(v)),
                required: true,
                placeholder: "Your name".to_string(),
                help_text: "Enter your full name".to_string(),
            }
            FormField {
                label: "Email".to_string(),
                value: email,
                input_type: InputType::Email,
                on_change: move |v: String| dispatch(model, state::AppMessage::EmailChanged(v)),
                validation: ValidationState::Error("Invalid email address".into()),
            }
            FormField {
                label: "Count".to_string(),
                value: "42".to_string(),
                input_type: InputType::Number { min: Some(0.0), max: Some(100.0), step: Some(1.0) },
                on_change: move |_: String| {},
                validation: ValidationState::Valid,
            }
        }
    }
}

#[component]
fn ParameterInputDemo() -> Element {
    let mut threshold = use_signal(|| PARAMETER_DEFAULT_VALUE.to_string());
    let mut group_values = use_signal(parameter_demo_values);
    let columns = parameter_demo_columns();
    let definitions = parameter_demo_definitions();

    rsx! {
        VStack {
            ParameterInput {
                definition: threshold_parameter_definition(),
                value: threshold(),
                available_columns: columns.clone(),
                on_change: move |value| threshold.set(value),
            }
            ParameterInputGroup {
                definitions,
                values: group_values(),
                available_columns: columns,
                collapsible: true,
                on_change: move |(name, value)| {
                    let mut next_values = group_values();
                    next_values.insert(name, value);
                    group_values.set(next_values);
                },
            }
        }
    }
}

#[component]
fn CheckboxSwitchDemo() -> Element {
    rsx! {
        HStack { gap: "var(--met-space-lg)".to_string(),
            VStack {
                h3 { "Checkbox" }
                Checkbox { default_checked: CheckboxState::Unchecked, label: "Unchecked".to_string() }
                Checkbox { default_checked: CheckboxState::Checked, label: "Checked".to_string() }
                Checkbox { default_checked: CheckboxState::Unchecked, label: "Disabled".to_string(), disabled: true }
            }
            VStack {
                h3 { "Switch" }
                Switch { default_checked: false, label: "Off".to_string() }
                Switch { default_checked: true, label: "On".to_string() }
                Switch { default_checked: false, label: "Disabled".to_string(), disabled: true }
            }
        }
    }
}

#[component]
fn SliderDemo() -> Element {
    rsx! {
        VStack {
            Slider { default_value: 40.0, min: 0.0, max: 100.0 }
            Slider { default_value: 75.0, min: 0.0, max: 100.0, step: 25.0 }
        }
    }
}

#[component]
fn SelectDemo() -> Element {
    rsx! {
        div { style: "max-width: 300px;",
            Select {
                default_value: Some("apple".to_string()),
                SelectTrigger { SelectValue {} }
                SelectList {
                    SelectOption::<String> { value: "apple".to_string(), index: 0usize, "Apple" }
                    SelectOption::<String> { value: "banana".to_string(), index: 1usize, "Banana" }
                    SelectOption::<String> { value: "cherry".to_string(), index: 2usize, "Cherry" }
                    SelectOption::<String> { value: "grape".to_string(), index: 3usize, "Grape" }
                }
            }
        }
    }
}

#[component]
fn SearchableSelectDemo() -> Element {
    let mut selected = use_signal(|| SEARCHABLE_SELECT_DEFAULT_VALUE.to_string());

    rsx! {
        div { style: "max-width: 300px;",
            SearchableSelect {
                value: selected(),
                options: searchable_select_demo_options(),
                placeholder: "Filter options…".to_string(),
                on_change: move |value| selected.set(value),
            }
        }
    }
}

#[component]
fn ProgressDemo() -> Element {
    rsx! {
        VStack {
            Progress { value: 25.0 }
            Progress { value: 65.0 }
            Progress { value: 100.0 }
        }
    }
}

#[component]
fn TabsDemo() -> Element {
    rsx! {
        Tabs { default_value: "tab1".to_string(),
            TabList {
                TabTrigger { value: "tab1", index: 0usize, "Overview" }
                TabTrigger { value: "tab2", index: 1usize, "Details" }
                TabTrigger { value: "tab3", index: 2usize, "Settings" }
            }
            TabContent { value: "tab1", index: 0usize,
                p { "This is the overview panel." }
            }
            TabContent { value: "tab2", index: 1usize,
                p { "Here are the details." }
            }
            TabContent { value: "tab3", index: 2usize,
                p { "Settings go here." }
            }
        }
    }
}

#[component]
fn SpinnerLoaderDemo() -> Element {
    rsx! {
        VStack {
            HStack { gap: "var(--met-space-lg)".to_string(),
                Spinner { size: Size::Sm, label: "Small".to_string() }
                Spinner { label: "Medium".to_string() }
                Spinner { size: Size::Lg, label: "Large".to_string() }
            }
            HStack { gap: "var(--met-space-lg)".to_string(),
                Loader {}
                Loader { loader_type: LoaderType::Bars }
                Loader { loader_type: LoaderType::Pulse }
            }
            SkeletonLoader { lines: 3, show_avatar: true }
            ContentLoader { loading: false,
                p { "Content is loaded!" }
            }
        }
    }
}

#[component]
fn TooltipDemo() -> Element {
    rsx! {
        HStack { gap: "var(--met-space-lg)".to_string(),
            Tooltip {
                TooltipTrigger {
                    Button { "Hover me" }
                }
                TooltipContent {
                    "This is a tooltip"
                }
            }
            Tooltip {
                TooltipTrigger {
                    Badge { variant: Variant::Primary, "Info" }
                }
                TooltipContent {
                    side: TooltipSide::Bottom,
                    "Tooltip on the bottom"
                }
            }
        }
    }
}

#[component]
fn DialogDemo() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        Button { variant: Variant::Primary, onclick: move |_| open.set(true), "Open Dialog" }
        if open() {
            Dialog {
                open: open(),
                on_open_change: move |v| open.set(v),
                DialogContent {
                    DialogTitle { "Confirm Action" }
                    DialogDescription { "Are you sure you want to proceed?" }
                    HStack {
                        Button { variant: Variant::Ghost, onclick: move |_| open.set(false), "Cancel" }
                        Button { variant: Variant::Primary, onclick: move |_| open.set(false), "Confirm" }
                    }
                }
            }
        }
    }
}

#[component]
fn PopoverDemo() -> Element {
    rsx! {
        Popover {
            PopoverTrigger {
                Button { "Open Popover" }
            }
            PopoverContent {
                VStack {
                    h3 { style: "margin: 0;", "Popover Title" }
                    p { style: "margin: 0; color: var(--met-muted);", "Some content inside the popover." }
                }
            }
        }
    }
}

#[component]
fn ContextMenuDemo() -> Element {
    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                div {
                    style: "padding: var(--met-space-lg); border: 1px dashed var(--met-border); border-radius: var(--met-radius-md); text-align: center; color: var(--met-muted);",
                    "Right-click here"
                }
            }
            ContextMenuContent {
                ContextMenuItem { value: "cut", index: 0usize, "Cut" }
                ContextMenuItem { value: "copy", index: 1usize, "Copy" }
                ContextMenuItem { value: "paste", index: 2usize, "Paste" }
            }
        }
    }
}

#[component]
fn ToastDemo() -> Element {
    let toast = use_toast();

    rsx! {
        HStack {
            Button { variant: Variant::Success,
                onclick: move |_| { toast.show("Saved".into(), ToastType::Success, Default::default()); },
                "Success Toast"
            }
            Button { variant: Variant::Danger,
                onclick: move |_| { toast.show("Failed to save".into(), ToastType::Error, Default::default()); },
                "Error Toast"
            }
            Button { variant: Variant::Warning,
                onclick: move |_| { toast.show("Heads up".into(), ToastType::Warning, Default::default()); },
                "Warning Toast"
            }
        }
    }
}

#[component]
fn DividerDemo() -> Element {
    rsx! {
        VStack {
            Divider {}
            Divider { text: "OR".to_string() }
            HStack { gap: "var(--met-space-md)".to_string(),
                span { "Left" }
                Divider { horizontal: false }
                span { "Right" }
            }
        }
    }
}

#[component]
fn KnowledgeWorkflowDemo() -> Element {
    let projection = knowledge::workflow_projection();
    let initial_selection = projection.graph_model.nodes().first().map(|node| node.id.clone());
    let mut selected = use_signal(move || initial_selection);
    let mut last_intent = use_signal(|| "none".to_string());

    rsx! {
        Card { hoverable: true,
            CardHeader {
                HStack { gap: "var(--met-space-sm)".to_string(),
                    strong { "{projection.fixture_id}" }
                    Badge { variant: Variant::Primary, "shared fixture" }
                    if projection.is_valid() {
                        Badge { variant: Variant::Success, "Meteorite projection ready" }
                    } else {
                        Badge { variant: Variant::Danger, "Projection diagnostics" }
                    }
                }
            }
            CardBody {
                VStack {
                    KnowledgeGraph {
                        model: projection.graph_model.clone(),
                        selected: selected(),
                        label: "Knowledge workflow graph".to_string(),
                        on_intent: move |intent: ratcore::knowledge_kit::KnowledgeGraphIntent| {
                            match intent {
                                ratcore::knowledge_kit::KnowledgeGraphIntent::SelectDocument { document_id } => {
                                    last_intent.set(format!("select:{document_id}"));
                                    selected.set(Some(document_id));
                                }
                                ratcore::knowledge_kit::KnowledgeGraphIntent::ActivateDocument { document_id } => {
                                    last_intent.set(format!("activate:{document_id}"));
                                }
                            }
                        },
                    }
                    span { "Graph facts: {projection.graph}" }
                    span { "Last graph intent: {last_intent}" }
                    span { "Agenda: {projection.agenda}" }
                    span { "Metadata: {projection.metadata}" }
                    span { "Diagnostics: {projection.diagnostics}" }
                    strong { "States" }
                    for state in projection.state_labels {
                        span { "• {state}" }
                    }
                    strong { "Controls" }
                    for control in projection.control_labels {
                        span { "• {control}" }
                    }
                    for issue in projection.issues {
                        Alert { variant: Variant::Danger, title: "Projection issue".to_string(), {issue.to_string()} }
                    }
                }
            }
        }
    }
}

#[component]
fn WorkspaceShellDemo() -> Element {
    let projection = workspace_shell::projection();
    let evidence_rows = projection.evidence_rows.clone();
    let action_labels = projection.action_labels.clone();
    let diagnostic_labels = projection.diagnostic_labels.clone();

    rsx! {
        VStack {
            Alert { title: "Shared workspace shell".to_string(),
                "Meteorite renders shared shell state and emits typed intents; process and status adapters stay application-owned."
            }
            WorkspaceShellSidebar { view: projection.view.clone() }
            Card { hoverable: true,
                CardHeader { "Action and diagnostic surfaces" }
                CardBody {
                    VStack {
                        strong { "Actions" }
                        for label in action_labels {
                            span { "• {label}" }
                        }
                        strong { "Diagnostics" }
                        for label in diagnostic_labels {
                            span { "• {label}" }
                        }
                    }
                }
            }
            Card { hoverable: true,
                CardHeader { "Replay evidence" }
                CardBody {
                    VStack {
                        for row in evidence_rows {
                            code { "{row.fixture_id}: {row.scenario}; state={row.state_hash}; snapshot={row.snapshot_hash}; diagnostics={row.diagnostics}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AnimationParityDemo() -> Element {
    let projection = animation::projection();
    let rows = projection.rows;
    let evidence_rows = projection.evidence_rows;
    let reduced_motion = projection.reduced_motion;

    rsx! {
        VStack {
            Alert { title: "Shared animation contract".to_string(),
                "Ratcore advances animation state from explicit elapsed-time inputs; Meteorite projects it to CSS while Subwayrat can project it to TachyonFX."
            }
            for row in rows {
                Card { hoverable: true,
                    CardHeader {
                        HStack { gap: "var(--met-space-sm)".to_string(),
                            strong { "{row.animation_id}" }
                            Badge { variant: Variant::Primary, "{row.renderer}" }
                        }
                    }
                    CardBody {
                        VStack {
                            span { "Implementation: {row.implementation}" }
                            span { "Target: {row.target_scope}" }
                            code { "progress={row.progress}; style={row.style}; diagnostics={row.diagnostics}" }
                        }
                    }
                }
            }
            Card { hoverable: true,
                CardHeader { "Reduced motion" }
                CardBody {
                    code { "{reduced_motion.renderer}: {reduced_motion.implementation}; progress={reduced_motion.progress}; diagnostics={reduced_motion.diagnostics}" }
                }
            }
            Card { hoverable: true,
                CardHeader { "Animation evidence" }
                CardBody {
                    VStack {
                        for row in evidence_rows {
                            code { "{row.fixture_id} {row.renderer}: shared={row.shared_hash}; artifact={row.artifact_hash}; path={row.artifact_path}; divergence={row.divergence_reason}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn RatzillaEmbeddingDemo() -> Element {
    let projection = ratzilla_embed::projection();
    let rows = projection.rows;
    let mount = projection.plan;
    let invalid_native_dom = ratzilla_embed::diagnostic_summary(&projection.invalid_native_dom_diagnostics);
    let input_policy = projection.input_policy;
    let boundary_label = projection.boundary_label;
    let parity_valid = projection.parity_valid;
    let mount_summary = format!(
        "preflight={} host={} fixture={} backend={} diagnostics={}",
        mount.accepted,
        mount.host_id,
        mount.fixture_id,
        mount.backend,
        mount.diagnostics.len()
    );
    let mut mount_generation = use_signal(|| 1_u64);
    let mut selected_fixture = use_signal(|| mount.fixture_id.to_string());
    #[allow(unused_mut)]
    let mut runtime_status = use_signal(|| {
        if cfg!(target_arch = "wasm32") {
            "preflight-accepted".to_string()
        } else {
            "target-unavailable".to_string()
        }
    });

    #[cfg(target_arch = "wasm32")]
    let mut mount_handle = use_signal(|| None::<rat_ratzilla::web_mount::EmbeddedMountHandle>);
    #[cfg(target_arch = "wasm32")]
    {
        let mount_plan = mount.clone();
        use_effect(move || {
            let generation = mount_generation();
            if let Some(previous) = mount_handle.write().take() {
                previous.unmount();
            }
            runtime_status.set("mounting".to_string());
            match rat_ratzilla::web_mount::mount_by_id(&mount_plan, generation) {
                Ok(handle) => {
                    mount_handle.set(Some(handle));
                    runtime_status.set("mounted".to_string());
                }
                Err(error) => runtime_status.set(format!("failed:{error:?}")),
            }
        });
        use_drop(move || {
            if let Some(handle) = mount_handle.write().take() {
                handle.unmount();
            }
        });
    }
    rsx! {
        VStack {
            Alert { title: "Interop boundary".to_string(),
                "{boundary_label}. {input_policy}."
            }
            Card { hoverable: true,
                CardHeader { "Mount preflight and runtime" }
                CardBody {
                    VStack {
                        code { "data boundary: {mount_summary}" }
                        code { "runtime={runtime_status}; generation={mount_generation}; selected={selected_fixture}" }
                        code { "parity row valid={parity_valid}; invalid native DOM claim diagnostics={invalid_native_dom}" }
                        HStack {
                            for row in rows.iter() {
                                {
                                    let fixture_id = row.fixture_id.clone();
                                    let fixture_for_click = fixture_id.clone();
                                    rsx! {
                                        div {
                                            "data-ratzilla-control": "fixture-{fixture_id}",
                                            Button {
                                            onclick: move |_| {
                                                selected_fixture.set(fixture_for_click.clone());
                                                #[cfg(target_arch = "wasm32")]
                                                {
                                                    let result = mount_handle
                                                        .read()
                                                        .as_ref()
                                                        .ok_or("mount unavailable")
                                                        .and_then(|handle| {
                                                            handle
                                                                .select_fixture(&fixture_for_click)
                                                                .map_err(|_| "fixture rejected")
                                                        });
                                                    runtime_status.set(if result.is_ok() {
                                                        "mounted:fixture-selected".to_string()
                                                    } else {
                                                        "failed:fixture-selection".to_string()
                                                    });
                                                }
                                            },
                                            "Show {row.label}"
                                            }
                                        }
                                    }
                                }
                            }
                            div { "data-ratzilla-control": "remount",
                                Button {
                                    onclick: move |_| mount_generation += 1,
                                    "Remount surface"
                                }
                            }
                            div { "data-ratzilla-control": "unmount",
                                Button {
                                    onclick: move |_| {
                                        #[cfg(target_arch = "wasm32")]
                                        if let Some(handle) = mount_handle.write().take() {
                                            handle.unmount();
                                            runtime_status.set("unmounted".to_string());
                                        }
                                    },
                                    "Unmount surface"
                                }
                            }
                        }
                    }
                }
            }
            div {
                id: ratzilla_embed::HOST_ID,
                "data-ratzilla-preflight": if mount.accepted { "accepted" } else { "rejected" },
                "data-ratzilla-runtime-view": "{runtime_status}",
                "data-ratzilla-generation-view": "{mount_generation}",
                "data-ratzilla-selected-fixture": "{selected_fixture}",
                "data-meteorite-native-dom-parity": "partial",
                tabindex: 0,
                style: "width: 100%; height: 480px; min-height: 480px; overflow: auto; border: 1px solid var(--met-color-border);",
            }
            for row in rows {
                Card { hoverable: true,
                    CardHeader {
                        HStack { gap: "var(--met-space-sm)".to_string(),
                            strong { "{row.fixture_id}" }
                            Badge { variant: Variant::Primary, "{row.renderer}" }
                            Badge { "embedded {row.status}" }
                            Badge { variant: Variant::Warning, "native DOM {row.native_dom_status}" }
                        }
                    }
                    CardBody {
                        VStack {
                            span { "Label: {row.label}" }
                            code { "Evidence: {row.evidence}" }
                            code { "Launch: {row.launch}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FixtureParityDemo() -> Element {
    let rows = fixture_parity_section_rows();
    let edge_rows = fixture_edge_section_rows();

    rsx! {
        VStack {
            Alert { title: "Shared fixture coverage".to_string(),
                "{fixture_parity_status_text()}: Subwayrat and Meteorite render the same parity facts with renderer-owned presentation."
            }
            for row in rows {
                Card { hoverable: true,
                    CardHeader {
                        HStack { gap: "var(--met-space-sm)".to_string(),
                            strong { "{row.fixture_id}" }
                            Badge { variant: Variant::Primary, "{row.family}" }
                            Badge { "{row.status}" }
                        }
                    }
                    CardBody {
                        VStack {
                            span { "Subwayrat: {row.subwayrat}" }
                            span { "Meteorite: {row.meteorite}" }
                            code { "Docs: {row.docs}" }
                        }
                    }
                }
            }
            SectionDivider { title: "Edge States" }
            for row in edge_rows {
                Card { hoverable: true,
                    CardHeader {
                        HStack { gap: "var(--met-space-sm)".to_string(),
                            strong { "{row.fixture_id}::{row.state_id}" }
                            Badge { variant: Variant::Warning, "{row.kind}" }
                            Badge { "{row.label}" }
                        }
                    }
                    CardBody {
                        VStack {
                            span { "Subwayrat: {row.subwayrat}" }
                            span { "Meteorite: {row.meteorite}" }
                            code { "Diagnostics: {row.diagnostics}" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_showcase_tree_renders_with_one_model_context() {
        // Every absorbed section reads the one context signal. A missing
        // provider, a hook-order change, or a component that reads the model
        // outside the provider panics this rebuild instead of rendering.
        let mut dom = VirtualDom::new(app);
        let mutations = dom.rebuild_to_vec();

        assert!(!mutations.edits.is_empty(), "the showcase rendered no DOM edits");
    }

    fn render_counts_after(message: state::AppMessage) -> (Vec<(&'static str, u64)>, usize) {
        use std::task::{Context, Waker};

        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let model = render_probe::take_model();
        let mut cx = Context::from_waker(Waker::noop());
        let mut edits = 0;

        render_probe::reset();
        dom.in_scope(ScopeId::APP, || dispatch(model, message));
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            edits += dom.render_immediate_to_vec().edits.len();
        }

        (render_probe::snapshot().into_iter().collect(), edits)
    }

    #[test]
    fn one_state_message_only_reruns_model_signal_subscribers() {
        let cases = [
            ("TabSelected", state::AppMessage::TabSelected("details".to_string())),
            (
                "ViewportChanged",
                state::AppMessage::ViewportChanged {
                    width: 800,
                    height: 600,
                },
            ),
        ];
        let mut receipt = String::from("message\tcomponent\texecutions\toutput_changed\tdom_edits\n");

        for (message, dispatch) in cases {
            let (counts, edits) = render_counts_after(dispatch);
            let components = [
                ("ButtonDemo", false),
                ("ChromeDemo", false),
                ("FormControlsDemo", false),
                ("FormFieldDemo", false),
                ("RuntimeEvidencePanel", message == "TabSelected" || message == "ViewportChanged"),
                ("Showcase", false),
            ];
            for (component, output_changed) in components {
                let executions =
                    counts.iter().find(|(name, _)| *name == component).map(|(_, count)| *count).unwrap_or(0);
                receipt.push_str(&format!("{message}\t{component}\t{executions}\t{output_changed}\t{edits}\n"));
            }
        }

        let checked = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../docs/generated/elm-widget-default/render-count.tsv"
        ))
        .expect("the checked render-count receipt is missing");
        assert_eq!(checked, receipt, "render counts changed; review the new rerender set before updating the receipt");
    }

    #[test]
    fn the_extended_sections_mount_their_components() {
        // Each added demo constructs its real component with deterministic
        // state on mount: a missing required prop, a lost context, or a
        // panic in a controlled reducer fails this rebuild.
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let edits = format!("{:?}", dom.render_immediate_to_vec().edits);

        assert!(!edits.is_empty(), "the extended sections rendered nothing");
    }

    #[test]
    fn each_extended_demo_renders_on_its_own() {
        fn assert_mounts(name: &str, root: fn() -> Element) {
            let mut dom = VirtualDom::new(root);
            let mutations = dom.rebuild_to_vec();
            assert!(!mutations.edits.is_empty(), "{name} rendered no edits");
        }

        assert_mounts("accordion", navigation::AccordionDemo);
        assert_mounts("date-time", navigation::DateTimeDemo);
        assert_mounts("markdown", navigation::MarkdownDemo);
        assert_mounts("command-palette", navigation::CommandPaletteDemo);
        assert_mounts("data-table-basic", collections::BasicDataTableDemo);
        assert_mounts("data-table-edit", collections::EditDataTableDemo);
        assert_mounts("tree", collections::TreeDemo);
        assert_mounts("form-controls", forms::FormExtrasDemo);
        assert_mounts("radio-group", forms::RadioGroupDemo);
        assert_mounts("status-overlay", forms::StatusExtrasDemo);
        assert_mounts("simple-tabs", forms::SimpleTabsDemo);
        assert_mounts("theme-switcher", forms::ThemeSwitcherDemo);
        assert_mounts("modal", overlays::ModalDemo);
        assert_mounts("shortcuts-overlay", overlays::ShortcutsDemo);
        assert_mounts("leader-key", overlays::LeaderKeyDemo);
        assert_mounts("catalog-leader", overlays::CatalogLeaderDemo);
        assert_mounts("toast-container", overlays::ToastContainerDemo);
        assert_mounts("layout", layout_examples::LayoutPrimitivesDemo);
    }

    #[test]
    fn animation_parity_projection_exposes_css_and_hash_evidence() {
        let projection = animation::projection();

        assert!(projection.rows.iter().any(|row| row.implementation.contains("css")));
        assert!(projection.rows.iter().any(|row| row.implementation.contains("tachyonfx")));
        assert!(projection.evidence_rows.iter().all(|row| !row.shared_hash.is_empty()));
    }

    #[test]
    fn ratzilla_embedding_projection_separates_native_dom_status() {
        let projection = ratzilla_embed::projection();

        assert!(projection.plan.is_accepted());
        assert!(projection.rows.iter().any(|row| row.fixture_id == "chrome.shell"));
        assert!(projection.boundary_label.contains("not native Dioxus"));
        assert!(
            projection
                .invalid_native_dom_diagnostics
                .iter()
                .any(|diagnostic| diagnostic.contains("InvalidStatusRelationship"))
        );
    }

    #[test]
    fn fixture_parity_section_exposes_shared_rows() {
        let rows = fixture_parity_section_rows();

        assert!(rows.iter().any(|row| row.fixture_id == "dialog.basic"));
        assert!(rows.iter().any(|row| row.subwayrat.contains("supported")));
        assert!(rows.iter().any(|row| row.meteorite.contains("supported")));
        assert!(rows.iter().any(|row| row.docs.contains("docs/")));
    }

    #[test]
    fn fixture_edge_section_exposes_diagnostic_rows() {
        let rows = fixture_edge_section_rows();

        assert!(rows.iter().any(|row| row.state_id == "invalid-input"));
        assert!(rows.iter().any(|row| row.diagnostics.contains("rejected")));
        assert!(rows.iter().any(|row| row.meteorite.contains("responsive layout")));
    }

    #[test]
    fn fixture_parity_section_reports_valid_baseline() {
        assert_eq!(fixture_parity_status_text(), "Parity baseline validates");
    }

    #[test]
    fn searchable_select_demo_options_include_default_value() {
        let options = searchable_select_demo_options();

        assert_eq!(options.len(), SEARCHABLE_SELECT_OPTION_COUNT);
        assert!(options.iter().any(|option| option == SEARCHABLE_SELECT_DEFAULT_VALUE));
    }

    #[test]
    fn searchable_select_demo_options_reject_missing_value() {
        let options = searchable_select_demo_options();

        assert!(!options.iter().any(|option| option == MISSING_SEARCH_OPTION));
    }

    #[test]
    fn parameter_demo_definitions_include_required_column() {
        let definitions = parameter_demo_definitions();

        assert_eq!(definitions.len(), PARAMETER_DEFINITION_COUNT);
        assert!(
            definitions
                .iter()
                .any(|definition| { definition.name == PARAMETER_COLUMN_NAME && definition.required })
        );
    }

    #[test]
    fn parameter_demo_definitions_do_not_depend_on_seaglass_names() {
        let definitions = parameter_demo_definitions();

        assert!(!definitions.iter().any(|definition| definition.name.contains("seaglass")));
    }

    #[test]
    fn parameter_demo_columns_include_expected_columns() {
        let columns = parameter_demo_columns();

        assert_eq!(columns.len(), PARAMETER_COLUMN_COUNT);
        assert!(columns.iter().any(|column| column == PARAMETER_COLUMN_AMOUNT));
        assert!(columns.iter().any(|column| column == PARAMETER_COLUMN_STATUS));
    }

    #[test]
    fn parameter_demo_values_reject_unknown_key() {
        let values = parameter_demo_values();

        assert!(!values.contains_key(UNKNOWN_PARAMETER_KEY));
    }

    #[test]
    fn theme_mode_for_showcase_theme_name_maps_dark_theme() {
        let mode = theme_mode_for_showcase_theme_name("dark");

        assert_eq!(mode, ThemeMode::Dark);
    }

    #[test]
    fn theme_mode_for_showcase_theme_name_falls_back_for_unknown_theme() {
        let mode = theme_mode_for_showcase_theme_name("unknown");

        assert_eq!(mode, ThemeMode::Light);
    }
}
