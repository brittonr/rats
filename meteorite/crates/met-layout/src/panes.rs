use dioxus::prelude::*;

const MIN_RATIO: f64 = 0.0;
const MAX_RATIO: f64 = 1.0;
const TOTAL_PERCENT_F64: f64 = 100.0;
const TOTAL_PERCENT: u32 = 100;

/// Split direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitDirection {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Props, Clone, PartialEq)]
pub struct SplitProps {
    #[props(default)]
    pub direction: SplitDirection,
    /// Initial split ratio (0.0 to 1.0). Defaults to 0.5.
    #[props(default = 0.5)]
    pub ratio: f64,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn Split(props: SplitProps) -> Element {
    let (pct, rest) = split_percentages(props.ratio);
    let dir = match props.direction {
        SplitDirection::Horizontal => "met-split-horizontal",
        SplitDirection::Vertical => "met-split-vertical",
    };

    rsx! {
        div { class: "met-split {dir} {props.class}",
            div { class: "met-split-pane", style: "flex: {pct};" }
            div { class: "met-split-handle" }
            div { class: "met-split-pane", style: "flex: {rest};" }
        }
    }
}

fn split_percentages(ratio: f64) -> (u32, u32) {
    let first = (ratio.clamp(MIN_RATIO, MAX_RATIO) * TOTAL_PERCENT_F64) as u32;
    let second = TOTAL_PERCENT.saturating_sub(first);

    (first, second)
}

#[cfg(test)]
mod tests {
    const QUARTER_RATIO: f64 = 0.25;
    const OVERFULL_RATIO: f64 = 2.0;
    const NEGATIVE_RATIO: f64 = -1.0;
    const QUARTER_PERCENT: u32 = 25;
    const REMAINING_PERCENT: u32 = 75;

    #[test]
    fn split_percentages_sum_to_total() {
        assert_eq!(super::split_percentages(QUARTER_RATIO), (QUARTER_PERCENT, REMAINING_PERCENT));
    }

    #[test]
    fn split_percentages_clamp_invalid_ratio() {
        assert_eq!(super::split_percentages(OVERFULL_RATIO), (super::TOTAL_PERCENT, 0));
        assert_eq!(super::split_percentages(NEGATIVE_RATIO), (0, super::TOTAL_PERCENT));
    }
}
