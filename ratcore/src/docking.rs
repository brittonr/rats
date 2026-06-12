//! Renderer-neutral docking and panel layout core.
//!
//! The core stores panel trees, tabs, splits, floating panels, focus, geometry
//! constraints, versioned snapshots, and renderer-neutral docking intents.
//! Renderers own hit-testing and visuals; they submit intents and consume the
//! resulting logical layout and panel regions.
//!
//! # Example
//!
//! ```
//! use ratcore::docking::{
//!     DockAxis, DockIntent, DockLayout, DockOperation, DockRect, DockRenderer,
//!     SplitRatio, apply_intent,
//! };
//!
//! const SIDEBAR_RATIO_NUMERATOR: u16 = 1;
//! const SIDEBAR_RATIO_DENOMINATOR: u16 = 3;
//! const VIEWPORT_WIDTH: u16 = 120;
//! const VIEWPORT_HEIGHT: u16 = 40;
//!
//! let layout = DockLayout::new("editor");
//! let layout = apply_intent(
//!     layout,
//!     DockIntent::new(
//!         DockRenderer::Tui,
//!         DockOperation::SplitFocused {
//!             panel: "sidebar".to_string(),
//!             axis: DockAxis::Horizontal,
//!             ratio: SplitRatio::new(SIDEBAR_RATIO_NUMERATOR, SIDEBAR_RATIO_DENOMINATOR).unwrap(),
//!         },
//!     ),
//! ).unwrap();
//! let regions = layout.project_regions(DockRect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT));
//! assert!(regions.contains_key("editor"));
//! assert!(regions.contains_key("sidebar"));
//! ```

const CURRENT_LAYOUT_VERSION: u16 = 1;
const DEFAULT_FLOAT_X: u16 = 0;
const DEFAULT_FLOAT_Y: u16 = 0;
const DEFAULT_FLOAT_WIDTH: u16 = 40;
const DEFAULT_FLOAT_HEIGHT: u16 = 12;
const DEFAULT_MIN_WIDTH: u16 = 1;
const DEFAULT_MIN_HEIGHT: u16 = 1;

/// Stable panel identifier.
pub type PanelId = String;

/// Split axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockAxis {
    /// Horizontal split creates left/right children.
    Horizontal,
    /// Vertical split creates top/bottom children.
    Vertical,
}

/// Integer split ratio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitRatio {
    /// First-child numerator.
    pub numerator: u16,
    /// Ratio denominator.
    pub denominator: u16,
}

impl SplitRatio {
    /// Creates a validated split ratio.
    ///
    /// # Errors
    ///
    /// Returns [`DockingError::InvalidRatio`] when denominator is zero or the
    /// numerator would collapse either side of the split.
    pub fn new(numerator: u16, denominator: u16) -> Result<Self, DockingError> {
        if denominator == 0 || numerator == 0 || numerator >= denominator {
            return Err(DockingError::InvalidRatio);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    fn first_len(self, total: u16) -> u16 {
        let numerator = u32::from(self.numerator);
        let denominator = u32::from(self.denominator);
        let total_len = u32::from(total);
        let scaled_len = total_len.saturating_mul(numerator);
        let Some(first_len) = scaled_len.checked_div(denominator) else {
            return 0;
        };
        let capped_len = first_len.min(total_len);
        let Ok(value) = u16::try_from(capped_len) else {
            return total;
        };
        value
    }
}

/// Minimum geometry constraints for a panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelConstraints {
    /// Minimum width.
    pub min_width: u16,
    /// Minimum height.
    pub min_height: u16,
}

impl PanelConstraints {
    /// Creates constraints.
    #[must_use]
    pub fn new(min_width: u16, min_height: u16) -> Self {
        Self {
            min_width,
            min_height,
        }
    }
}

impl Default for PanelConstraints {
    fn default() -> Self {
        Self::new(DEFAULT_MIN_WIDTH, DEFAULT_MIN_HEIGHT)
    }
}

/// Logical rectangle for panel region projections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockRect {
    /// Left coordinate.
    pub x: u16,
    /// Top coordinate.
    pub y: u16,
    /// Width.
    pub width: u16,
    /// Height.
    pub height: u16,
}

impl DockRect {
    /// Creates a rectangle.
    #[must_use]
    pub fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Docking tree node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockNode {
    /// Single panel leaf.
    Leaf(PanelId),
    /// Split with two child nodes.
    Split {
        /// Split axis.
        axis: DockAxis,
        /// First-child ratio.
        ratio: SplitRatio,
        /// First child.
        first: Box<DockNode>,
        /// Second child.
        second: Box<DockNode>,
    },
    /// Tab group.
    Tabs {
        /// Panels in tab order.
        panels: Vec<PanelId>,
        /// Active panel ID.
        active: PanelId,
    },
}

impl DockNode {
    /// Creates a leaf node.
    #[must_use]
    pub fn leaf(panel: impl Into<PanelId>) -> Self {
        Self::Leaf(panel.into())
    }

    fn contains_panel(&self, panel: &str) -> bool {
        match self {
            Self::Leaf(id) => id == panel,
            Self::Split { first, second, .. } => {
                first.contains_panel(panel) || second.contains_panel(panel)
            }
            Self::Tabs { panels, .. } => panels.iter().any(|id| id == panel),
        }
    }

    fn collect_panels(&self, panels: &mut impl Extend<PanelId>) {
        match self {
            Self::Leaf(id) => panels.extend(std::iter::once(id.clone())),
            Self::Split { first, second, .. } => {
                first.collect_panels(panels);
                second.collect_panels(panels);
            }
            Self::Tabs {
                panels: tab_panels, ..
            } => panels.extend(tab_panels.iter().cloned()),
        }
    }

    fn replace_panel(&mut self, target: &str, replacement: DockNode) -> bool {
        match self {
            Self::Leaf(id) if id == target => {
                *self = replacement;
                true
            }
            Self::Leaf(_) | Self::Tabs { .. } => false,
            Self::Split { first, second, .. } => {
                first.replace_panel(target, replacement.clone())
                    || second.replace_panel(target, replacement)
            }
        }
    }

    fn add_tab(&mut self, target: &str, panel: PanelId) -> bool {
        match self {
            Self::Leaf(id) if id == target => {
                *self = Self::Tabs {
                    panels: vec![id.clone(), panel.clone()],
                    active: panel,
                };
                true
            }
            Self::Tabs { panels, active } if panels.iter().any(|id| id == target) => {
                panels.push(panel.clone());
                *active = panel;
                true
            }
            Self::Leaf(_) | Self::Tabs { .. } => false,
            Self::Split { first, second, .. } => {
                first.add_tab(target, panel.clone()) || second.add_tab(target, panel)
            }
        }
    }

    fn activate_tab(&mut self, panel: &str) -> bool {
        match self {
            Self::Leaf(id) => id == panel,
            Self::Tabs { panels, active } if panels.iter().any(|id| id == panel) => {
                *active = panel.to_string();
                true
            }
            Self::Tabs { .. } => false,
            Self::Split { first, second, .. } => {
                first.activate_tab(panel) || second.activate_tab(panel)
            }
        }
    }

    fn resize_root(&mut self, ratio: SplitRatio) -> Result<(), DockingError> {
        match self {
            Self::Split { ratio: current, .. } => {
                *current = ratio;
                Ok(())
            }
            Self::Leaf(_) | Self::Tabs { .. } => Err(DockingError::NotSplitRoot),
        }
    }

    fn project_regions(
        &self,
        area: DockRect,
        regions: &mut std::collections::BTreeMap<PanelId, DockRect>,
    ) {
        match self {
            Self::Leaf(panel) => {
                regions.insert(panel.clone(), area);
            }
            Self::Tabs { panels, active } => {
                for panel in panels {
                    if panel == active {
                        regions.insert(panel.clone(), area);
                    }
                }
            }
            Self::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                let (first_area, second_area) = split_area(area, *axis, *ratio);
                first.project_regions(first_area, regions);
                second.project_regions(second_area, regions);
            }
        }
    }
}

/// Floating panel state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloatingPanel {
    /// Floating panel ID.
    pub panel: PanelId,
    /// Floating panel rectangle.
    pub rect: DockRect,
}

impl FloatingPanel {
    /// Creates a floating panel with the default rectangle.
    #[must_use]
    pub fn new(panel: impl Into<PanelId>) -> Self {
        Self {
            panel: panel.into(),
            rect: DockRect::new(
                DEFAULT_FLOAT_X,
                DEFAULT_FLOAT_Y,
                DEFAULT_FLOAT_WIDTH,
                DEFAULT_FLOAT_HEIGHT,
            ),
        }
    }

    /// Sets the floating rectangle.
    #[must_use]
    pub fn with_rect(mut self, rect: DockRect) -> Self {
        self.rect = rect;
        self
    }
}

/// Docking layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockLayout {
    /// Layout schema version.
    pub version: u16,
    /// Root panel tree.
    pub root: DockNode,
    /// Floating panels.
    pub floating: Vec<FloatingPanel>,
    /// Focused panel.
    pub focus: Option<PanelId>,
    /// Panel constraints.
    pub constraints: std::collections::BTreeMap<PanelId, PanelConstraints>,
}

impl DockLayout {
    /// Creates a layout with a single root panel.
    #[must_use]
    pub fn new(root_panel: impl Into<PanelId>) -> Self {
        let panel = root_panel.into();
        Self {
            version: CURRENT_LAYOUT_VERSION,
            root: DockNode::leaf(panel.clone()),
            floating: Vec::new(),
            focus: Some(panel),
            constraints: std::collections::BTreeMap::new(),
        }
    }

    /// Returns all docked and floating panels in deterministic order.
    #[must_use]
    pub fn panel_ids(&self) -> Vec<PanelId> {
        let mut panels = Vec::new();
        self.root.collect_panels(&mut panels);
        panels.extend(self.floating.iter().map(|floating| floating.panel.clone()));
        panels.sort();
        panels
    }

    /// Focuses an existing panel.
    ///
    /// # Errors
    ///
    /// Returns [`DockingError::UnknownPanel`] when the panel is not in the layout.
    pub fn focus_panel(mut self, panel: &str) -> Result<Self, DockingError> {
        if !self.contains_panel(panel) {
            return Err(DockingError::UnknownPanel(panel.to_string()));
        }
        self.root.activate_tab(panel);
        self.focus = Some(panel.to_string());
        Ok(self)
    }

    /// Splits the focused panel and inserts `new_panel` as the second child.
    ///
    /// # Errors
    ///
    /// Returns [`DockingError`] when there is no focus, the focused panel is
    /// unknown, the new panel already exists, or the ratio is invalid.
    pub fn split_focused(
        mut self,
        new_panel: impl Into<PanelId>,
        axis: DockAxis,
        ratio: SplitRatio,
    ) -> Result<Self, DockingError> {
        let new_panel = new_panel.into();
        self.require_new_panel(&new_panel)?;
        let focus = self.focus.clone().ok_or(DockingError::NoFocus)?;
        let replacement = DockNode::Split {
            axis,
            ratio,
            first: Box::new(DockNode::leaf(focus.clone())),
            second: Box::new(DockNode::leaf(new_panel.clone())),
        };
        if !self.root.replace_panel(&focus, replacement) {
            return Err(DockingError::UnknownPanel(focus));
        }
        self.focus = Some(new_panel);
        Ok(self)
    }

    /// Tabs `new_panel` with the focused panel.
    ///
    /// # Errors
    ///
    /// Returns [`DockingError`] when there is no focus, the focused panel is
    /// unknown, or the new panel already exists.
    pub fn tab_focused(mut self, new_panel: impl Into<PanelId>) -> Result<Self, DockingError> {
        let new_panel = new_panel.into();
        self.require_new_panel(&new_panel)?;
        let focus = self.focus.clone().ok_or(DockingError::NoFocus)?;
        if !self.root.add_tab(&focus, new_panel.clone()) {
            return Err(DockingError::UnknownPanel(focus));
        }
        self.focus = Some(new_panel);
        Ok(self)
    }

    /// Adds or replaces a floating panel.
    ///
    /// # Errors
    ///
    /// Returns [`DockingError::DuplicatePanel`] when the panel already exists.
    pub fn float_panel(mut self, floating: FloatingPanel) -> Result<Self, DockingError> {
        self.require_new_panel(&floating.panel)?;
        self.focus = Some(floating.panel.clone());
        self.floating.push(floating);
        Ok(self)
    }

    /// Resizes the root split.
    ///
    /// # Errors
    ///
    /// Returns [`DockingError::NotSplitRoot`] when the root is not a split.
    pub fn resize_root_split(mut self, ratio: SplitRatio) -> Result<Self, DockingError> {
        self.root.resize_root(ratio)?;
        Ok(self)
    }

    /// Creates a versioned snapshot.
    #[must_use]
    pub fn snapshot(&self) -> DockLayoutSnapshot {
        DockLayoutSnapshot {
            version: self.version,
            root: self.root.clone(),
            floating: self.floating.clone(),
            focus: self.focus.clone(),
            constraints: self.constraints.clone(),
        }
    }

    /// Restores a layout from a snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`DockingError`] for unsupported versions, duplicate panel IDs,
    /// missing focused panels, invalid tab groups, or impossible constraints.
    pub fn restore(snapshot: DockLayoutSnapshot) -> Result<Self, DockingError> {
        if snapshot.version != CURRENT_LAYOUT_VERSION {
            return Err(DockingError::UnsupportedVersion(snapshot.version));
        }
        let layout = Self {
            version: snapshot.version,
            root: snapshot.root,
            floating: snapshot.floating,
            focus: snapshot.focus,
            constraints: snapshot.constraints,
        };
        layout.validate()?;
        Ok(layout)
    }

    /// Validates the layout.
    ///
    /// # Errors
    ///
    /// Returns [`DockingError`] for duplicate panels, invalid tabs, missing focus,
    /// or impossible constraints.
    pub fn validate(&self) -> Result<(), DockingError> {
        validate_node(&self.root)?;
        let panels = self.panel_ids();
        let unique = panels.iter().collect::<std::collections::BTreeSet<_>>();
        if unique.len() != panels.len() {
            return Err(DockingError::DuplicatePanel(
                "duplicate panel id".to_string(),
            ));
        }
        if let Some(focus) = &self.focus
            && !self.contains_panel(focus)
        {
            return Err(DockingError::UnknownPanel(focus.clone()));
        }
        for (panel, constraints) in &self.constraints {
            if !self.contains_panel(panel) {
                return Err(DockingError::UnknownPanel(panel.clone()));
            }
            if constraints.min_width == 0 || constraints.min_height == 0 {
                return Err(DockingError::ConflictingConstraints(panel.clone()));
            }
        }
        Ok(())
    }

    /// Projects logical panel rectangles for a viewport.
    #[must_use]
    pub fn project_regions(&self, area: DockRect) -> std::collections::BTreeMap<PanelId, DockRect> {
        let mut regions = std::collections::BTreeMap::new();
        self.root.project_regions(area, &mut regions);
        let floating_region_bound = regions.len().saturating_add(self.floating.len());
        for floating in &self.floating {
            if regions.len() >= floating_region_bound {
                break;
            }
            regions.insert(floating.panel.clone(), floating.rect);
        }
        regions
    }

    fn contains_panel(&self, panel: &str) -> bool {
        self.root.contains_panel(panel)
            || self.floating.iter().any(|floating| floating.panel == panel)
    }

    fn require_new_panel(&self, panel: &str) -> Result<(), DockingError> {
        if self.contains_panel(panel) {
            return Err(DockingError::DuplicatePanel(panel.to_string()));
        }
        Ok(())
    }
}

/// Versioned docking snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockLayoutSnapshot {
    /// Snapshot schema version.
    pub version: u16,
    /// Root tree.
    pub root: DockNode,
    /// Floating panels.
    pub floating: Vec<FloatingPanel>,
    /// Focused panel.
    pub focus: Option<PanelId>,
    /// Panel constraints.
    pub constraints: std::collections::BTreeMap<PanelId, PanelConstraints>,
}

/// Renderer producing a docking intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockRenderer {
    /// Meteorite or other web renderer.
    Web,
    /// Subwayrat or other terminal renderer.
    Tui,
}

/// Renderer-neutral docking operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockOperation {
    /// Focus an existing panel.
    Focus(PanelId),
    /// Split the focused panel.
    SplitFocused {
        /// New panel ID.
        panel: PanelId,
        /// Split axis.
        axis: DockAxis,
        /// Split ratio.
        ratio: SplitRatio,
    },
    /// Add a tab to the focused panel.
    TabFocused {
        /// New panel ID.
        panel: PanelId,
    },
    /// Float a new panel.
    Float(FloatingPanel),
    /// Resize the root split.
    ResizeRoot(SplitRatio),
}

/// Renderer-neutral docking intent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockIntent {
    /// Renderer that produced the intent.
    pub renderer: DockRenderer,
    /// Operation to apply.
    pub operation: DockOperation,
}

impl DockIntent {
    /// Creates an intent.
    #[must_use]
    pub fn new(renderer: DockRenderer, operation: DockOperation) -> Self {
        Self {
            renderer,
            operation,
        }
    }
}

/// Applies a renderer-neutral intent to a layout.
///
/// # Errors
///
/// Returns [`DockingError`] when the operation references unknown panels,
/// duplicates panel IDs, has invalid geometry, or cannot apply to the layout.
pub fn apply_intent(layout: DockLayout, intent: DockIntent) -> Result<DockLayout, DockingError> {
    match intent.operation {
        DockOperation::Focus(panel) => layout.focus_panel(&panel),
        DockOperation::SplitFocused { panel, axis, ratio } => {
            layout.split_focused(panel, axis, ratio)
        }
        DockOperation::TabFocused { panel } => layout.tab_focused(panel),
        DockOperation::Float(floating) => layout.float_panel(floating),
        DockOperation::ResizeRoot(ratio) => layout.resize_root_split(ratio),
    }
}

/// Docking validation and operation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockingError {
    /// Split ratio is invalid.
    InvalidRatio,
    /// Panel does not exist.
    UnknownPanel(PanelId),
    /// Panel already exists.
    DuplicatePanel(PanelId),
    /// No panel is focused.
    NoFocus,
    /// Root node is not a split.
    NotSplitRoot,
    /// Snapshot version is unsupported.
    UnsupportedVersion(u16),
    /// Tab group is malformed.
    InvalidTabs(PanelId),
    /// Panel constraints conflict with valid layout geometry.
    ConflictingConstraints(PanelId),
}

fn validate_node(node: &DockNode) -> Result<(), DockingError> {
    let mut pending = Vec::with_capacity(1);
    pending.push(node);
    debug_assert_eq!(pending.len(), 1);
    debug_assert!(pending.capacity() >= pending.len());
    while let Some(current) = pending.pop() {
        match current {
            DockNode::Leaf(panel) => {
                if panel.is_empty() {
                    return Err(DockingError::UnknownPanel(panel.clone()));
                }
            }
            DockNode::Split { first, second, .. } => {
                pending.push(first);
                pending.push(second);
            }
            DockNode::Tabs { panels, active } => {
                if panels.is_empty() || !panels.iter().any(|panel| panel == active) {
                    return Err(DockingError::InvalidTabs(active.clone()));
                }
            }
        }
    }
    Ok(())
}

fn split_area(area: DockRect, axis: DockAxis, ratio: SplitRatio) -> (DockRect, DockRect) {
    match axis {
        DockAxis::Horizontal => {
            let first_width = ratio.first_len(area.width);
            let second_width = area.width.saturating_sub(first_width);
            (
                DockRect::new(area.x, area.y, first_width, area.height),
                DockRect::new(
                    area.x.saturating_add(first_width),
                    area.y,
                    second_width,
                    area.height,
                ),
            )
        }
        DockAxis::Vertical => {
            let first_height = ratio.first_len(area.height);
            let second_height = area.height.saturating_sub(first_height);
            (
                DockRect::new(area.x, area.y, area.width, first_height),
                DockRect::new(
                    area.x,
                    area.y.saturating_add(first_height),
                    area.width,
                    second_height,
                ),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EDITOR: &str = "editor";
    const SIDEBAR: &str = "sidebar";
    const TERMINAL: &str = "terminal";
    const SEARCH: &str = "search";
    const MISSING: &str = "missing";
    const VIEWPORT_WIDTH: u16 = 120;
    const VIEWPORT_HEIGHT: u16 = 40;
    const HALF_NUMERATOR: u16 = 1;
    const HALF_DENOMINATOR: u16 = 2;
    const THIRD_NUMERATOR: u16 = 1;
    const THIRD_DENOMINATOR: u16 = 3;
    const UNSUPPORTED_VERSION: u16 = 99;

    fn half() -> SplitRatio {
        SplitRatio::new(HALF_NUMERATOR, HALF_DENOMINATOR).unwrap()
    }

    fn third() -> SplitRatio {
        SplitRatio::new(THIRD_NUMERATOR, THIRD_DENOMINATOR).unwrap()
    }

    #[test]
    fn layout_tree_represents_splits_tabs_floating_and_focus() {
        let layout = DockLayout::new(EDITOR)
            .split_focused(SIDEBAR, DockAxis::Horizontal, third())
            .unwrap()
            .tab_focused(TERMINAL)
            .unwrap()
            .float_panel(FloatingPanel::new(SEARCH))
            .unwrap()
            .focus_panel(EDITOR)
            .unwrap();
        assert_eq!(layout.focus.as_deref(), Some(EDITOR));
        assert!(layout.root.contains_panel(SIDEBAR));
        assert!(layout.root.contains_panel(TERMINAL));
        assert!(
            layout
                .floating
                .iter()
                .any(|floating| floating.panel == SEARCH)
        );
        let regions = layout.project_regions(DockRect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT));
        assert!(regions.contains_key(EDITOR));
        assert!(regions.contains_key(TERMINAL));
        assert!(regions.contains_key(SEARCH));
    }

    #[test]
    fn invalid_operations_are_rejected_without_mutating_previous_layout() {
        let layout = DockLayout::new(EDITOR);
        assert_eq!(
            layout.clone().focus_panel(MISSING).unwrap_err(),
            DockingError::UnknownPanel(MISSING.to_string())
        );
        assert_eq!(
            layout
                .clone()
                .float_panel(FloatingPanel::new(EDITOR))
                .unwrap_err(),
            DockingError::DuplicatePanel(EDITOR.to_string())
        );
        assert_eq!(layout.panel_ids(), vec![EDITOR.to_string()]);
        assert_eq!(
            SplitRatio::new(HALF_DENOMINATOR, HALF_DENOMINATOR),
            Err(DockingError::InvalidRatio)
        );
    }

    #[test]
    fn resize_root_and_project_regions_are_deterministic() {
        let layout = DockLayout::new(EDITOR)
            .split_focused(SIDEBAR, DockAxis::Horizontal, half())
            .unwrap()
            .resize_root_split(third())
            .unwrap();
        let regions = layout.project_regions(DockRect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT));
        assert_eq!(
            regions.get(EDITOR).unwrap().width,
            VIEWPORT_WIDTH / THIRD_DENOMINATOR
        );
        assert_eq!(regions.get(SIDEBAR).unwrap().height, VIEWPORT_HEIGHT);
    }

    #[test]
    fn snapshot_restore_validates_version_duplicates_focus_and_constraints() {
        let layout = DockLayout::new(EDITOR)
            .split_focused(SIDEBAR, DockAxis::Horizontal, half())
            .unwrap();
        let snapshot = layout.snapshot();
        assert_eq!(DockLayout::restore(snapshot.clone()).unwrap(), layout);
        let mut bad_version = snapshot.clone();
        bad_version.version = UNSUPPORTED_VERSION;
        assert_eq!(
            DockLayout::restore(bad_version).unwrap_err(),
            DockingError::UnsupportedVersion(UNSUPPORTED_VERSION)
        );
        let mut bad_focus = snapshot.clone();
        bad_focus.focus = Some(MISSING.to_string());
        assert_eq!(
            DockLayout::restore(bad_focus).unwrap_err(),
            DockingError::UnknownPanel(MISSING.to_string())
        );
        let mut bad_tabs = snapshot;
        bad_tabs.root = DockNode::Tabs {
            panels: vec![EDITOR.to_string()],
            active: MISSING.to_string(),
        };
        assert_eq!(
            DockLayout::restore(bad_tabs).unwrap_err(),
            DockingError::InvalidTabs(MISSING.to_string())
        );
    }

    #[test]
    fn tui_and_web_intents_share_semantics() {
        let start = DockLayout::new(EDITOR);
        let tui = apply_intent(
            start.clone(),
            DockIntent::new(
                DockRenderer::Tui,
                DockOperation::SplitFocused {
                    panel: SIDEBAR.to_string(),
                    axis: DockAxis::Horizontal,
                    ratio: half(),
                },
            ),
        )
        .unwrap();
        let web = apply_intent(
            start,
            DockIntent::new(
                DockRenderer::Web,
                DockOperation::SplitFocused {
                    panel: SIDEBAR.to_string(),
                    axis: DockAxis::Horizontal,
                    ratio: half(),
                },
            ),
        )
        .unwrap();
        assert_eq!(tui.root, web.root);
        assert_eq!(tui.focus, web.focus);
        assert_eq!(
            tui.project_regions(DockRect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT)),
            web.project_regions(DockRect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT))
        );
    }
}
