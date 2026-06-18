use dioxus::prelude::*;
use met_core::Size;
use met_core::Theme;
use met_core::ThemeProvider;
use met_core::Variant;
use met_core::use_theme_signal;
use met_layout::HStack;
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
use met_widgets::Loader;
use met_widgets::LoaderType;
use met_widgets::Progress;
use met_widgets::Select;
use met_widgets::Slider;
use met_widgets::Spinner;
use met_widgets::Switch;
use met_widgets::Tabs;
use met_widgets::ValidationState;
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

mod knowledge;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    rsx! {
        ThemeProvider { theme: Theme::dark(),
            ToastProvider {
                Showcase {}
            }
        }
    }
}

// ── Main showcase ───────────────────────────────────────────────────

#[component]
fn Showcase() -> Element {
    let mut theme_sig = use_theme_signal();
    let is_dark = theme_sig.read().name == "dark";

    rsx! {
        div {
            style: "background: var(--met-bg); color: var(--met-fg); min-height: 100vh; padding: var(--met-space-lg); max-width: 960px; margin: 0 auto;",

            h1 { style: "margin-bottom: var(--met-space-lg);", "☄️ meteorite showcase" }

            // Theme toggle
            HStack {
                Button {
                    variant: Variant::Secondary,
                    onclick: move |_| {
                        let next = if is_dark { Theme::light() } else { Theme::dark() };
                        theme_sig.set(next);
                    },
                    if is_dark { "☀️ Light mode" } else { "🌙 Dark mode" }
                }
            }

            SectionDivider { title: "Buttons" }
            ButtonDemo {}

            SectionDivider { title: "Badges" }
            BadgeDemo {}

            SectionDivider { title: "Alerts" }
            AlertDemo {}

            SectionDivider { title: "Cards" }
            CardDemo {}

            SectionDivider { title: "Icons" }
            IconDemo {}

            SectionDivider { title: "Form Controls" }
            FormControlsDemo {}

            SectionDivider { title: "Form Field" }
            FormFieldDemo {}

            SectionDivider { title: "Checkbox & Switch" }
            CheckboxSwitchDemo {}

            SectionDivider { title: "Slider" }
            SliderDemo {}

            SectionDivider { title: "Select" }
            SelectDemo {}

            SectionDivider { title: "Progress" }
            ProgressDemo {}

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
    ratcore::showcase_fixtures::built_in_fixture_parity_summary()
        .rows
        .into_iter()
        .map(|row| ParitySectionRow {
            fixture_id: row.fixture_id,
            family: row.family,
            subwayrat: row.subwayrat,
            meteorite: row.meteorite,
            docs: row.documentation_target,
            status: row.status,
        })
        .collect()
}

fn fixture_edge_section_rows() -> Vec<EdgeSectionRow> {
    ratcore::showcase_fixtures::built_in_fixture_parity_summary()
        .edge_states
        .into_iter()
        .map(|row| EdgeSectionRow {
            fixture_id: row.fixture_id,
            state_id: row.state_id,
            label: row.label,
            kind: row.kind,
            subwayrat: row.subwayrat,
            meteorite: row.meteorite,
            diagnostics: row.diagnostics,
        })
        .collect()
}

fn fixture_parity_status_text() -> &'static str {
    if ratcore::showcase_fixtures::built_in_fixture_parity_summary().is_valid() {
        "Parity baseline validates"
    } else {
        "Parity baseline has diagnostics"
    }
}

// ── Section divider helper ──────────────────────────────────────────

#[component]
fn SectionDivider(title: String) -> Element {
    rsx! {
        div { style: "margin-top: var(--met-space-xl);",
            Divider { text: title }
        }
    }
}

// ── Demos ───────────────────────────────────────────────────────────

#[component]
fn ButtonDemo() -> Element {
    let mut count = use_signal(|| 0);

    rsx! {
        VStack {
            HStack {
                Button { onclick: move |_| count += 1, "Clicked {count} times" }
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
    let mut text = use_signal(|| "Hello".to_string());

    rsx! {
        VStack {
            FormGroup {
                FormLabel { text: "Text Input".to_string(), required: true }
                FormInput {
                    value: text(),
                    onchange: move |v: String| text.set(v),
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
    let mut name = use_signal(String::new);
    let mut email = use_signal(|| "bad-email".to_string());

    rsx! {
        VStack {
            FormField {
                label: "Name".to_string(),
                value: name(),
                input_type: InputType::Text,
                on_change: move |v: String| name.set(v),
                required: true,
                placeholder: "Your name".to_string(),
                help_text: "Enter your full name".to_string(),
            }
            FormField {
                label: "Email".to_string(),
                value: email(),
                input_type: InputType::Email,
                on_change: move |v: String| email.set(v),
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
                    side: dioxus_primitives::ContentSide::Bottom,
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
                    span { "Graph: {projection.graph}" }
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
                        Alert { variant: Variant::Danger, title: "Projection issue".to_string(), "{issue}" }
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
}
