use dioxus::prelude::*;

const LOADER_COUNT_DEFAULT: usize = 3;
const LOADER_COUNT_MAX: usize = 10;
const SKELETON_LINES_DEFAULT: usize = 3;
const SKELETON_LINES_MAX: usize = 20;
const ANIMATION_DELAY_MS: usize = 150;
const SKELETON_LAST_LINE_WIDTH: &str = "width: 80%";
const EMPTY_STYLE: &str = "";
const LOADER_BASE_CLASS: &str = "met-loader";
const LOADER_DOTS_CLASS: &str = "met-loader-dots";
const LOADER_BARS_CLASS: &str = "met-loader-bars";
const LOADER_PULSE_CLASS: &str = "met-loader-pulse";
const LOADER_DOT_CLASS: &str = "met-loader-dot";
const LOADER_BAR_CLASS: &str = "met-loader-bar";
const PULSE_RING_CLASS: &str = "met-pulse-ring";
const SKELETON_BASE_CLASS: &str = "met-skeleton";
const SKELETON_AVATAR_CLASS: &str = "met-skeleton-avatar";
const SKELETON_CONTENT_CLASS: &str = "met-skeleton-content";
const SKELETON_LINE_CLASS: &str = "met-skeleton-line";
const CONTENT_LOADER_BASE_CLASS: &str = "met-content-loader";

/// Visual style of the loader animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoaderType {
    #[default]
    Dots,
    Bars,
    Pulse,
    Skeleton,
}

#[derive(Props, Clone, PartialEq)]
pub struct LoaderProps {
    #[props(default)]
    pub loader_type: LoaderType,
    /// Number of animated items (dots / bars).
    #[props(default = LOADER_COUNT_DEFAULT)]
    pub count: usize,
    #[props(default)]
    pub class: String,
    #[props(default = LOADER_DOT_CLASS.to_string())]
    pub dot_class: String,
    #[props(default = LOADER_BAR_CLASS.to_string())]
    pub bar_class: String,
    #[props(default = PULSE_RING_CLASS.to_string())]
    pub pulse_ring_class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn Loader(props: LoaderProps) -> Element {
    let count = bounded_loader_count(props.count);

    match props.loader_type {
        LoaderType::Dots => {
            let class = loader_classes(LOADER_DOTS_CLASS, &props.class);
            rsx! {
                div {
                    class: "{class}",
                    "data-testid": props.testid.unwrap_or_default(),
                    for i in 0..count {
                        span {
                            key: "dot-{i}",
                            class: "{props.dot_class}",
                            style: "animation-delay: {animation_delay_ms(i)}ms",
                        }
                    }
                }
            }
        }
        LoaderType::Bars => {
            let class = loader_classes(LOADER_BARS_CLASS, &props.class);
            rsx! {
                div {
                    class: "{class}",
                    "data-testid": props.testid.unwrap_or_default(),
                    for i in 0..count {
                        span {
                            key: "bar-{i}",
                            class: "{props.bar_class}",
                            style: "animation-delay: {animation_delay_ms(i)}ms",
                        }
                    }
                }
            }
        }
        LoaderType::Pulse => {
            let class = loader_classes(LOADER_PULSE_CLASS, &props.class);
            rsx! {
                div {
                    class: "{class}",
                    "data-testid": props.testid.unwrap_or_default(),
                    div { class: "{props.pulse_ring_class}" }
                    div { class: "{props.pulse_ring_class}" }
                    div { class: "{props.pulse_ring_class}" }
                }
            }
        }
        LoaderType::Skeleton => rsx! {
            SkeletonLoader { class: props.class, testid: props.testid }
        },
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct SkeletonLoaderProps {
    /// Number of placeholder lines.
    #[props(default = SKELETON_LINES_DEFAULT)]
    pub lines: usize,
    /// Show a circular avatar placeholder
    #[props(default = false)]
    pub show_avatar: bool,
    #[props(default)]
    pub class: String,
    #[props(default = SKELETON_AVATAR_CLASS.to_string())]
    pub avatar_class: String,
    #[props(default = SKELETON_CONTENT_CLASS.to_string())]
    pub content_class: String,
    #[props(default = SKELETON_LINE_CLASS.to_string())]
    pub line_class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn SkeletonLoader(props: SkeletonLoaderProps) -> Element {
    let lines = bounded_skeleton_lines(props.lines);
    let class = skeleton_classes(&props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            if props.show_avatar {
                div { class: "{props.avatar_class}" }
            }
            div { class: "{props.content_class}",
                for i in 0..lines {
                    div {
                        key: "skel-{i}",
                        class: "{props.line_class}",
                        style: skeleton_line_style(i, lines),
                    }
                }
            }
        }
    }
}

/// Wraps children and shows a loader while `loading` is true.
#[derive(Props, Clone, PartialEq)]
pub struct ContentLoaderProps {
    pub loading: bool,
    pub children: Element,
    /// Custom loader element; defaults to `Loader { Dots }`.
    #[props(default)]
    pub loader: Option<Element>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn ContentLoader(props: ContentLoaderProps) -> Element {
    let class = content_loader_classes(&props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            if props.loading {
                if let Some(custom) = &props.loader {
                    {custom.clone()}
                } else {
                    Loader {}
                }
            } else {
                {props.children}
            }
        }
    }
}

fn loader_classes(kind_class: &'static str, extra_class: &str) -> String {
    join_classes(&[LOADER_BASE_CLASS, kind_class, extra_class])
}

fn skeleton_classes(extra_class: &str) -> String {
    join_classes(&[SKELETON_BASE_CLASS, extra_class])
}

fn content_loader_classes(extra_class: &str) -> String {
    join_classes(&[CONTENT_LOADER_BASE_CLASS, extra_class])
}

fn bounded_loader_count(count: usize) -> usize {
    count.min(LOADER_COUNT_MAX)
}

fn bounded_skeleton_lines(lines: usize) -> usize {
    lines.min(SKELETON_LINES_MAX)
}

fn animation_delay_ms(index: usize) -> usize {
    index.saturating_mul(ANIMATION_DELAY_MS)
}

fn skeleton_line_style(index: usize, total_lines: usize) -> &'static str {
    if total_lines > 0 && index == total_lines.saturating_sub(1) {
        SKELETON_LAST_LINE_WIDTH
    } else {
        EMPTY_STYLE
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-loader";

    #[test]
    fn loader_classes_include_kind_and_extra_class() {
        let classes = loader_classes(LOADER_BARS_CLASS, EXTRA_CLASS);

        assert_eq!(classes, "met-loader met-loader-bars consumer-loader");
    }

    #[test]
    fn loader_classes_omit_empty_extra_class() {
        let classes = loader_classes(LOADER_DOTS_CLASS, "");

        assert_eq!(classes, "met-loader met-loader-dots");
    }

    #[test]
    fn loader_count_is_capped() {
        assert_eq!(bounded_loader_count(LOADER_COUNT_MAX + 1), LOADER_COUNT_MAX);
    }

    #[test]
    fn loader_count_allows_zero_for_empty_loader() {
        assert_eq!(bounded_loader_count(0), 0);
    }

    #[test]
    fn animation_delay_uses_index_step() {
        assert_eq!(animation_delay_ms(2), ANIMATION_DELAY_MS * 2);
    }

    #[test]
    fn skeleton_lines_are_capped() {
        assert_eq!(bounded_skeleton_lines(SKELETON_LINES_MAX + 1), SKELETON_LINES_MAX);
    }

    #[test]
    fn skeleton_line_style_marks_last_line_only() {
        assert_eq!(skeleton_line_style(1, 2), SKELETON_LAST_LINE_WIDTH);
        assert_eq!(skeleton_line_style(0, 2), EMPTY_STYLE);
    }

    #[test]
    fn skeleton_line_style_handles_empty_line_count() {
        assert_eq!(skeleton_line_style(0, 0), EMPTY_STYLE);
    }
}
