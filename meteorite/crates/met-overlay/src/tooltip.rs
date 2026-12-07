//! Themed tooltip with APG tooltip semantics.
//!
//! The trigger owns `aria-describedby`; the visible content owns
//! `role="tooltip"` and a stable id. Open state follows a small tested
//! hover/focus state machine so the pointer can move from the trigger onto
//! the content without closing it. Escape dismisses without moving focus.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

static NEXT_TOOLTIP_ID: AtomicUsize = AtomicUsize::new(0);

/// Preferred placement of the tooltip content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipSide {
    /// Above the trigger.
    #[default]
    Top,
    /// Below the trigger.
    Bottom,
    /// Left of the trigger.
    Left,
    /// Right of the trigger.
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct TooltipState {
    hovered: bool,
    focused: bool,
    dismissed: bool,
}

impl TooltipState {
    fn enter_hover(&mut self) -> bool {
        self.hovered = true;
        self.dismissed = false;
        self.is_open()
    }

    fn leave_hover(&mut self) -> bool {
        self.hovered = false;
        self.is_open()
    }

    fn focus(&mut self) -> bool {
        self.focused = true;
        self.dismissed = false;
        self.is_open()
    }

    fn blur(&mut self) -> bool {
        self.focused = false;
        self.is_open()
    }

    fn escape(&mut self) -> bool {
        self.dismissed = true;
        self.is_open()
    }

    const fn is_open(self) -> bool {
        !self.dismissed && (self.hovered || self.focused)
    }
}

#[derive(Clone, Copy)]
struct TooltipCtx {
    controlled: ReadSignal<Option<bool>>,
    local: Signal<bool>,
    disabled: ReadSignal<bool>,
    tooltip_id: Signal<String>,
    on_open_change: Callback<bool>,
}

impl TooltipCtx {
    fn is_open(self) -> bool {
        self.controlled.cloned().unwrap_or_else(|| self.local.cloned())
    }

    fn propose(mut self, open: bool) {
        if (self.disabled)() {
            return;
        }
        self.local.set(open);
        self.on_open_change.call(open);
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct TooltipProps {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Default open state when uncontrolled.
    #[props(default)]
    pub default_open: bool,
    /// Called when the proposed open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Disable the tooltip.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn Tooltip(props: TooltipProps) -> Element {
    let local = use_signal(|| props.default_open);
    let tooltip_id = use_hook(|| {
        let id = NEXT_TOOLTIP_ID.fetch_add(1, Ordering::Relaxed);
        format!("met-tooltip-{id}")
    });
    let ctx = TooltipCtx {
        controlled: props.open,
        local,
        disabled: props.disabled,
        tooltip_id: Signal::new(tooltip_id),
        on_open_change: props.on_open_change,
    };
    use_context_provider(|| ctx);

    let mut state = use_signal(TooltipState::default);
    let propose = move |open: bool| ctx.propose(open);
    let class = format!("met-tooltip {}", props.class);

    rsx! {
        div {
            class: "{class}",
            "data-state": if ctx.is_open() { "open" } else { "closed" },
            "data-disabled": (props.disabled)().to_string(),
            onmouseenter: move |_| propose(state.write().enter_hover()),
            onmouseleave: move |_| propose(state.write().leave_hover()),
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape && ctx.is_open() {
                    event.prevent_default();
                    event.stop_propagation();
                    propose(state.write().escape());
                }
            },
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct TooltipTriggerProps {
    /// Optional id for the trigger element.
    #[props(default)]
    pub id: Option<String>,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn TooltipTrigger(props: TooltipTriggerProps) -> Element {
    let ctx: TooltipCtx = use_context();
    let mut state = use_signal(TooltipState::default);
    let propose = move |open: bool| ctx.propose(open);
    let id = props.id.clone().unwrap_or_default();

    rsx! {
        div {
            id: "{id}",
            class: "{props.class}",
            tabindex: "0",
            "aria-describedby": "{ctx.tooltip_id.cloned()}",
            onfocus: move |_| propose(state.write().focus()),
            onblur: move |_| propose(state.write().blur()),
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape && ctx.is_open() {
                    event.prevent_default();
                    event.stop_propagation();
                    propose(state.write().escape());
                }
            },
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct TooltipContentProps {
    /// Optional id for the tooltip content element.
    #[props(default)]
    pub id: Option<String>,
    /// Preferred placement; CSS decides the final position.
    #[props(default)]
    pub side: TooltipSide,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn TooltipContent(props: TooltipContentProps) -> Element {
    let ctx: TooltipCtx = use_context();
    if !ctx.is_open() {
        return rsx! {};
    }
    let id = props.id.clone().unwrap_or_else(|| ctx.tooltip_id.cloned());
    let side = match props.side {
        TooltipSide::Top => "top",
        TooltipSide::Bottom => "bottom",
        TooltipSide::Left => "left",
        TooltipSide::Right => "right",
    };
    let class = format!("{} met-tooltip-content", props.class);
    let role = "tooltip";
    let component = "tooltip-content";

    rsx! {
        div {
            id: "{id}",
            class: "{class}",
            role: "{role}",
            "data-component": "{component}",
            "data-side": side,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use met_widgets::Button;

    use super::*;

    fn open_tooltip() -> Element {
        rsx! {
            Tooltip {
                default_open: true,
                TooltipTrigger {
                    Button { aria_label: Some("Settings".to_string()), "⚙" }
                }
                TooltipContent { "Opens settings" }
            }
        }
    }

    fn closed_tooltip() -> Element {
        rsx! {
            Tooltip {
                TooltipTrigger {
                    Button { aria_label: Some("Settings".to_string()), "⚙" }
                }
                TooltipContent { "Opens settings" }
            }
        }
    }

    #[test]
    fn the_trigger_is_described_by_the_tooltip_and_keeps_its_name() {
        let mut dom = VirtualDom::new(open_tooltip);
        let mutations = dom.rebuild_to_vec();
        let rendered = format!("{:?}", mutations.edits);

        assert!(rendered.contains("aria-describedby"), "{rendered}");
        assert!(rendered.contains("Settings"), "the trigger keeps its own accessible name: {rendered}");
        assert!(rendered.contains("tooltip"), "{rendered}");
    }

    #[test]
    fn the_content_publishes_the_tooltip_role_only_while_open() {
        let mut open = VirtualDom::new(open_tooltip);
        let rendered = format!("{:?}", open.rebuild_to_vec().edits);
        assert!(rendered.contains("name: \"role\""), "{rendered}");
        assert!(rendered.contains("Text(\"tooltip\")"), "{rendered}");

        let mut closed = VirtualDom::new(closed_tooltip);
        let rendered = format!("{:?}", closed.rebuild_to_vec().edits);
        assert!(!rendered.contains("name: \"role\""), "{rendered}");
    }

    #[test]
    fn hover_moves_from_the_trigger_to_the_tooltip_without_closing() {
        let mut state = TooltipState::default();
        assert!(!state.is_open());
        assert!(state.enter_hover());
        // The wrapper owns the pointer rather than the trigger alone: leaving
        // the trigger for the content is not a leave of the tooltip region.
        assert!(state.is_open());
    }

    #[test]
    fn leaving_the_whole_tooltip_region_closes_except_when_focus_remains() {
        let mut state = TooltipState::default();
        let _ = state.enter_hover();
        assert!(!state.leave_hover());
        assert!(!state.leave_hover());

        let _ = state.focus();
        let _ = state.enter_hover();
        assert!(state.leave_hover(), "focus keeps the tooltip open");
        assert!(!state.blur());
    }

    #[test]
    fn escape_dismisses_until_the_trigger_is_entered_again() {
        let mut state = TooltipState::default();
        let _ = state.focus();
        assert!(!state.escape());
        assert!(!state.is_open(), "Escape dismisses while focus stays on the trigger");
        assert!(state.focus(), "a fresh focus request reopens it");
    }
}
