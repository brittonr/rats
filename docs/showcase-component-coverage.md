# Showcase component coverage

Every maintained, renderer-drawable component has a live example in its own front end's showcase. `tools/check-showcase-components.sh` enforces this from source: it extracts the `#[component]` functions of the Meteorite crates, the renderable Subwayrat component names, and the Iced adapter modules, then fails when a name is absent from the matching showcase source.

The rail is textual and intentionally cheap. It catches a new component without an example and a deleted example; it does not judge rendering quality, layout, or interaction depth.

```bash
./tools/check-showcase-components.sh
```

## Subwayrat (`rat-showcase`)

| Component | Owner | Example location |
| --- | --- | --- |
| `ProgressBar`, `Slider`, `Loader`, `ScrollableList`, `GridSelect`, `Notification` | `rat-widgets` | `Widgets` tab |
| `TextInput`, `SelectList` | `rat-widgets` | `Inputs` tab |
| `TabBar` | `rat-widgets` | every tab's tab bar |
| `ConfirmDialog`, `InputDialog`, `TreeView` | `rat-widgets` | `Dialogs` tab |
| `NotificationStackWidget` | `rat-widgets` | `Overlays` tab |
| `DataTable` | `rat-table` | `Table` tab |
| `Spreadsheet` | `rat-spreadsheet` | `Spreadsheet` tab |
| `render_markdown` | `rat-markdown` | `Markdown` tab |
| `Editor` | `rat-editor` | `Editor` tab |
| `Tree` | `rat-tree` | `Tree` tab |
| `Outline` | `rat-outline` | `Outline` tab |
| `Agenda` | `rat-agenda` | `Agenda` tab |
| `CalendarGrid`, `TimeInput`, `RepeaterInput` | `rat-datepicker` | `DatePick` tab |
| title bar, menu bar, toolbar, status bar, breadcrumbs, overlay frame, dialog frame, context menu, tooltip, split panes | `rat-chrome` | `Chrome` tab |
| `overlay_frame` placement and `WidgetTheme` swatches | `rat-chrome`, `rat-widgets` | `Misc` tab |
| `FuzzyFinder` | `rat-fuzzy` | `Extras` tab |
| `BacklinksPanel` | `rat-backlinks` | `Extras` tab |
| `LeaderMenu` | `rat-leaderkey` | `Overlays` tab |
| `CaptureOverlay` | `rat-capture` | `Overlays` tab |
| `StreamingOutput` and `render_streaming_*` | `rat-streaming` | `Extras` tab |
| `NodeGraphWidget` | `rat-nodegraph` | `Extras` tab |
| `DiffView` | `rat-diff` | `Overlays` tab |
| `Strip` tiling | `rat-scrolltile` | `Tiler` tab |
| editor, diff, tree, command palette, status surfaces | `rat-chrome`, `rat-editor` | `Terminal IDE` tab |

Non-visual Subwayrat crates are excluded because they own no drawable surface: `rat-canvas` (coordinate math), `rat-glyph` and `rat-image` (protocol negotiation), `rat-inline` (writes terminal scrollback instead of a frame region), `rat-keymap`, `rat-layers`, `rat-selection`, `rat-spinner` (state consumed by `Loader`), `rat-tags`, `rat-typst` (export), and `rat-ratzilla` (alternate renderer).

## Meteorite (`met-showcase`)

| Component family | Owner | Example section |
| --- | --- | --- |
| `Button`, `Badge`, `Alert`, `Card` + header/body/footer | `met-widgets` | Buttons, Badges, Alerts, Cards |
| `Accordion` + `AccordionSection` | `met-widgets` | Accordion, Date & Time, Markdown, Palette |
| `TextInput`, `Textarea`, `FormSelect`, `FormTextarea`, `FormError`, `NativeSelect` | `met-widgets` | Form & Status Primitives |
| `RadioGroup` | `met-widgets` | Form & Status Primitives |
| `StatusBadge`, `LoadingOverlay`, `ProgressIndicator` | `met-widgets` | Form & Status Primitives |
| `SimpleTabs` | `met-widgets` | Form & Status Primitives |
| `ThemeSwitcher` (the self-contained wrapper; `ThemeSwitcherPrimitive` is in the header) | `met-widgets` | Form & Status Primitives |
| `DataTable` (simple) | `met-widgets` | Data Tables & Tree |
| `DataTable` (edit sessions), `Column` | `met-table` | Data Tables & Tree |
| `Tree` | `met-tree` | Data Tables & Tree |
| `DatePicker` | `met-datepicker` | Accordion, Date & Time, Markdown, Palette |
| `TimeInput` | `met-datepicker` | Accordion, Date & Time, Markdown, Palette |
| `Markdown` | `met-markdown` | Accordion, Date & Time, Markdown, Palette |
| `CommandPalette` | `met-command-palette` | Accordion, Date & Time, Markdown, Palette |
| `Modal`, `ModalShell`, `ModalFooter` | `met-overlay` | Modal, Shortcuts & Leader Key |
| `ShortcutsOverlay` | `met-overlay` | Modal, Shortcuts & Leader Key |
| `LeaderKeyOverlay` | `met-leaderkey` | Modal, Shortcuts & Leader Key |
| `CatalogLeaderOverlay` | `met-leaderkey` | Modal, Shortcuts & Leader Key |
| `ToastContainer` (and its `ToastNotification` rows) | `met-overlay` | Modal, Shortcuts & Leader Key |
| `Grid`, `Split`, `Sidebar`, `Container` | `met-layout` | Layout Primitives |
| `HStack`, `VStack`, `Panel` | `met-layout` | every combined section |
| `Select`, `SearchableSelect`, `Slider`, `Progress`, `Spinner`, `Loader`, `SkeletonLoader`, `ContentLoader`, `Checkbox`, `Switch`, `Divider`, `Icon`, `Tooltip`, `Popover`, `ContextMenu`, `Dialog`, `Tabs` | `met-widgets`, `met-overlay` | the original dedicated sections |
| `RenderProgressView` | `met-widgets` | Tiled Render Progress |
| On-twos motion stories (`ratcore::motion_twos`) | `ratcore`, `met-showcase` | Motion (On Twos) |
| `ParameterInput`, `ParameterInputGroup`, `FormField`, `FormGroup`, `FormLabel`, `FormInput`, `FormCheckbox` | `met-widgets` | Parameter Input, Form Field, Form Controls |
| seven chrome surfaces (`MeteoriteChrome*`) and the generic `MeteoriteChromeSurface` | `met-widgets` | Desktop Chrome |
| `KnowledgeGraph` | `met-widgets` | Knowledge Workflow |
| `WorkspaceShellSidebar` and its composed parts | `met-widgets` | Workspace Shell |
| mobile shell primitives | `met-widgets` | Mobile UI Primitives |

Browser fixtures (`BrowserAccessibilityFixture`, `BrowserListboxFixture`, `BrowserMountedKnowledgeGraphFixture`, `BrowserMountedTabsFixture`, `BrowserTableEditFixture`) are harness components, not UI surfaces; their examples live in the browser harnesses. The same applies to the `WorkspaceShell*` parts composed inside `WorkspaceShellSidebar` and to `ToastNotification` composed inside `ToastContainer`.

### Routed stories and full-gallery anchors

`met-showcase` has two routing levels:

| Route | Coverage |
| --- | --- |
| `?story=<id>` | 25 interactive story presets in `stories.rs`, each with a named state list and a mounted `StoryPreset` arm. The eight `motion-*` stories expose `default`, `on-twos`, and `reduced`; `render-progress` exposes `default`, `rendering`, `retention-gap`, `completed`, `cancelled`, and `artifact-unavailable`. |
| `?compare=<pane>,<pane>` | Exactly two independent pane instances, each with its own story/state, viewport, theme, motion and reset. Build facts are supplied per pane; a missing right manifest stays unverified. |
| `#met-section-<slug>` | Every entry in `COMPONENT_EXAMPLES` via `GALLERY_SECTION_BY_COMPONENT` in `coverage.rs`. This covers the dedicated sections that have no standalone preset. |

`StoryIndex` renders both the preset list and the full component anchor list.
Tests in `coverage.rs` fail when a `COMPONENT_EXAMPLES` entry has no anchor, when
an anchor does not match a rendered `SectionDivider` title, or when a listed
title is no longer in the showcase source.

## Iced (`iced-showcase`)

| Adapter | Example |
| --- | --- |
| `theme` projection | `theme.tokens` fixture section |
| `chrome` | `chrome.shell` fixture section |
| `dialog` | `dialog.basic` fixture section |
| `tabs` | `component adapters` gallery |
| `tree` | `component adapters` gallery |
| `listbox` | `component adapters` gallery |
| `menu` | `component adapters` gallery |
| `date_picker` | `component adapters` gallery |
| `time_input` | `component adapters` gallery |
| `input` | event normalizer with no view; recorded in the gallery text |

The adapter gallery is a UI example only. It adds no row to `iced_fixture_coverage`, no visual capture, and no evidence receipt; the fixture inventory and `docs/generated/iced` artifacts are unchanged.
