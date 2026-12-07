//! Renderer-neutral fold and posture layout projection.
//!
//! A caller supplies window size, an optional fold band, its orientation, the
//! reported posture, and whether it wants one or two pages. The projection
//! returns page rectangles, a hinge rectangle, and a tabletop content/controls
//! split. It never reads a platform API, keeps no state, and never intersects a
//! page with the hinge.
//!
//! # Example
//!
//! ```
//! use ratcore::posture_layout::{
//!     FoldFacts, Posture, PostureFacts, PosturePolicy, WindowSize, project,
//! };
//!
//! let facts = PostureFacts::new(
//!     WindowSize::new(1000.0, 800.0).unwrap(),
//!     Some(FoldFacts::tabletop(420.0, 430.0).unwrap()),
//!     Posture::HalfOpened,
//!     true,
//! );
//! let layout = project(facts, PosturePolicy::default()).unwrap();
//! assert!(layout.controls().is_some());
//! assert!(layout.pages().all(|page| page.bottom() <= 420.0));
//! ```

use std::fmt;

/// Default space reserved around a hinge.
pub const DEFAULT_GUTTER: f32 = 16.0;
/// Default narrowest pane that still allows a two-page projection.
pub const DEFAULT_MIN_PANE: f32 = 260.0;
/// Default widest readable pane before the page is centered.
pub const DEFAULT_MAX_PANE: f32 = 680.0;
/// Default narrowest tabletop window.
pub const DEFAULT_MIN_TABLETOP_WIDTH: f32 = 480.0;
/// Default shortest useful tabletop content half.
pub const DEFAULT_MIN_TABLETOP_CONTENT: f32 = 200.0;
/// Default shortest useful tabletop controls half.
pub const DEFAULT_MIN_TABLETOP_CONTROLS: f32 = 220.0;

/// Stable posture diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PostureDiagnosticCode {
    /// Window width or height is not finite and positive.
    WindowSizeInvalid,
    /// Fold bounds are not finite or are ordered backwards.
    FoldBoundsInvalid,
    /// Fold bounds do not lie strictly inside the window.
    FoldOutsideWindow,
    /// Policy values are not finite or are ordered backwards.
    PolicyInvalid,
}

impl PostureDiagnosticCode {
    /// Stable kebab-case diagnostic name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WindowSizeInvalid => "window-size-invalid",
            Self::FoldBoundsInvalid => "fold-bounds-invalid",
            Self::FoldOutsideWindow => "fold-outside-window",
            Self::PolicyInvalid => "policy-invalid",
        }
    }
}

/// Validated posture diagnostic with a stable code and message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostureError {
    code: PostureDiagnosticCode,
    message: &'static str,
}

impl PostureError {
    const fn new(code: PostureDiagnosticCode, message: &'static str) -> Self {
        Self { code, message }
    }

    /// Returns the stable diagnostic code.
    #[must_use]
    pub const fn code(self) -> PostureDiagnosticCode {
        self.code
    }

    /// Returns the stable diagnostic message.
    #[must_use]
    pub const fn message(self) -> &'static str {
        self.message
    }

    fn window_size_invalid() -> Self {
        Self::new(
            PostureDiagnosticCode::WindowSizeInvalid,
            "window width and height must be finite positive numbers",
        )
    }

    fn fold_bounds_invalid() -> Self {
        Self::new(
            PostureDiagnosticCode::FoldBoundsInvalid,
            "fold bounds must be finite and ordered",
        )
    }

    fn fold_outside_window() -> Self {
        Self::new(
            PostureDiagnosticCode::FoldOutsideWindow,
            "fold bounds must lie strictly inside the window",
        )
    }

    fn policy_invalid() -> Self {
        Self::new(
            PostureDiagnosticCode::PolicyInvalid,
            "posture policy values must be finite and ordered",
        )
    }
}

impl fmt::Display for PostureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for PostureError {}

/// Validated logical window size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSize {
    /// Logical width.
    pub width: f32,
    /// Logical height.
    pub height: f32,
}

impl WindowSize {
    /// Validates a positive, finite window size.
    ///
    /// # Errors
    ///
    /// Returns [`PostureDiagnosticCode::WindowSizeInvalid`] for non-finite or
    /// non-positive dimensions.
    pub fn new(width: f32, height: f32) -> Result<Self, PostureError> {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(PostureError::window_size_invalid());
        }
        Ok(Self { width, height })
    }
}

/// Axis a fold band crosses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldOrientation {
    /// A vertical hinge, described by left and right edges.
    Vertical,
    /// A horizontal hinge, described by top and bottom edges.
    Horizontal,
}

impl FoldOrientation {
    /// Returns the window extent along the fold axis.
    #[must_use]
    pub fn extent(self, window: WindowSize) -> f32 {
        match self {
            Self::Vertical => window.width,
            Self::Horizontal => window.height,
        }
    }
}

/// Reported device posture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Posture {
    /// Fully open; a reported fold is not a usable posture edge.
    Flat,
    /// A half-opened book or tent posture.
    HalfOpened,
}

/// A fold band along its orientation axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoldBounds {
    /// First edge along the orientation axis.
    pub start: f32,
    /// Second edge along the orientation axis.
    pub end: f32,
}

impl FoldBounds {
    /// Validates finite, ordered fold bounds.
    ///
    /// # Errors
    ///
    /// Returns [`PostureDiagnosticCode::FoldBoundsInvalid`] when bounds are
    /// non-finite or reversed.
    pub fn new(start: f32, end: f32) -> Result<Self, PostureError> {
        if !start.is_finite() || !end.is_finite() || start > end {
            return Err(PostureError::fold_bounds_invalid());
        }
        Ok(Self { start, end })
    }

    /// Returns the band thickness.
    #[must_use]
    pub fn thickness(self) -> f32 {
        self.end - self.start
    }
}

/// One reported fold with its orientation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoldFacts {
    /// Fold band.
    pub bounds: FoldBounds,
    /// Axis the band crosses.
    pub orientation: FoldOrientation,
}

impl FoldFacts {
    /// Builds a vertical fold from left and right edges.
    ///
    /// # Errors
    ///
    /// Returns the bounds diagnostic for non-finite or reversed edges.
    pub fn vertical(left: f32, right: f32) -> Result<Self, PostureError> {
        Ok(Self {
            bounds: FoldBounds::new(left, right)?,
            orientation: FoldOrientation::Vertical,
        })
    }

    /// Builds a horizontal fold from top and bottom edges.
    ///
    /// # Errors
    ///
    /// Returns the bounds diagnostic for non-finite or reversed edges.
    pub fn tabletop(top: f32, bottom: f32) -> Result<Self, PostureError> {
        Ok(Self {
            bounds: FoldBounds::new(top, bottom)?,
            orientation: FoldOrientation::Horizontal,
        })
    }
}

/// Facts supplied to one posture projection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PostureFacts {
    /// Logical window size.
    pub window: WindowSize,
    /// Reported fold, if any.
    pub fold: Option<FoldFacts>,
    /// Reported posture.
    pub posture: Posture,
    /// Whether the caller wants two pages when they fit.
    pub spread: bool,
}

impl PostureFacts {
    /// Builds unvalidated facts; [`project`] validates them together.
    #[must_use]
    pub const fn new(
        window: WindowSize,
        fold: Option<FoldFacts>,
        posture: Posture,
        spread: bool,
    ) -> Self {
        Self {
            window,
            fold,
            posture,
            spread,
        }
    }

    /// Builds facts for a fully open window without a fold.
    #[must_use]
    pub const fn flat(window: WindowSize, spread: bool) -> Self {
        Self {
            window,
            fold: None,
            posture: Posture::Flat,
            spread,
        }
    }
}

/// Tunable pane policy. Defaults match Folio's shipped reading geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PosturePolicy {
    /// Space reserved around a hinge.
    pub gutter: f32,
    /// Narrowest pane that still allows a spread with a hinge.
    pub min_pane: f32,
    /// Widest readable page before it is centered.
    pub max_pane: f32,
    /// Narrowest tabletop window.
    pub min_tabletop_width: f32,
    /// Shortest useful tabletop content half.
    pub min_tabletop_content: f32,
    /// Shortest useful tabletop controls half.
    pub min_tabletop_controls: f32,
}

impl Default for PosturePolicy {
    fn default() -> Self {
        Self {
            gutter: DEFAULT_GUTTER,
            min_pane: DEFAULT_MIN_PANE,
            max_pane: DEFAULT_MAX_PANE,
            min_tabletop_width: DEFAULT_MIN_TABLETOP_WIDTH,
            min_tabletop_content: DEFAULT_MIN_TABLETOP_CONTENT,
            min_tabletop_controls: DEFAULT_MIN_TABLETOP_CONTROLS,
        }
    }
}

impl PosturePolicy {
    fn validate(self) -> Result<Self, PostureError> {
        let finite = [
            self.gutter,
            self.min_pane,
            self.max_pane,
            self.min_tabletop_width,
            self.min_tabletop_content,
            self.min_tabletop_controls,
        ]
        .into_iter()
        .all(f32::is_finite);
        if !finite
            || self.gutter < 0.0
            || self.min_pane < 0.0
            || self.max_pane < self.min_pane
            || self.min_tabletop_width < 0.0
            || self.min_tabletop_content < 0.0
            || self.min_tabletop_controls < 0.0
        {
            return Err(PostureError::policy_invalid());
        }
        Ok(self)
    }
}

/// One projected rectangle in logical window coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaneRect {
    /// Left edge.
    pub left: f32,
    /// Top edge.
    pub top: f32,
    /// Width; never negative.
    pub width: f32,
    /// Height; never negative.
    pub height: f32,
}

impl PaneRect {
    /// Creates a rectangle.
    #[must_use]
    pub const fn new(left: f32, top: f32, width: f32, height: f32) -> Self {
        Self {
            left,
            top,
            width,
            height,
        }
    }

    /// Returns the right edge.
    #[must_use]
    pub fn right(self) -> f32 {
        self.left + self.width
    }

    /// Returns the bottom edge.
    #[must_use]
    pub fn bottom(self) -> f32 {
        self.top + self.height
    }

    /// Returns true when the two rectangles share interior area.
    #[must_use]
    pub fn intersects(self, other: Self) -> bool {
        self.left < other.right()
            && other.left < self.right()
            && self.top < other.bottom()
            && other.top < self.bottom()
    }

    /// Returns true when the point lies inside the half-open rectangle.
    #[must_use]
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.left && x < self.right() && y >= self.top && y < self.bottom()
    }
}

/// Role of one projected rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneRole {
    /// First reading page.
    Page,
    /// Facing reading page.
    FacingPage,
    /// Tabletop controls below the hinge.
    TabletopControls,
}

/// One named projected rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pane {
    /// Rectangle role.
    pub role: PaneRole,
    /// Rectangle geometry.
    pub rect: PaneRect,
}

/// Projection shape selected from the facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    /// One page.
    Single,
    /// Two facing pages.
    Spread,
    /// Two page panes above a horizontal hinge with controls below.
    Tabletop,
}

/// One deterministic posture projection.
#[derive(Debug, Clone, PartialEq)]
pub struct PostureLayout {
    /// Selected shape.
    pub mode: LayoutMode,
    /// Page and control panes in stable order.
    pub panes: Vec<Pane>,
    /// Hinge band, when a fold was applied.
    pub hinge: Option<PaneRect>,
    /// Region available to page content.
    pub content: PaneRect,
    /// Tabletop controls region below the hinge.
    pub controls: Option<PaneRect>,
}

impl PostureLayout {
    /// Returns every page pane in reading order.
    pub fn pages(&self) -> impl Iterator<Item = PaneRect> + '_ {
        self.panes
            .iter()
            .filter(|pane| matches!(pane.role, PaneRole::Page | PaneRole::FacingPage))
            .map(|pane| pane.rect)
    }

    /// Returns the first page pane.
    #[must_use]
    pub fn primary(&self) -> Option<PaneRect> {
        self.pane(PaneRole::Page)
    }

    /// Returns the facing page pane.
    #[must_use]
    pub fn facing(&self) -> Option<PaneRect> {
        self.pane(PaneRole::FacingPage)
    }

    /// Returns the pane with `role`, if it was projected.
    #[must_use]
    pub fn pane(&self, role: PaneRole) -> Option<PaneRect> {
        self.panes
            .iter()
            .find(|pane| pane.role == role)
            .map(|pane| pane.rect)
    }

    /// Returns true when a pane intersects the hinge band.
    #[must_use]
    pub fn intersects_hinge(&self, rect: PaneRect) -> bool {
        self.hinge.is_some_and(|hinge| rect.intersects(hinge))
    }
}

/// Projects page and control rectangles from window, fold, and posture facts.
///
/// # Errors
///
/// Returns a stable diagnostic for an invalid window, fold bounds, fold
/// placement outside the window, or an invalid pane policy.
pub fn project(facts: PostureFacts, policy: PosturePolicy) -> Result<PostureLayout, PostureError> {
    let policy = policy.validate()?;
    let window = facts.window;
    WindowSize::new(window.width, window.height)?;
    let window_rect = PaneRect::new(0.0, 0.0, window.width, window.height);
    let fold = match facts.fold {
        Some(fold) => {
            validate_fold(fold, window)?;
            Some(fold)
        }
        None => None,
    };
    if facts.posture == Posture::HalfOpened
        && let Some(fold) = fold
        && fold.orientation == FoldOrientation::Horizontal
        && tabletop_fits(window, fold.bounds, policy)
    {
        return Ok(tabletop_layout(window, fold.bounds, facts.spread, policy));
    }
    let vertical = fold.filter(|fold| {
        facts.posture == Posture::HalfOpened && fold.orientation == FoldOrientation::Vertical
    });
    if let Some(fold) = vertical {
        return Ok(vertical_layout(window, fold.bounds, facts.spread, policy));
    }
    let pages = free_pages(window.width, window.height, facts.spread, policy);
    Ok(PostureLayout {
        mode: mode_for(pages.len()),
        panes: pages,
        hinge: None,
        content: window_rect,
        controls: None,
    })
}

fn validate_fold(fold: FoldFacts, window: WindowSize) -> Result<(), PostureError> {
    FoldBounds::new(fold.bounds.start, fold.bounds.end)?;
    let extent = fold.orientation.extent(window);
    if fold.bounds.start <= 0.0 || fold.bounds.end >= extent {
        return Err(PostureError::fold_outside_window());
    }
    Ok(())
}

fn tabletop_fits(window: WindowSize, bounds: FoldBounds, policy: PosturePolicy) -> bool {
    window.width >= policy.min_tabletop_width
        && bounds.start >= policy.min_tabletop_content
        && window.height - bounds.end >= policy.min_tabletop_controls
}

fn mode_for(page_count: usize) -> LayoutMode {
    if page_count > 1 {
        LayoutMode::Spread
    } else {
        LayoutMode::Single
    }
}

fn tabletop_layout(
    window: WindowSize,
    bounds: FoldBounds,
    spread: bool,
    policy: PosturePolicy,
) -> PostureLayout {
    let content = PaneRect::new(0.0, 0.0, window.width, bounds.start);
    let controls = PaneRect::new(0.0, bounds.end, window.width, window.height - bounds.end);
    let mut panes = free_pages(window.width, bounds.start, spread, policy);
    panes.push(Pane {
        role: PaneRole::TabletopControls,
        rect: controls,
    });
    PostureLayout {
        mode: LayoutMode::Tabletop,
        panes,
        hinge: Some(PaneRect::new(
            0.0,
            bounds.start,
            window.width,
            bounds.thickness(),
        )),
        content,
        controls: Some(controls),
    }
}

fn vertical_layout(
    window: WindowSize,
    bounds: FoldBounds,
    spread: bool,
    policy: PosturePolicy,
) -> PostureLayout {
    let width = window.width;
    let inset = ((policy.gutter - bounds.thickness()) / 2.0).max(0.0);
    let gap_start = bounds.start - inset;
    let gap_end = bounds.end + inset;
    let hinge = PaneRect::new(gap_start, 0.0, gap_end - gap_start, window.height);
    let segment = gap_start.min(width - gap_end);
    if spread && segment >= policy.min_pane {
        let leaf = segment.min(policy.max_pane - policy.gutter / 2.0).max(0.0);
        let pages = vec![
            Pane {
                role: PaneRole::Page,
                rect: PaneRect::new(gap_start - leaf, 0.0, leaf, window.height),
            },
            Pane {
                role: PaneRole::FacingPage,
                rect: PaneRect::new(gap_end, 0.0, leaf, window.height),
            },
        ];
        return PostureLayout {
            mode: LayoutMode::Spread,
            panes: pages,
            hinge: Some(hinge),
            content: PaneRect::new(0.0, 0.0, width, window.height),
            controls: None,
        };
    }
    let (segment_start, segment_width) = if gap_start >= width - gap_end {
        (0.0, gap_start)
    } else {
        (gap_end, width - gap_end)
    };
    let leaf = segment_width.min(policy.max_pane).max(0.0);
    let page = PaneRect::new(
        segment_start + (segment_width - leaf) / 2.0,
        0.0,
        leaf,
        window.height,
    );
    PostureLayout {
        mode: LayoutMode::Single,
        panes: vec![Pane {
            role: PaneRole::Page,
            rect: page,
        }],
        hinge: Some(hinge),
        content: PaneRect::new(0.0, 0.0, width, window.height),
        controls: None,
    }
}

fn free_pages(width: f32, height: f32, spread: bool, policy: PosturePolicy) -> Vec<Pane> {
    let count = if spread { 2 } else { 1 };
    let gutter = if spread { policy.gutter } else { 0.0 };
    let total = width.min(policy.max_pane * count as f32);
    let leaf = (total - gutter).max(0.0) / count as f32;
    let left = (width - total) / 2.0;
    let mut pages = vec![Pane {
        role: PaneRole::Page,
        rect: PaneRect::new(left, 0.0, leaf, height),
    }];
    if spread {
        pages.push(Pane {
            role: PaneRole::FacingPage,
            rect: PaneRect::new(left + leaf + gutter, 0.0, leaf, height),
        });
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tabletop_facts(spread: bool) -> PostureFacts {
        PostureFacts::new(
            WindowSize::new(882.0, 850.0).expect("window"),
            Some(FoldFacts::tabletop(421.0, 429.0).expect("fold")),
            Posture::HalfOpened,
            spread,
        )
    }

    #[test]
    fn tabletop_content_stays_above_the_hinge_and_controls_below() {
        let layout = project(tabletop_facts(true), PosturePolicy::default()).expect("layout");
        assert_eq!(layout.mode, LayoutMode::Tabletop);
        let hinge = layout.hinge.expect("hinge");
        assert_eq!(hinge.top, 421.0);
        assert_eq!(hinge.height, 8.0);
        let controls = layout.controls.expect("controls");
        assert_eq!(controls.top, 429.0);
        assert_eq!(controls.height, 421.0);
        assert_eq!(layout.content.height, 421.0);
        for page in layout.pages() {
            assert!(
                page.bottom() <= hinge.top,
                "page crossed the hinge: {page:?}"
            );
            assert!(!page.intersects(hinge), "page intersected the hinge");
        }
        assert!(!controls.intersects(hinge));
        assert_eq!(layout.pages().count(), 2);
    }

    #[test]
    fn tabletop_falls_back_when_a_half_cannot_hold_useful_content() {
        let facts = PostureFacts::new(
            WindowSize::new(882.0, 610.0).expect("window"),
            Some(FoldFacts::tabletop(421.0, 429.0).expect("fold")),
            Posture::HalfOpened,
            true,
        );
        let layout = project(facts, PosturePolicy::default()).expect("fallback");
        assert_eq!(layout.mode, LayoutMode::Spread);
        assert!(layout.hinge.is_none());
        assert!(layout.controls.is_none());
    }

    #[test]
    fn vertical_spread_keeps_both_leaves_clear_of_the_hinge() {
        let facts = PostureFacts::new(
            WindowSize::new(1050.0, 850.0).expect("window"),
            Some(FoldFacts::vertical(610.0, 654.0).expect("fold")),
            Posture::HalfOpened,
            true,
        );
        let layout = project(facts, PosturePolicy::default()).expect("layout");
        assert_eq!(layout.mode, LayoutMode::Spread);
        let hinge = layout.hinge.expect("hinge");
        let pages: Vec<_> = layout.pages().collect();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].right(), hinge.left);
        assert_eq!(pages[1].left, hinge.right());
        assert_eq!(pages[0].width, pages[1].width);
        assert!(!pages[0].intersects(hinge));
        assert!(!pages[1].intersects(hinge));
    }

    #[test]
    fn a_narrow_vertical_hinge_selects_the_larger_single_pane() {
        let facts = PostureFacts::new(
            WindowSize::new(590.0, 850.0).expect("window"),
            Some(FoldFacts::vertical(365.0, 395.0).expect("fold")),
            Posture::HalfOpened,
            true,
        );
        let layout = project(facts, PosturePolicy::default()).expect("layout");
        assert_eq!(layout.mode, LayoutMode::Single);
        let page = layout.primary().expect("page");
        assert_eq!((page.left, page.width), (0.0, 365.0));
        assert!(!page.intersects(layout.hinge.expect("hinge")));
    }

    #[test]
    fn out_of_window_fold_is_rejected_with_a_stable_diagnostic() {
        let facts = PostureFacts::new(
            WindowSize::new(400.0, 800.0).expect("window"),
            Some(FoldFacts::vertical(380.0, 450.0).expect("fold")),
            Posture::HalfOpened,
            true,
        );
        let error = project(facts, PosturePolicy::default()).expect_err("outside fold");
        assert_eq!(error.code(), PostureDiagnosticCode::FoldOutsideWindow);
        assert_eq!(
            error.message(),
            "fold bounds must lie strictly inside the window"
        );
        assert_eq!(
            error.to_string(),
            "fold-outside-window: fold bounds must lie strictly inside the window"
        );
    }

    #[test]
    fn invalid_window_and_reversed_fold_have_distinct_codes() {
        assert_eq!(
            WindowSize::new(0.0, 10.0).expect_err("window").code(),
            PostureDiagnosticCode::WindowSizeInvalid
        );
        assert_eq!(
            FoldBounds::new(20.0, 10.0).expect_err("reversed").code(),
            PostureDiagnosticCode::FoldBoundsInvalid
        );
    }

    #[test]
    fn flat_posture_ignores_a_reported_fold() {
        let facts = PostureFacts::new(
            WindowSize::new(900.0, 800.0).expect("window"),
            Some(FoldFacts::tabletop(400.0, 410.0).expect("fold")),
            Posture::Flat,
            true,
        );
        let layout = project(facts, PosturePolicy::default()).expect("layout");
        assert_eq!(layout.mode, LayoutMode::Spread);
        assert!(layout.hinge.is_none());
        assert!(layout.pages().all(|page| page.height == 800.0));
    }

    #[test]
    fn identical_facts_project_identically() {
        let first = project(tabletop_facts(true), PosturePolicy::default()).expect("first");
        let second = project(tabletop_facts(true), PosturePolicy::default()).expect("second");
        assert_eq!(first, second);
        assert_eq!(first.panes.len(), 3);
    }

    #[test]
    fn default_tabletop_fixture_matches_the_shared_showcase_expectation() {
        let layout = project(tabletop_facts(true), PosturePolicy::default()).expect("layout");
        let pages: Vec<_> = layout.pages().collect();
        assert_eq!(pages[0], PaneRect::new(0.0, 0.0, 433.0, 421.0));
        assert_eq!(pages[1].left, 449.0);
        assert_eq!(pages[1].width, 433.0);
        assert_eq!(
            layout.controls,
            Some(PaneRect::new(0.0, 429.0, 882.0, 421.0))
        );
    }
}
