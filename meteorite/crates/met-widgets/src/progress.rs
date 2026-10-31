//! Themed progress bar wrapping `dioxus_primitives::progress`.

use dioxus::prelude::*;
pub use dioxus_primitives::progress::ProgressIndicator;
use met_core::Variant;

#[derive(Props, Clone, PartialEq)]
pub struct ProgressProps {
    /// Current value (0.0 to max)
    pub value: ReadSignal<Option<f64>>,
    /// Maximum value (default 100.0)
    #[props(default = ReadSignal::new(Signal::new(100.0)))]
    pub max: ReadSignal<f64>,
    #[props(default)]
    pub variant: Variant,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn Progress(props: ProgressProps) -> Element {
    let class = progress_classes(props.variant, &props.class);
    rsx! {
        dioxus_primitives::progress::Progress {
            class: "{class}",
            value: props.value,
            max: props.max,
            ProgressIndicator {
                class: "met-progress-bar",
            }
        }
    }
}

const PROGRESS_BASE_CLASS: &str = "met-progress";

fn progress_classes(variant: Variant, extra_class: &str) -> String {
    // `.met-default` points --_c at the text colour; the plain bar keeps the primary colour.
    let variant_class = match variant {
        Variant::Default => String::new(),
        other => other.class(),
    };
    join_classes(&[PROGRESS_BASE_CLASS, &variant_class, extra_class])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-progress";

    #[test]
    fn progress_classes_carry_the_variant_and_extra_class() {
        let classes = progress_classes(Variant::Danger, EXTRA_CLASS);

        assert!(classes.contains("met-progress"), "{classes}");
        assert!(classes.contains("met-danger"), "{classes}");
        assert!(classes.contains(EXTRA_CLASS), "{classes}");
    }

    #[test]
    fn the_default_variant_keeps_the_primary_bar_colour() {
        // `.met-default` would repoint --_c at the text colour; the plain bar keeps the primary.
        let classes = progress_classes(Variant::Default, "");

        assert_eq!(classes, "met-progress");
    }

    #[test]
    fn the_rendered_bar_carries_the_variant_class() {
        fn harness() -> Element {
            rsx! {
                Progress { value: 25.0, variant: Variant::Danger }
            }
        }

        let mut dom = VirtualDom::new(harness);
        let edits = format!("{:?}", dom.rebuild_to_vec().edits);

        assert!(edits.contains("met-danger"), "{edits}");
    }
}
