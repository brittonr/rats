# Mounted rich-navigation conformance

This note records the mounted-browser evidence for three Meteorite interaction
families: the navigation rail (#20), the read-only dependency graph (#24), and
board/list selection with move requests (#25). It does not claim application
adoption, screen-reader usability, or route/persistence ownership.

The scenarios run against `meteorite.chromium-linux` through the pinned Chrome
for Testing binary in `tools/browser-accessibility-harness`. Receipt fields are
bounded facts; no DOM snapshots, timings, paths, or process identifiers enter
the receipt.

## Receipt keys

| Key | Schema |
| --- | --- |
| `mounted_navigation_rail` | `rats.navigation-rail.browser.v1` |
| `mounted_dependency_graph` | `rats.dependency-graph.browser.v1` |
| `mounted_board` | `rats.board.browser.v1` |

## Navigation rail: `navigation-rail.compact-drawer-independent.v1`

Fixture: `met-widgets/src/mounted_navigation_rail.rs`, mounting two independent
`met_layout::NavigationRail` instances.

Covered facts:

- Compact presentation keeps a usable icon and non-empty accessible name for
  every link, with real `href` values and `aria-current="page"` on exactly the
  caller-supplied current route.
- Focus enters the rail, expands it, and does not change accepted pin/drawer
  props or emit a pin intent. An explicitly changed `pinned` prop is reflected
  without a callback. Pin requests leave focus inside the rail.
- Rail-to-drawer switching retains the accepted route, exposes exactly one link
  per route identity, has no duplicate `href`s, and contains no visible/hidden
  tabbable duplicate targets.
- Escape and backdrop activation close the drawer and restore focus to the
  opener that requested it. Opening and closing instance B leaves instance A
  and its focus untouched.
- A capture-phase listener observes both an unmodified anchor click and a
  ctrl-modified anchor click; both keep the native link and the modified click
  does not activate the fixture's accepted route. Href resolution and
  hash-history back/forward preserve the mounted rail and accepted current
  route.
- Wide and narrow viewports, a long label, hover enter/leave, and
  `prefers-reduced-motion: reduce` are exercised. The fixture's local styles
  remove its rail width transition under reduce.

Finding fixed during this work: focusing a drawer caused a re-render that ran
the focus-entry effect again and overwrote the stored restore target with the
drawer itself. The effect now stores the previous element only when no restore
target is already retained.

## Dependency graph: `dependency-graph.dag-diagnostics-stale-selection.v1`

Fixture: `met-widgets/src/mounted_dependency_graph.rs`, mounting the production
`DependencyGraph` with caller-owned selection.

Covered facts:

- Linear, branching, merging, disconnected, and empty DAG cohorts preserve
  caller node identities, declared ranks, and bounded canvas or list layouts.
- Unavailable topology, duplicate node identities, duplicate edges, dangling
  endpoints, cycles, and bounded projections produce explicit diagnostics. The
  fallback list remains usable and never fabricates edges. Omitted nodes and
  edges are reported, and long labels truncate on a character boundary.
- List rows expose predecessor and successor relationships without reading SVG
  paths, and every retained node has a keyboard-focusable control.
- Keyboard navigation and pointer selection emit the same
  generation-and-node-bound `DependencyIntent`; the accepted `selected` prop
  changes only on an explicit accept action.
- Removing the selected node during a refresh leaves no node pressed and no
  replacement inherits the selection. A pending gesture from the old generation
  is rejected by `DependencyIntent::applies_to_generation`, and a fresh gesture
  against the replacement generation can select the replacement identity.
- Graph-mode edges and positioned nodes stay within declared bounds. Dark,
  narrow, reduced-motion, and long-label presentations are exercised.

## Board: `board.selection-move-drag-ime.v1`

Fixture: `met-widgets/src/mounted_board.rs`, mounting the production `BoardView`
plus a caller-owned compact list projection over the same snapshot.

Covered facts:

- Selected IDs survive equivalent reordered/filtered snapshots and return when
  the identity reappears; a filtered or removed selected ID is reported through
  `visible_selection` instead of being silently replaced.
- Pointer destination choice and keyboard Move (focus, Enter, destination,
  Enter) produce the same generation, source lane, and destination. Lane
  membership does not change until the caller accepts a request.
- A synthetic drag/drop emits exactly the same request shape as the pointer
  chooser for the same item; no duplicate request is emitted.
- Disabled destinations expose their reason, and a display-only lane rejects a
  drop with a notice and no request.
- Escape, drag cancellation, rejection, and unmount clear drag markers and
  notices without emitting requests. Replacing the snapshot mid-drag discards
  the old request and reports the stale generation.
- Range selection over the declared visible order coexists with checkbox
  toggles, host links and inputs. Escape during IME composition does not clear
  drag state; Escape after composition ends does.
- Empty, bounded, long-label, pending/unknown, narrow, and keyboard-only cases
  are exercised.

## Non-claims

- Browser automation delivery, not hardware input, screen-reader behavior, or
  assistive-technology action delivery.
- Copy-link evidence is `href` retention and absolute resolution, not the
  operating-system clipboard. Back/forward evidence is hash-history navigation
  while the fixture stays mounted, not a framework router.
- Drag evidence uses synthetic `DragEvent` delivery; it is not an operating
  system drag session. Reduced-motion evidence is the fixture's computed
  transition under emulated media, not an OS accessibility setting.
- No application route registry, preference persistence, workflow validation,
  execution status, permission decision, persistence, network request, or
  canonical lane mutation is claimed or performed by these fixtures.
