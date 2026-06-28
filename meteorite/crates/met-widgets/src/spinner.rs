use dioxus::prelude::*;
use met_core::Size;
use met_core::Variant;

const SPINNER_BASE_CLASS: &str = "met-spinner";
const SPINNER_CENTERED_CLASS: &str = "met-spinner-centered";
const SPINNER_SVG_CLASS: &str = "met-spinner-svg";
const SPINNER_TRACK_CLASS: &str = "met-spinner-track";
const SPINNER_ARC_CLASS: &str = "met-spinner-arc";
const SPINNER_LABEL_CLASS: &str = "met-spinner-label";
const LOADING_OVERLAY_BASE_CLASS: &str = "met-loading-overlay";
const LOADING_OVERLAY_BLUR_CLASS: &str = "met-loading-overlay-blur";
const DEFAULT_LOADING_MESSAGE: &str = "Loading...";
const SPINNER_VIEW_BOX: &str = "0 0 24 24";
const SPINNER_CENTER: &str = "12";
const SPINNER_RADIUS: &str = "10";
const SPINNER_STROKE_WIDTH: &str = "4";
const SPINNER_ARC_PATH: &str =
    "M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z";

#[derive(Props, Clone, PartialEq)]
pub struct SpinnerProps {
    #[props(default)]
    pub size: Size,
    #[props(default)]
    pub variant: Variant,
    /// Optional text label next to the spinner
    #[props(default)]
    pub label: Option<String>,
    /// Center the spinner in its container
    #[props(default = false)]
    pub centered: bool,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn Spinner(props: SpinnerProps) -> Element {
    let class = spinner_classes(props.size, props.variant, props.centered, &props.class);

    rsx! {
        div {
            class: "{class}",
            role: "status",
            "data-testid": props.testid.unwrap_or_default(),
            svg {
                class: SPINNER_SVG_CLASS,
                xmlns: "http://www.w3.org/2000/svg",
                fill: "none",
                view_box: SPINNER_VIEW_BOX,
                circle {
                    class: SPINNER_TRACK_CLASS,
                    cx: SPINNER_CENTER,
                    cy: SPINNER_CENTER,
                    r: SPINNER_RADIUS,
                    stroke: "currentColor",
                    stroke_width: SPINNER_STROKE_WIDTH,
                }
                path {
                    class: SPINNER_ARC_CLASS,
                    fill: "currentColor",
                    d: SPINNER_ARC_PATH,
                }
            }
            if let Some(label) = &props.label {
                span { class: SPINNER_LABEL_CLASS, {label.clone()} }
            }
        }
    }
}

/// Full-screen loading overlay with spinner.
#[derive(Props, Clone, PartialEq)]
pub struct LoadingOverlayProps {
    pub visible: bool,
    #[props(default = DEFAULT_LOADING_MESSAGE.to_string())]
    pub message: String,
    #[props(default = false)]
    pub background_blurred: bool,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn LoadingOverlay(props: LoadingOverlayProps) -> Element {
    if !props.visible {
        return rsx! {};
    }

    let class = loading_overlay_classes(props.background_blurred, &props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            Spinner {
                size: Size::Lg,
                centered: true,
                label: props.message,
            }
        }
    }
}

fn spinner_classes(size: Size, variant: Variant, centered: bool, extra_class: &str) -> String {
    let variant_class = variant.class();
    let centered_class = if centered { SPINNER_CENTERED_CLASS } else { "" };

    join_classes(&[
        SPINNER_BASE_CLASS,
        size.class(),
        &variant_class,
        centered_class,
        extra_class,
    ])
}

fn loading_overlay_classes(background_blurred: bool, extra_class: &str) -> String {
    let blur_class = if background_blurred {
        LOADING_OVERLAY_BLUR_CLASS
    } else {
        ""
    };

    join_classes(&[LOADING_OVERLAY_BASE_CLASS, blur_class, extra_class])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-spinner";

    #[test]
    fn spinner_classes_include_size_variant_centering_and_extra_class() {
        let classes = spinner_classes(Size::Lg, Variant::Primary, true, EXTRA_CLASS);

        assert_eq!(classes, "met-spinner met-lg met-primary met-spinner-centered consumer-spinner");
    }

    #[test]
    fn spinner_classes_omit_empty_optional_classes() {
        let classes = spinner_classes(Size::Md, Variant::Default, false, "");

        assert_eq!(classes, "met-spinner met-md met-default");
    }

    #[test]
    fn loading_overlay_classes_include_blur_and_extra_class() {
        let classes = loading_overlay_classes(true, EXTRA_CLASS);

        assert_eq!(classes, "met-loading-overlay met-loading-overlay-blur consumer-spinner");
    }

    #[test]
    fn loading_overlay_classes_omit_empty_optional_classes() {
        let classes = loading_overlay_classes(false, "");

        assert_eq!(classes, "met-loading-overlay");
    }
}
