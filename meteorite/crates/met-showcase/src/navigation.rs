//! Navigation and content components: accordion, date/time, markdown, palette.

use dioxus::prelude::*;
use met_command_palette::CommandPalette;
use met_command_palette::PaletteItem;
use met_datepicker::CalDate;
use met_datepicker::DatePicker;
use met_datepicker::TimeInput;
use met_layout::HStack;
use met_layout::VStack;
use met_markdown::Markdown;
use met_widgets::Accordion;
use met_widgets::AccordionSection;
use met_widgets::Button;
use ratcore::action_registry::ActionId;
use ratcore::validated_values::ClockTime;

/// Collapsible sections, including one that starts open.
#[component]
pub fn AccordionDemo() -> Element {
    rsx! {
        div {
            "data-met-showcase-component": "accordion",
            Accordion {
                allow_multiple: true,
                default_open: vec!["basics".to_string()],
                items: vec![
                    AccordionSection::new(
                        "basics",
                        "Basics",
                        rsx! { p { "Accordion wraps dioxus-primitives and keeps its own section state." } },
                    ),
                    AccordionSection::new(
                        "advanced",
                        "Advanced",
                        rsx! { p { "Multiple sections can be open at once." } },
                    ),
                    AccordionSection::new(
                        "disabled",
                        "Disabled section",
                        rsx! { p { "This section cannot be opened." } },
                    )
                    .disabled(),
                ],
            }
        }
    }
}

/// Controlled calendar and time input.
#[component]
pub fn DateTimeDemo() -> Element {
    let mut date = use_signal(|| CalDate::new(2026, 4, 15).ok());
    let mut time = use_signal(|| ClockTime::new(14, 30).expect("fixture time is valid"));
    let today = CalDate::new(2026, 4, 15).expect("fixture date is valid");

    rsx! {
        div {
            "data-met-showcase-component": "date-time",
            HStack { gap: "var(--met-space-lg)".to_string(),
                VStack {
                    DatePicker {
                        value: date(),
                        today: Some(today),
                        on_change: move |next| date.set(Some(next)),
                    }
                    span { style: "font-size: var(--met-font-size-sm); color: var(--met-muted);",
                        "selected: {date().map(|value| value.to_string()).unwrap_or_default()}"
                    }
                }
                VStack {
                    TimeInput {
                        time: time(),
                        on_change: move |next| time.set(next),
                    }
                    span { style: "font-size: var(--met-font-size-sm); color: var(--met-muted);",
                        "time: {time().to_string()}"
                    }
                }
            }
        }
    }
}

/// Markdown rendering with headings, lists, code, and a quote.
#[component]
pub fn MarkdownDemo() -> Element {
    let content = "# Release notes\n\n\
        **Meteorite** renders *markdown* through a shared parser.\n\n\
        - headings\n- lists\n- code\n\n\
        ```rust\nlet components = \"all\";\n```\n\n\
        > Blocks are caller-supplied strings.\n"
        .to_string();

    rsx! {
        div {
            "data-met-showcase-component": "markdown",
            Markdown { content }
        }
    }
}

/// Command palette with caller-owned open state and a typed selection callback.
#[component]
pub fn CommandPaletteDemo() -> Element {
    let mut open = use_signal(|| false);
    let mut selected = use_signal(|| "none".to_string());
    let items = vec![
        PaletteItem::new(ActionId::new("file.save"), "Save file").shortcut("Ctrl+S"),
        PaletteItem::new(ActionId::new("file.open"), "Open file").shortcut("Ctrl+O"),
        PaletteItem::new(ActionId::new("view.theme"), "Toggle theme"),
    ];

    rsx! {
        div {
            "data-met-showcase-component": "command-palette",
            VStack {
                HStack {
                    Button {
                        onclick: move |_| open.set(true),
                        "Open CommandPalette"
                    }
                    span { "selected: {selected()}" }
                }
                CommandPalette {
                    open: open(),
                    items,
                    on_select: move |id: ActionId| {
                        selected.set(id.as_str().to_string());
                        open.set(false);
                    },
                    on_close: move |_| open.set(false),
                }
            }
        }
    }
}
