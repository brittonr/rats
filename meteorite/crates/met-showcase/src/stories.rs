//! Routed per-story gallery metadata and exact-build identity.
//!
//! Routing is a pure query-string parse so direct links can be tested without a
//! browser. Build facts are accepted only from supplied verified manifest
//! metadata; the gallery never substitutes the current HEAD or a display label.

/// One story and the state presets it actually mounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoryDescriptor {
    pub id: &'static str,
    pub title: &'static str,
    pub states: &'static [&'static str],
}

const fn story(id: &'static str, title: &'static str, states: &'static [&'static str]) -> StoryDescriptor {
    StoryDescriptor { id, title, states }
}

/// Maintained registry of stories the gallery can route to.
pub const STORIES: &[StoryDescriptor] = &[
    story("rich-icon", "Rich icons", &["default"]),
    story("rich-status", "Caller status badges", &["default"]),
    story("rich-data-table", "Rich data table", &["default"]),
    story(
        "code-viewer",
        "Code viewer",
        &[
            "default",
            "highlighted",
            "selected",
            "malformed",
            "long-line",
            "empty",
            "binary",
            "truncated",
            "changed-generation",
        ],
    ),
    story(
        "diff-view",
        "Supplied diff",
        &[
            "unified",
            "split",
            "added",
            "deleted",
            "renamed",
            "empty",
            "no-final-newline",
            "long",
            "unicode",
            "binary",
            "truncated",
            "annotations",
            "unavailable",
        ],
    ),
    story(
        "log-view",
        "Bounded log",
        &[
            "clean",
            "error",
            "search",
            "follow-off",
            "partial-chunks",
            "unicode",
            "long-line",
            "retention",
            "gaps",
            "malformed",
            "replacement",
        ],
    ),
    story("dependency-graph", "Dependency graph", &["graph", "list", "auto"]),
    story("board-view", "Board selection", &["default", "multi", "empty"]),
    story("fact-grid", "Fact grid", &["default"]),
    story("record-inspector", "Record inspector", &["default"]),
    story("activity-list", "Activity list", &["default"]),
    story("record-peek", "Record peek", &["loaded"]),
    story("navigation-rail", "Navigation rail", &["compact", "pinned", "drawer"]),
    story("page-header", "Page header", &["default"]),
    story("engineering-recipes", "Engineering recipes", &["default"]),
    story("story-comparison", "Story comparison", &["default"]),
    story("render-progress", "Tiled render progress", crate::render_progress::STORY_STATES),
    story("motion-dialog", "Motion on twos: dialog", crate::motion::STORY_STATES),
    story("motion-popover", "Motion on twos: popover", crate::motion::STORY_STATES),
    story("motion-menu", "Motion on twos: menu", crate::motion::STORY_STATES),
    story("motion-tooltip", "Motion on twos: tooltip", crate::motion::STORY_STATES),
    story("motion-tabs", "Motion on twos: tabs", crate::motion::STORY_STATES),
    story("motion-accordion", "Motion on twos: accordion", crate::motion::STORY_STATES),
    story("motion-toast", "Motion on twos: toast", crate::motion::STORY_STATES),
    story("motion-slider", "Motion on twos: slider", crate::motion::STORY_STATES),
];

pub fn story_by_id(id: &str) -> Option<&'static StoryDescriptor> {
    STORIES.iter().find(|story| story.id == id)
}

pub fn state_supported(story_id: &str, state: &str) -> bool {
    story_by_id(story_id).is_some_and(|story| story.states.contains(&state))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneTheme {
    Dark,
    Light,
}

impl PaneTheme {
    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionPreference {
    Full,
    Reduced,
}

impl MotionPreference {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Reduced => "reduced",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "full" => Some(Self::Full),
            "reduced" => Some(Self::Reduced),
            _ => None,
        }
    }
}

/// One pane's selected story, state and presentation. The application owns
/// these choices; the gallery only renders what the route names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaneSelection {
    pub story: String,
    pub state: String,
    pub width: u32,
    pub height: u32,
    pub theme: PaneTheme,
    pub motion: MotionPreference,
}

impl PaneSelection {
    pub fn default_for(story: &str, state: &str) -> Self {
        Self {
            story: story.to_string(),
            state: state.to_string(),
            width: 960,
            height: 720,
            theme: PaneTheme::Dark,
            motion: MotionPreference::Full,
        }
    }

    pub fn settings_label(&self) -> String {
        format!(
            "{}x{} · {} · motion {}",
            self.width,
            self.height,
            self.theme.label(),
            self.motion.label()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoryRoute {
    Gallery,
    Story(PaneSelection),
    Compare { left: PaneSelection, right: PaneSelection },
    Invalid { requested: String, reason: String },
}

const MIN_PANE_WIDTH: u32 = 240;
const MAX_PANE_WIDTH: u32 = 3840;
const MIN_PANE_HEIGHT: u32 = 200;
const MAX_PANE_HEIGHT: u32 = 2160;

/// Parse the browser query string. Supported forms:
///
/// - `?story=code-viewer` and `?story=code-viewer@highlighted`
/// - `?compare=code-viewer@highlighted@390x844@dark@reduced,log-view@error`
///
/// Pane tokens after the state are optional and default to 960x720 dark full.
pub fn parse_route(query: &str) -> StoryRoute {
    let query = query.strip_prefix('?').unwrap_or(query);
    let mut story_value = None;
    let mut compare_value = None;
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = percent_decode(value);
        match key {
            "story" => story_value = Some(value),
            "compare" => compare_value = Some(value),
            _ => {}
        }
    }
    match (story_value, compare_value) {
        (Some(_), Some(_)) => StoryRoute::Invalid {
            requested: format!("story & compare"),
            reason: "Choose either a single story or a comparison, not both".to_string(),
        },
        (Some(value), None) => parse_single(&value),
        (None, Some(value)) => parse_compare(&value),
        (None, None) => StoryRoute::Gallery,
    }
}

fn parse_single(value: &str) -> StoryRoute {
    let mut parts = value.split('@');
    let story = parts.next().unwrap_or_default();
    let state = parts.next().unwrap_or("default");
    if story.is_empty() {
        return StoryRoute::Invalid {
            requested: value.to_string(),
            reason: "A story id is required".to_string(),
        };
    }
    if parts.next().is_some() {
        return StoryRoute::Invalid {
            requested: value.to_string(),
            reason: "A single-story route accepts story@state only".to_string(),
        };
    }
    let Some(descriptor) = story_by_id(story) else {
        return StoryRoute::Invalid {
            requested: value.to_string(),
            reason: format!("Unknown story {story}"),
        };
    };
    if !descriptor.states.contains(&state) {
        return StoryRoute::Invalid {
            requested: value.to_string(),
            reason: format!("Story {story} does not mount state preset {state}"),
        };
    }
    StoryRoute::Story(PaneSelection::default_for(story, state))
}

fn parse_compare(value: &str) -> StoryRoute {
    let mut panes = value.split(',');
    let left = panes.next().unwrap_or_default();
    let right = panes.next().unwrap_or_default();
    if left.is_empty() || right.is_empty() || panes.next().is_some() {
        return StoryRoute::Invalid {
            requested: value.to_string(),
            reason: "A comparison requires exactly two comma-separated panes".to_string(),
        };
    }
    let left = match parse_pane(left) {
        Ok(pane) => pane,
        Err(reason) => {
            return StoryRoute::Invalid {
                requested: value.to_string(),
                reason: format!("Left pane: {reason}"),
            };
        }
    };
    let right = match parse_pane(right) {
        Ok(pane) => pane,
        Err(reason) => {
            return StoryRoute::Invalid {
                requested: value.to_string(),
                reason: format!("Right pane: {reason}"),
            };
        }
    };
    StoryRoute::Compare { left, right }
}

fn parse_pane(value: &str) -> Result<PaneSelection, String> {
    let parts = value.split('@').collect::<Vec<_>>();
    if !(2..=5).contains(&parts.len()) {
        return Err("expected story@state@WxH@theme@motion".to_string());
    }
    let story = parts[0];
    let state = parts[1];
    let Some(descriptor) = story_by_id(story) else {
        return Err(format!("unknown story {story}"));
    };
    if !descriptor.states.contains(&state) {
        return Err(format!("story {story} does not mount state preset {state}"));
    }
    let mut pane = PaneSelection::default_for(story, state);
    if let Some(viewport) = parts.get(2) {
        let (width, height) = viewport
            .split_once('x')
            .ok_or_else(|| format!("viewport {viewport} must be WIDTHxHEIGHT"))?;
        pane.width = parse_bounded(width, MIN_PANE_WIDTH, MAX_PANE_WIDTH, "width")?;
        pane.height = parse_bounded(height, MIN_PANE_HEIGHT, MAX_PANE_HEIGHT, "height")?;
    }
    if let Some(theme) = parts.get(3) {
        pane.theme = PaneTheme::parse(theme).ok_or_else(|| format!("unknown theme {theme}"))?;
    }
    if let Some(motion) = parts.get(4) {
        pane.motion = MotionPreference::parse(motion).ok_or_else(|| format!("unknown motion {motion}"))?;
    }
    Ok(pane)
}

fn parse_bounded(value: &str, min: u32, max: u32, label: &str) -> Result<u32, String> {
    let parsed = value.parse::<u32>().map_err(|_| format!("{label} {value} is not an integer"))?;
    if parsed < min || parsed > max {
        return Err(format!("{label} {parsed} is outside {min}..={max}"));
    }
    Ok(parsed)
}

fn percent_decode(value: &str) -> String {
    let mut decoded = String::with_capacity(value.len());
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2])) {
                decoded.push(char::from(high << 4 | low));
                index += 3;
                continue;
            }
        }
        decoded.push(bytes[index] as char);
        index += 1;
    }
    decoded.replace('+', " ")
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Exact build facts accepted from supplied, verified manifest metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryBuildIdentity {
    pub entrypoint: String,
    pub source_sha256: String,
    pub command_sha256: String,
    pub target: String,
    pub rustc: String,
    pub dioxus_cli: String,
}

impl StoryBuildIdentity {
    pub fn unverified() -> Self {
        Self {
            entrypoint: "unverified".to_string(),
            source_sha256: String::new(),
            command_sha256: String::new(),
            target: String::new(),
            rustc: String::new(),
            dioxus_cli: String::new(),
        }
    }

    pub fn verified(&self) -> bool {
        is_sha256(&self.source_sha256) && is_sha256(&self.command_sha256)
    }

    pub fn source_label(&self) -> String {
        if self.verified() {
            format!("source {} · command {}", short_hash(&self.source_sha256), short_hash(&self.command_sha256))
        } else {
            "unverified build (no supplied manifest)".to_string()
        }
    }

    /// Parse the checked `rats.browser-delivery-manifest.v1` shape. A wrong
    /// schema, entrypoint or digest shape is rejected rather than relabelled.
    pub fn from_manifest_json(json: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|error| format!("manifest is not JSON: {error}"))?;
        let schema = value.get("schema").and_then(serde_json::Value::as_str).unwrap_or_default();
        if schema != "rats.browser-delivery-manifest.v1" {
            return Err(format!("unsupported manifest schema {schema:?}"));
        }
        let entrypoint = value.get("entrypoint").and_then(serde_json::Value::as_str).unwrap_or_default();
        if entrypoint != "met-showcase" {
            return Err(format!("manifest entrypoint {entrypoint:?} is not met-showcase"));
        }
        let source_sha256 = required_sha(&value, "source_sha256")?;
        let command_sha256 = required_sha(&value, "command_sha256")?;
        let target = value.get("target").and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
        let tools = value.get("tools");
        let rustc = tools
            .and_then(|tools| tools.get("rustc"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        let dioxus_cli = tools
            .and_then(|tools| tools.get("dioxus_cli"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        Ok(Self {
            entrypoint: entrypoint.to_string(),
            source_sha256,
            command_sha256,
            target,
            rustc,
            dioxus_cli,
        })
    }
}

fn required_sha(value: &serde_json::Value, field: &str) -> Result<String, String> {
    let digest = value.get(field).and_then(serde_json::Value::as_str).unwrap_or_default();
    if !is_sha256(digest) {
        return Err(format!("manifest {field} is not a lowercase SHA-256 digest"));
    }
    Ok(digest.to_string())
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn short_hash(value: &str) -> &str {
    value.get(..12).unwrap_or(value)
}

/// The two independently supplied build identities used by comparison mode.
///
/// Each pane names the build it actually runs. A missing or malformed
/// right-hand manifest stays explicitly unverified; it never inherits the
/// left identity or the current build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryBuildIdentities {
    pub left: StoryBuildIdentity,
    pub right: StoryBuildIdentity,
}

impl StoryBuildIdentities {
    pub fn unverified() -> Self {
        Self {
            left: StoryBuildIdentity::unverified(),
            right: StoryBuildIdentity::unverified(),
        }
    }

    /// Accepts two supplied manifest texts independently. A wrong schema,
    /// entrypoint or digest shape on either side leaves only that side
    /// unverified.
    pub fn from_manifests(left: Option<&str>, right: Option<&str>) -> Self {
        let parse = |manifest: Option<&str>| {
            manifest
                .and_then(|manifest| StoryBuildIdentity::from_manifest_json(manifest).ok())
                .unwrap_or_else(StoryBuildIdentity::unverified)
        };
        Self {
            left: parse(left),
            right: parse(right),
        }
    }

    pub fn pane_identity(&self, side: PaneSide) -> &StoryBuildIdentity {
        match side {
            PaneSide::Left => &self.left,
            PaneSide::Right => &self.right,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneSide {
    Left,
    Right,
}

/// Read the initial route from the browser location, or the gallery route when
/// no location is available.
pub fn initial_route_from_location() -> StoryRoute {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(search) = web_sys::window().and_then(|window| window.location().search().ok()) {
            return parse_route(&search);
        }
    }
    StoryRoute::Gallery
}

/// Accept build facts only from a deployment-supplied global or a
/// build-time-provided manifest. Absent or malformed facts stay unverified.
pub fn supplied_build_identity() -> StoryBuildIdentity {
    supplied_build_identities().left
}

#[cfg(target_arch = "wasm32")]
fn supplied_manifest_global(global: &str) -> Option<String> {
    let window = web_sys::window()?;
    let value = js_sys::Reflect::get(&window, &wasm_bindgen::JsValue::from_str(global)).ok()?;
    if let Some(text) = value.as_string() {
        return Some(text);
    }
    js_sys::JSON::stringify(&value).ok().and_then(|text| text.as_string())
}

/// Accept exactly two independently supplied build manifests, one per
/// comparison pane. The right-hand manifest has its own deployment global and
/// build-time variable; it is never derived from the left one.
pub fn supplied_build_identities() -> StoryBuildIdentities {
    #[cfg(not(target_arch = "wasm32"))]
    {
        StoryBuildIdentities::from_manifests(
            option_env!("MET_SHOWCASE_BUILD_MANIFEST"),
            option_env!("MET_SHOWCASE_COMPARISON_BUILD_MANIFEST"),
        )
    }
    #[cfg(target_arch = "wasm32")]
    {
        let left = option_env!("MET_SHOWCASE_BUILD_MANIFEST")
            .map(String::from)
            .or_else(|| supplied_manifest_global("__RATS_SHOWCASE_BUILD__"));
        let right = option_env!("MET_SHOWCASE_COMPARISON_BUILD_MANIFEST")
            .map(String::from)
            .or_else(|| supplied_manifest_global("__RATS_SHOWCASE_COMPARISON_BUILD__"));
        StoryBuildIdentities::from_manifests(left.as_deref(), right.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"{
        "schema": "rats.browser-delivery-manifest.v1",
        "entrypoint": "met-showcase",
        "source_sha256": "11ca5828a033d442131af8b72c5c7ddef69cd8748b791be2fcade2345fae7aaa",
        "command_sha256": "f056ae84440976e8e988fc2524bf1c5352605ec31387849bd1c7a574debbe9c7",
        "target": "wasm32-unknown-unknown",
        "tools": {"rustc": "rustc test", "dioxus_cli": "dioxus test"}
    }"#;

    const RIGHT_MANIFEST: &str = r#"{
        "schema": "rats.browser-delivery-manifest.v1",
        "entrypoint": "met-showcase",
        "source_sha256": "22ca5828a033d442131af8b72c5c7ddef69cd8748b791be2fcade2345fae7bbb",
        "command_sha256": "33fae84440976e8e988fc2524bf1c5352605ec31387849bd1c7a574debbe9ccc",
        "target": "wasm32-unknown-unknown",
        "tools": {"rustc": "rustc right", "dioxus_cli": "dioxus right"}
    }"#;

    #[test]
    fn empty_query_opens_the_gallery() {
        assert_eq!(parse_route(""), StoryRoute::Gallery);
        assert_eq!(parse_route("?"), StoryRoute::Gallery);
        assert_eq!(parse_route("?unrelated=1"), StoryRoute::Gallery);
    }

    #[test]
    fn named_story_route_selects_the_registered_default_state() {
        let route = parse_route("?story=code-viewer");
        let StoryRoute::Story(pane) = route else { panic!("expected story route: {route:?}") };
        assert_eq!(pane.story, "code-viewer");
        assert_eq!(pane.state, "default");
        assert_eq!((pane.width, pane.height), (960, 720));
        assert_eq!(pane.theme, PaneTheme::Dark);
    }

    #[test]
    fn unknown_story_and_unsupported_state_are_explicit() {
        assert!(matches!(
            parse_route("?story=missing"),
            StoryRoute::Invalid { reason, .. } if reason.contains("Unknown story")
        ));
        assert!(matches!(
            parse_route("?story=code-viewer@missing"),
            StoryRoute::Invalid { reason, .. } if reason.contains("does not mount")
        ));
    }

    #[test]
    fn comparison_parses_two_independent_pane_settings() {
        let route = parse_route("?compare=code-viewer@highlighted@390x844@light@reduced,log-view@error");
        let StoryRoute::Compare { left, right } = route else { panic!("expected compare route: {route:?}") };
        assert_eq!((left.story.as_str(), left.state.as_str()), ("code-viewer", "highlighted"));
        assert_eq!((left.width, left.height), (390, 844));
        assert_eq!(left.theme, PaneTheme::Light);
        assert_eq!(left.motion, MotionPreference::Reduced);
        assert_eq!((right.story.as_str(), right.state.as_str()), ("log-view", "error"));
        assert_eq!((right.width, right.height), (960, 720));
    }

    #[test]
    fn comparison_rejects_wrong_pane_count_bounds_and_unknown_settings() {
        assert!(matches!(parse_route("?compare=code-viewer@default"), StoryRoute::Invalid { .. }));
        assert!(matches!(
            parse_route("?compare=code-viewer@default,log-view@error,board-view@default"),
            StoryRoute::Invalid { .. }
        ));
        assert!(matches!(
            parse_route("?compare=code-viewer@default@1x844,log-view@error"),
            StoryRoute::Invalid { reason, .. } if reason.contains("outside")
        ));
        assert!(matches!(
            parse_route("?compare=code-viewer@default@390x844@sepia,log-view@error"),
            StoryRoute::Invalid { reason, .. } if reason.contains("unknown theme")
        ));
    }

    #[test]
    fn story_and_compare_together_are_rejected() {
        assert!(matches!(
            parse_route("?story=code-viewer&compare=code-viewer@default,log-view@error"),
            StoryRoute::Invalid { reason, .. } if reason.contains("not both")
        ));
    }

    #[test]
    fn percent_encoded_story_ids_decode_before_lookup() {
        assert!(matches!(
            parse_route("?story=code%2Dviewer"),
            StoryRoute::Story(pane) if pane.story == "code-viewer"
        ));
    }

    #[test]
    fn build_identity_requires_a_matching_entrypoint_and_exact_digests() {
        let identity = StoryBuildIdentity::from_manifest_json(MANIFEST).expect("checked manifest");
        assert!(identity.verified());
        assert_eq!(identity.target, "wasm32-unknown-unknown");
        assert!(identity.source_label().contains("11ca5828a033"));

        assert!(StoryBuildIdentity::from_manifest_json("{}").is_err());
        assert!(
            StoryBuildIdentity::from_manifest_json(&MANIFEST.replace("met-showcase", "rat-ratzilla")).is_err()
        );
        assert!(
            StoryBuildIdentity::from_manifest_json(&MANIFEST.replace("11ca5828a033", "11CA5828A033")).is_err()
        );
    }

    #[test]
    fn absent_build_facts_stay_explicitly_unverified() {
        let identity = StoryBuildIdentity::unverified();
        assert!(!identity.verified());
        assert!(identity.source_label().contains("unverified"));
    }

    #[test]
    fn comparison_uses_two_separately_verified_build_identities() {
        let identities = StoryBuildIdentities::from_manifests(Some(MANIFEST), Some(RIGHT_MANIFEST));
        let left = identities.pane_identity(PaneSide::Left);
        let right = identities.pane_identity(PaneSide::Right);

        assert!(left.verified());
        assert!(right.verified());
        assert_ne!(left.source_sha256, right.source_sha256);
        assert_ne!(left.command_sha256, right.command_sha256);
        assert_eq!(left.rustc, "rustc test");
        assert_eq!(right.rustc, "rustc right");
    }

    #[test]
    fn a_missing_right_manifest_never_inherits_the_left_identity() {
        let identities = StoryBuildIdentities::from_manifests(Some(MANIFEST), None);

        assert!(identities.left.verified());
        assert!(!identities.right.verified());
        assert!(identities.right.entrypoint.contains("unverified"));
        assert_ne!(identities.left, identities.right);
    }

    #[test]
    fn a_wrong_right_manifest_stays_unverified_without_relabelling() {
        let wrong = RIGHT_MANIFEST.replace("met-showcase", "rat-ratzilla");
        let identities = StoryBuildIdentities::from_manifests(Some(MANIFEST), Some(&wrong));

        assert!(identities.left.verified());
        assert!(!identities.right.verified());
        assert_eq!(identities.right, StoryBuildIdentity::unverified());
    }
}
