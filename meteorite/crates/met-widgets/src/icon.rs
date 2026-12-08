use dioxus::prelude::*;
use met_core::Size;

const ICON_BASE_CLASS: &str = "met-icon";
const ICON_SVG_CLASS: &str = "met-icon-svg";
const ICON_EMOJI_CLASS: &str = "met-icon-emoji";
const ICON_DEFAULT_COLOR: &str = "currentColor";
const ICON_VIEW_BOX: &str = "0 0 24 24";
const ICON_FILL_NONE: &str = "none";
const ICON_STROKE_WIDTH: &str = "2";
const ICON_STROKE_CAP: &str = "round";
const ICON_STROKE_JOIN: &str = "round";
const INCOMPLETE_SVG_DIAGNOSTIC: &str = "incomplete-svg-content";
const ICON_XS_PX: u32 = 12;
const ICON_SM_PX: u32 = 16;
const ICON_MD_PX: u32 = 24;
const ICON_LG_PX: u32 = 32;
const ICON_XL_PX: u32 = 48;

/// One reviewed SVG shape supplied by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SvgShapeKind {
    Path,
    Circle,
    Line,
    Polyline,
    Polygon,
    Rect,
}

/// A reviewed SVG shape. Only declared attributes are emitted; the component
/// does not parse markup or substitute another icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvgShape {
    pub kind: SvgShapeKind,
    pub d: Option<String>,
    pub cx: Option<String>,
    pub cy: Option<String>,
    pub r: Option<String>,
    pub x: Option<String>,
    pub y: Option<String>,
    pub x2: Option<String>,
    pub y2: Option<String>,
    pub width: Option<String>,
    pub height: Option<String>,
    pub points: Option<String>,
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<String>,
}

impl SvgShape {
    pub fn path(d: impl Into<String>) -> Self {
        Self::new(SvgShapeKind::Path).with_d(d)
    }

    pub fn circle(cx: impl Into<String>, cy: impl Into<String>, r: impl Into<String>) -> Self {
        Self::new(SvgShapeKind::Circle)
            .with_cx(cx)
            .with_cy(cy)
            .with_r(r)
    }

    pub fn line(x1: impl Into<String>, y1: impl Into<String>, x2: impl Into<String>, y2: impl Into<String>) -> Self {
        Self::new(SvgShapeKind::Line)
            .with_x(x1)
            .with_y(y1)
            .with_x2(x2)
            .with_y2(y2)
    }

    pub fn polygon(points: impl Into<String>) -> Self {
        Self::new(SvgShapeKind::Polygon).with_points(points)
    }

    pub fn polyline(points: impl Into<String>) -> Self {
        Self::new(SvgShapeKind::Polyline).with_points(points)
    }

    pub fn rect(x: impl Into<String>, y: impl Into<String>, width: impl Into<String>, height: impl Into<String>) -> Self {
        Self::new(SvgShapeKind::Rect)
            .with_x(x)
            .with_y(y)
            .with_width(width)
            .with_height(height)
    }

    fn new(kind: SvgShapeKind) -> Self {
        Self {
            kind,
            d: None,
            cx: None,
            cy: None,
            r: None,
            x: None,
            y: None,
            x2: None,
            y2: None,
            width: None,
            height: None,
            points: None,
            fill: None,
            stroke: None,
            stroke_width: None,
        }
    }

    fn with_d(mut self, d: impl Into<String>) -> Self { self.d = Some(d.into()); self }
    fn with_cx(mut self, value: impl Into<String>) -> Self { self.cx = Some(value.into()); self }
    fn with_cy(mut self, value: impl Into<String>) -> Self { self.cy = Some(value.into()); self }
    fn with_r(mut self, value: impl Into<String>) -> Self { self.r = Some(value.into()); self }
    fn with_x(mut self, value: impl Into<String>) -> Self { self.x = Some(value.into()); self }
    fn with_y(mut self, value: impl Into<String>) -> Self { self.y = Some(value.into()); self }
    fn with_x2(mut self, value: impl Into<String>) -> Self { self.x2 = Some(value.into()); self }
    fn with_y2(mut self, value: impl Into<String>) -> Self { self.y2 = Some(value.into()); self }
    fn with_width(mut self, value: impl Into<String>) -> Self { self.width = Some(value.into()); self }
    fn with_height(mut self, value: impl Into<String>) -> Self { self.height = Some(value.into()); self }
    fn with_points(mut self, value: impl Into<String>) -> Self { self.points = Some(value.into()); self }

    pub fn with_fill(mut self, value: impl Into<String>) -> Self { self.fill = Some(value.into()); self }
    pub fn with_stroke(mut self, value: impl Into<String>) -> Self { self.stroke = Some(value.into()); self }
    pub fn with_stroke_width(mut self, value: impl Into<String>) -> Self {
        self.stroke_width = Some(value.into());
        self
    }
}

/// Reviewed multi-shape SVG content. `content` wins over `svg_path` and the
/// named icon; incomplete content (empty viewBox or no shapes) is diagnosed
/// and falls back to the named icon rather than rendering a partial mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvgContent {
    pub view_box: String,
    pub shapes: Vec<SvgShape>,
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<String>,
}

impl SvgContent {
    pub fn new(view_box: impl Into<String>, shapes: Vec<SvgShape>) -> Self {
        Self {
            view_box: view_box.into(),
            shapes,
            fill: None,
            stroke: None,
            stroke_width: None,
        }
    }

    pub fn with_fill(mut self, value: impl Into<String>) -> Self {
        self.fill = Some(value.into());
        self
    }

    pub fn with_stroke(mut self, value: impl Into<String>) -> Self {
        self.stroke = Some(value.into());
        self
    }

    pub fn with_stroke_width(mut self, value: impl Into<String>) -> Self {
        self.stroke_width = Some(value.into());
        self
    }

    /// Whether all required reviewed content is present.
    pub fn is_complete(&self) -> bool {
        !self.view_box.trim().is_empty() && !self.shapes.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IconSource {
    Content,
    Emoji,
    CustomPath,
    Named,
}

fn icon_source(
    content: Option<&SvgContent>,
    emoji_fallback: bool,
    svg_path: Option<&str>,
) -> IconSource {
    match content {
        Some(content) if content.is_complete() => IconSource::Content,
        Some(_) | None if emoji_fallback => IconSource::Emoji,
        Some(_) if svg_path.is_some() => IconSource::CustomPath,
        Some(_) => IconSource::Named,
        None if svg_path.is_some() => IconSource::CustomPath,
        None => IconSource::Named,
    }
}
/// Icon names with SVG paths (Feather-style 24×24 viewBox).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconName {
    // Actions
    Add,
    Remove,
    Edit,
    Delete,
    Save,
    Cancel,
    Check,
    Close,
    Refresh,
    Search,
    Filter,
    Sort,

    // Navigation
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    ChevronUp,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    Menu,
    Home,

    // Status
    Info,
    Warning,
    Error,
    Success,

    // UI
    Settings,
    Eye,
    EyeOff,
    Copy,
    Download,
    Upload,

    // Common
    Play,
    Pause,
    Stop,
}

impl IconName {
    /// SVG path data for the icon.
    pub fn svg_path(&self) -> &'static str {
        match self {
            Self::Add => "M12 5v14 M5 12h14",
            Self::Remove => "M5 12h14",
            Self::Edit => {
                "M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7 M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"
            }
            Self::Delete => {
                "M3 6h18 M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2 M10 11v6 M14 11v6"
            }
            Self::Save => "M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z M17 21v-8H7v8 M7 3v5h8",
            Self::Cancel | Self::Close => "M18 6L6 18 M6 6l12 12",
            Self::Check => "M20 6L9 17l-5-5",
            Self::Refresh => {
                "M23 4v6h-6 M1 20v-6h6 M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"
            }
            Self::Search => "M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16z M21 21l-4.35-4.35",
            Self::Filter => "M22 3H2l8 9.46V19l4 2v-8.54L22 3z",
            Self::Sort => "M11 5h10 M11 12h7 M11 19h4 M3 5l4 4 4-4",
            Self::ArrowUp => "M12 19V5 M5 12l7-7 7 7",
            Self::ArrowDown => "M12 5v14 M19 12l-7 7-7-7",
            Self::ArrowLeft => "M19 12H5 M12 19l-7-7 7-7",
            Self::ArrowRight => "M5 12h14 M12 5l7 7-7 7",
            Self::ChevronUp => "M18 15l-6-6-6 6",
            Self::ChevronDown => "M6 9l6 6 6-6",
            Self::ChevronLeft => "M15 18l-6-6 6-6",
            Self::ChevronRight => "M9 18l6-6-6-6",
            Self::Menu => "M3 12h18 M3 6h18 M3 18h18",
            Self::Home => "M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z M9 22V12h6v10",
            Self::Info => "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z M12 16v-4 M12 8h.01",
            Self::Warning => {
                "M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z M12 9v4 M12 17h.01"
            }
            Self::Error => "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z M15 9l-6 6 M9 9l6 6",
            Self::Success => "M22 11.08V12a10 10 0 1 1-5.93-9.14 M22 4L12 14.01l-3-3",
            Self::Settings => {
                "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"
            }
            Self::Eye => "M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
            Self::EyeOff => {
                "M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24 M1 1l22 22"
            }
            Self::Copy => {
                "M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2 M9 14h6 M9 18h6 M9 10h6"
            }
            Self::Download => "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4 M7 10l5 5 5-5 M12 15V3",
            Self::Upload => "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4 M17 8l-5-5-5 5 M12 3v12",
            Self::Play => "M5 3l14 9-14 9V3z",
            Self::Pause => "M6 4h4v16H6zM14 4h4v16h-4z",
            Self::Stop => "M4 4h16v16H4z",
        }
    }

    /// Emoji fallback for the icon.
    pub fn emoji(&self) -> &'static str {
        match self {
            Self::Add => "➕",
            Self::Remove => "➖",
            Self::Edit => "✏️",
            Self::Delete => "🗑️",
            Self::Save => "💾",
            Self::Cancel | Self::Error => "❌",
            Self::Check | Self::Success => "✅",
            Self::Close => "✖️",
            Self::Refresh => "🔄",
            Self::Search => "🔍",
            Self::Filter => "🔽",
            Self::Sort => "↕️",
            Self::ArrowUp | Self::Upload => "⬆️",
            Self::ArrowDown | Self::Download => "⬇️",
            Self::ArrowLeft => "⬅️",
            Self::ArrowRight => "➡️",
            Self::ChevronUp => "︿",
            Self::ChevronDown => "﹀",
            Self::ChevronLeft => "‹",
            Self::ChevronRight => "›",
            Self::Menu => "☰",
            Self::Home => "🏠",
            Self::Info => "ℹ️",
            Self::Warning => "⚠️",
            Self::Settings => "⚙️",
            Self::Eye => "👁️",
            Self::EyeOff => "🚫",
            Self::Copy => "📋",
            Self::Play => "▶️",
            Self::Pause => "⏸️",
            Self::Stop => "⏹️",
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct IconProps {
    pub icon: IconName,
    #[props(default)]
    pub size: Size,
    /// CSS color value; defaults to `currentColor`.
    #[props(default = ICON_DEFAULT_COLOR.to_string())]
    pub color: String,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default = false)]
    pub emoji_fallback: bool,
    #[props(default)]
    pub svg_path: Option<&'static str>,
    #[props(default)]
    pub emoji: Option<&'static str>,
    /// Reviewed multi-shape content. When complete it takes precedence over
    /// `svg_path`, the named icon and `emoji_fallback`.
    #[props(default)]
    pub content: Option<SvgContent>,
    /// Accessible name. Supplying a label makes the icon a labelled image.
    #[props(default)]
    pub label: Option<String>,
    /// Exclude the icon from accessible naming when it is decorative. A
    /// supplied `label` wins over this flag.
    #[props(default)]
    pub decorative: bool,
}

#[component]
pub fn Icon(props: IconProps) -> Element {
    let px = icon_px(props.size);
    let source = icon_source(props.content.as_ref(), props.emoji_fallback, props.svg_path);

    if source == IconSource::Emoji {
        let emoji = resolved_emoji(props.icon, props.emoji);
        let class = icon_classes(true, &props.class);
        let (aria_hidden, role, aria_label) = icon_accessibility(&props.label, props.decorative);
        let diagnostic = incomplete_content_diagnostic(props.content.as_ref());

        rsx! {
            span {
                class: "{class}",
                "data-testid": props.testid.unwrap_or_default(),
                "data-icon-source": "emoji",
                "data-icon-diagnostic": diagnostic,
                style: "font-size: {px}px;",
                "aria-hidden": aria_hidden,
                role: role,
                "aria-label": aria_label,
                {emoji}
            }
        }
    } else if source == IconSource::Content {
        let content = props.content.expect("content source requires content");
        let class = icon_classes(false, &props.class);
        let (aria_hidden, role, aria_label) = icon_accessibility(&props.label, props.decorative);
        let fill = content.fill.clone().unwrap_or_else(|| ICON_FILL_NONE.to_string());
        let stroke = content.stroke.clone().unwrap_or_else(|| props.color.clone());
        let stroke_width = content.stroke_width.clone().unwrap_or_else(|| ICON_STROKE_WIDTH.to_string());

        rsx! {
            svg {
                class: "{class}",
                "data-testid": props.testid.unwrap_or_default(),
                "data-icon-source": "content",
                width: "{px}",
                height: "{px}",
                view_box: "{content.view_box}",
                fill: "{fill}",
                stroke: "{stroke}",
                stroke_width: "{stroke_width}",
                stroke_linecap: ICON_STROKE_CAP,
                stroke_linejoin: ICON_STROKE_JOIN,
                "aria-hidden": aria_hidden,
                role: role,
                "aria-label": aria_label,
                for shape in content.shapes.iter() {
                    {render_shape(shape)}
                }
            }
        }
    } else {
        let path = resolved_svg_path(props.icon, props.svg_path);
        let class = icon_classes(false, &props.class);
        let (aria_hidden, role, aria_label) = icon_accessibility(&props.label, props.decorative);
        let diagnostic = incomplete_content_diagnostic(props.content.as_ref());

        rsx! {
            svg {
                class: "{class}",
                "data-testid": props.testid.unwrap_or_default(),
                "data-icon-source": if source == IconSource::CustomPath { "custom-path" } else { "named" },
                "data-icon-diagnostic": diagnostic,
                width: "{px}",
                height: "{px}",
                view_box: ICON_VIEW_BOX,
                fill: ICON_FILL_NONE,
                stroke: "{props.color}",
                stroke_width: ICON_STROKE_WIDTH,
                stroke_linecap: ICON_STROKE_CAP,
                stroke_linejoin: ICON_STROKE_JOIN,
                "aria-hidden": aria_hidden,
                role: role,
                "aria-label": aria_label,
                path { d: "{path}" }
            }
        }
    }
}

fn render_shape(shape: &SvgShape) -> Element {
    match shape.kind {
        SvgShapeKind::Path => rsx! {
            path {
                d: shape.d.clone().unwrap_or_default(),
                fill: shape.fill.clone(),
                stroke: shape.stroke.clone(),
                stroke_width: shape.stroke_width.clone(),
            }
        },
        SvgShapeKind::Circle => rsx! {
            circle {
                cx: shape.cx.clone().unwrap_or_default(),
                cy: shape.cy.clone().unwrap_or_default(),
                r: shape.r.clone().unwrap_or_default(),
                fill: shape.fill.clone(),
                stroke: shape.stroke.clone(),
                stroke_width: shape.stroke_width.clone(),
            }
        },
        SvgShapeKind::Line => rsx! {
            line {
                x1: shape.x.clone().unwrap_or_default(),
                y1: shape.y.clone().unwrap_or_default(),
                x2: shape.x2.clone().unwrap_or_default(),
                y2: shape.y2.clone().unwrap_or_default(),
                stroke: shape.stroke.clone(),
                stroke_width: shape.stroke_width.clone(),
            }
        },
        SvgShapeKind::Polyline => rsx! {
            polyline {
                points: shape.points.clone().unwrap_or_default(),
                fill: shape.fill.clone().unwrap_or_else(|| ICON_FILL_NONE.to_string()),
                stroke: shape.stroke.clone(),
                stroke_width: shape.stroke_width.clone(),
            }
        },
        SvgShapeKind::Polygon => rsx! {
            polygon {
                points: shape.points.clone().unwrap_or_default(),
                fill: shape.fill.clone(),
                stroke: shape.stroke.clone(),
                stroke_width: shape.stroke_width.clone(),
            }
        },
        SvgShapeKind::Rect => rsx! {
            rect {
                x: shape.x.clone().unwrap_or_default(),
                y: shape.y.clone().unwrap_or_default(),
                width: shape.width.clone().unwrap_or_default(),
                height: shape.height.clone().unwrap_or_default(),
                fill: shape.fill.clone(),
                stroke: shape.stroke.clone(),
                stroke_width: shape.stroke_width.clone(),
            }
        },
    }
}

fn icon_accessibility(label: &Option<String>, decorative: bool) -> (Option<&'static str>, Option<&'static str>, Option<String>) {
    match label {
        Some(label) if !label.trim().is_empty() => (None, Some("img"), Some(label.clone())),
        Some(_) => (Some("true"), None, None),
        None if decorative => (Some("true"), None, None),
        None => (None, None, None),
    }
}

fn incomplete_content_diagnostic(content: Option<&SvgContent>) -> &'static str {
    match content {
        Some(content) if !content.is_complete() => INCOMPLETE_SVG_DIAGNOSTIC,
        Some(_) | None => "",
    }
}

fn icon_px(size: Size) -> u32 {
    match size {
        Size::Xs => ICON_XS_PX,
        Size::Sm => ICON_SM_PX,
        Size::Md => ICON_MD_PX,
        Size::Lg => ICON_LG_PX,
        Size::Xl => ICON_XL_PX,
    }
}

fn icon_classes(emoji_fallback: bool, extra_class: &str) -> String {
    let mode_class = if emoji_fallback {
        ICON_EMOJI_CLASS
    } else {
        ICON_SVG_CLASS
    };

    join_classes(&[ICON_BASE_CLASS, mode_class, extra_class])
}

fn resolved_svg_path(icon: IconName, custom_path: Option<&'static str>) -> &'static str {
    custom_path.unwrap_or_else(|| icon.svg_path())
}

fn resolved_emoji(icon: IconName, custom_emoji: Option<&'static str>) -> &'static str {
    custom_emoji.unwrap_or_else(|| icon.emoji())
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-icon";
    const CUSTOM_PATH: &str = "M1 1h2";
    const CUSTOM_EMOJI: &str = "★";

    #[test]
    fn icon_classes_include_svg_mode_and_extra_class() {
        let classes = icon_classes(false, EXTRA_CLASS);

        assert_eq!(classes, "met-icon met-icon-svg consumer-icon");
    }

    #[test]
    fn icon_classes_include_emoji_mode_and_omit_empty_extra_class() {
        let classes = icon_classes(true, "");

        assert_eq!(classes, "met-icon met-icon-emoji");
    }

    #[test]
    fn icon_px_maps_medium_size() {
        assert_eq!(icon_px(Size::Md), ICON_MD_PX);
    }

    #[test]
    fn custom_svg_path_overrides_named_icon_path() {
        assert_eq!(resolved_svg_path(IconName::Info, Some(CUSTOM_PATH)), CUSTOM_PATH);
    }

    #[test]
    fn named_icon_path_used_without_custom_path() {
        assert_eq!(resolved_svg_path(IconName::Info, None), IconName::Info.svg_path());
    }

    #[test]
    fn custom_emoji_overrides_named_icon_emoji() {
        assert_eq!(resolved_emoji(IconName::Info, Some(CUSTOM_EMOJI)), CUSTOM_EMOJI);
    }

    #[test]
    fn named_icon_emoji_used_without_custom_emoji() {
        assert_eq!(resolved_emoji(IconName::Info, None), IconName::Info.emoji());
    }

    fn reviewed_content() -> SvgContent {
        SvgContent::new(
            "0 0 24 24",
            vec![
                SvgShape::path("M4 4h16v16H4z"),
                SvgShape::circle("12", "12", "3"),
            ],
        )
        .with_stroke("currentColor")
    }

    #[test]
    fn complete_content_wins_over_emoji_and_paths() {
        let content = reviewed_content();

        assert_eq!(
            icon_source(Some(&content), true, Some(CUSTOM_PATH)),
            IconSource::Content
        );
        assert_eq!(content.shapes.len(), 2);
    }

    #[test]
    fn incomplete_content_falls_back_to_the_named_icon() {
        let incomplete = SvgContent::new("", vec![]);

        assert_eq!(icon_source(Some(&incomplete), false, None), IconSource::Named);
        assert_eq!(
            icon_source(Some(&incomplete), false, Some(CUSTOM_PATH)),
            IconSource::CustomPath
        );
        assert!(!incomplete.is_complete());
    }

    #[test]
    fn incomplete_content_is_diagnosed_in_every_fallback_source() {
        let incomplete = SvgContent::new("", vec![]);
        let complete = reviewed_content();

        assert_eq!(
            incomplete_content_diagnostic(Some(&incomplete)),
            INCOMPLETE_SVG_DIAGNOSTIC
        );
        assert_eq!(incomplete_content_diagnostic(Some(&complete)), "");
        assert_eq!(incomplete_content_diagnostic(None), "");
        assert_eq!(
            icon_source(Some(&incomplete), true, None),
            IconSource::Emoji
        );
    }

    #[test]
    fn explicit_label_becomes_an_accessible_image() {
        let (hidden, role, label) = icon_accessibility(&Some("Run status".into()), true);

        assert_eq!(hidden, None);
        assert_eq!(role, Some("img"));
        assert_eq!(label.as_deref(), Some("Run status"));
    }

    #[test]
    fn decorative_icon_is_hidden_from_accessible_naming() {
        let (hidden, role, label) = icon_accessibility(&None, true);

        assert_eq!(hidden, Some("true"));
        assert_eq!(role, None);
        assert_eq!(label, None);
    }

    #[test]
    fn unlabelled_legacy_icon_keeps_no_aria_attributes() {
        let (hidden, role, label) = icon_accessibility(&None, false);

        assert_eq!(hidden, None);
        assert_eq!(role, None);
        assert_eq!(label, None);
    }
}
