//! Themed slider wrapping `dioxus_primitives::slider`.

use dioxus::prelude::*;

const DEFAULT_SLIDER_VALUE: f64 = 0.0;
const DEFAULT_SLIDER_MIN: f64 = 0.0;
const DEFAULT_SLIDER_MAX: f64 = 100.0;
const DEFAULT_SLIDER_STEP: f64 = 1.0;

pub type SliderValue = f64;

#[derive(Props, Clone, PartialEq)]
pub struct SliderProps {
    /// Controlled value
    pub value: ReadSignal<Option<SliderValue>>,
    /// Default value when uncontrolled
    #[props(default = DEFAULT_SLIDER_VALUE)]
    pub default_value: SliderValue,
    #[props(default = DEFAULT_SLIDER_MIN)]
    pub min: f64,
    #[props(default = DEFAULT_SLIDER_MAX)]
    pub max: f64,
    #[props(default = DEFAULT_SLIDER_STEP)]
    pub step: f64,
    /// Whether the slider is disabled
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Called when value changes
    #[props(default)]
    pub on_value_change: Callback<SliderValue>,
    /// Accessible label
    #[props(default)]
    pub label: ReadSignal<Option<String>>,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn Slider(props: SliderProps) -> Element {
    let value = use_memo(move || (props.value)().map(to_primitive_slider_value));
    let default_value = to_primitive_slider_value(props.default_value);
    let on_value_change = props.on_value_change;

    rsx! {
        dioxus_primitives::slider::Slider {
            class: "met-slider {props.class}",
            value,
            default_value,
            min: props.min,
            max: props.max,
            step: props.step,
            disabled: props.disabled,
            on_value_change: move |value| on_value_change.call(from_primitive_slider_value(value)),
            label: props.label,
            dioxus_primitives::slider::SliderTrack {
                dioxus_primitives::slider::SliderRange {}
            }
            dioxus_primitives::slider::SliderThumb {}
        }
    }
}

fn to_primitive_slider_value(value: SliderValue) -> dioxus_primitives::slider::SliderValue {
    dioxus_primitives::slider::SliderValue::Single(value)
}

fn from_primitive_slider_value(value: dioxus_primitives::slider::SliderValue) -> SliderValue {
    match value {
        dioxus_primitives::slider::SliderValue::Single(value) => value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_SLIDER_VALUE: SliderValue = 42.0;

    #[test]
    fn slider_value_roundtrip_preserves_single_value() {
        let primitive = to_primitive_slider_value(SAMPLE_SLIDER_VALUE);
        let roundtrip = from_primitive_slider_value(primitive);

        assert_eq!(roundtrip, SAMPLE_SLIDER_VALUE);
    }

    #[test]
    fn slider_value_default_roundtrip_preserves_zero() {
        let primitive = to_primitive_slider_value(DEFAULT_SLIDER_VALUE);
        let roundtrip = from_primitive_slider_value(primitive);

        assert_eq!(roundtrip, DEFAULT_SLIDER_VALUE);
    }
}
