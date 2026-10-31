use dioxus::prelude::*;
use ratcore::validated_values::UnitInterval;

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
    /// Validated initial split ratio. Defaults to one half.
    #[props(default = UnitInterval::HALF)]
    pub ratio: UnitInterval,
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

fn split_percentages(ratio: UnitInterval) -> (u32, u32) {
    // Round: truncating turned 0.29 (28.999999999999996 after the multiply) into 28.
    let first = (ratio.get() * TOTAL_PERCENT_F64).round() as u32;
    let second = TOTAL_PERCENT.saturating_sub(first);
    (first, second)
}

#[cfg(test)]
mod tests {
    use ratcore::validated_values::ValueErrorKind;

    use super::*;

    const QUARTER_PERCENT: u32 = 25;
    const REMAINING_PERCENT: u32 = 75;

    #[test]
    fn split_percentages_preserve_existing_rounding_and_total() {
        let quarter = UnitInterval::try_new(0.25).unwrap();
        assert_eq!(split_percentages(quarter), (QUARTER_PERCENT, REMAINING_PERCENT));
        assert_eq!(split_percentages(UnitInterval::ZERO), (0, TOTAL_PERCENT));
        assert_eq!(split_percentages(UnitInterval::FULL), (TOTAL_PERCENT, 0));
    }

    #[test]
    fn split_percentages_are_not_off_by_one_from_float_representation_error() {
        // 0.29 * 100.0 and 0.57 * 100.0 are 28.999999999999996 and 56.99999999999999.
        assert_eq!(split_percentages(UnitInterval::try_new(0.29).unwrap()), (29, 71));
        assert_eq!(split_percentages(UnitInterval::try_new(0.57).unwrap()), (57, 43));
    }

    #[test]
    fn malformed_ratios_fail_before_layout() {
        for invalid in [-1.0, 2.0] {
            assert_eq!(UnitInterval::try_new(invalid).unwrap_err().kind, ValueErrorKind::OutOfRange);
        }
        assert_eq!(UnitInterval::try_new(f64::NAN).unwrap_err().kind, ValueErrorKind::NonFinite);
    }
}
