# Mounted tabs conformance

This profile closes the maintained tabs **mounted focus** evidence gap without
creating a generic component harness. Ratcore still owns accepted tabs identity,
controlled selection, roving focus, reduction, projection, semantics, and stable
diagnostics. Meteorite owns DOM focus and browser lifecycle. Subwayrat owns
Crossterm input, Ratatui presentation, and terminal lifecycle. The focused
caller is the only selection committer.

## Source adoption

The testing discipline was independently adapted from `marc2332/freya` revision
`e4d1b0df75db17206717fc697652c134fff59365`, MIT, specifically
`crates/freya-testing/src/lib.rs`: mount a production component, deliver real
renderer events, settle on explicit state, observe bounded facts, and clean up.
No Freya source or test region was copied. Freya, `freya-testing`, Skia, Torin,
Ragnarok, AccessKit node types, its runner, arbitrary matcher/downcast queries,
its event channel, and its timing/polling control flow were rejected. No Freya
crate enters Cargo metadata or a Rats dependency graph.

## Pre-change baseline

The accepted pre-change semantic adapter receipt is
`docs/generated/headless/tabs-adapter-receipt.txt` (Git object
`351e1c4ef504674f62d996c2e319e14b360d4fe7`). It proves byte-identical shared
transitions and semantic identity only. The reviewed production surfaces were:

| Role | Path | Pre-change Git object |
| --- | --- | --- |
| accepted model | `ratcore/src/headless/selection/model.rs` | `461bba538db1875bcd634d8ff457ccfdbbdccd26` |
| reducer | `ratcore/src/headless/selection/reducer.rs` | `54c96aded6b010cf19d759ffe6d9546dfad044d8` |
| projection/semantics | `ratcore/src/headless/selection/output.rs` | `acfc4fb79f51881450cc284f6989e17ad6bc067b` |
| Meteorite adapter | `meteorite/crates/met-widgets/src/tabs/behavior.rs` | `02154184512e3f5c000428ff8466aecd8170e242` |
| Meteorite component | `meteorite/crates/met-widgets/src/tabs.rs` | `94ccb3b2b9ea8911cc85f6e3e79d515166073f3e` |
| Subwayrat adapter | `subwayrat/crates/rat-widgets/src/tab_bar/behavior.rs` | `495305bdcc894f016f50958607b569f722cb4e5b` |
| Subwayrat component | `subwayrat/crates/rat-widgets/src/tab_bar/view.rs` | `98f5f1fc40f33f9135a35ca9d429687ba0239721` |

At that baseline, semantic hashes, DOM projection records, Ratatui test buffers,
screenshots, and stale artifacts did not prove `document.activeElement`, concrete
Crossterm delivery, PTY rendering, or cleanup. They remain in their original
evidence classes.

## Closed scenarios and production path

`ratcore::headless_components::mounted_tabs_scenarios` defines the finite v1
manifest. Its checked projection is
[`mounted-tabs-scenarios.tsv`](generated/headless/mounted-tabs-scenarios.tsv).
The validator rejects duplicate/malformed IDs, excessive rows or steps, absent
mount/cleanup, and impossible objectives before a renderer starts. It contains
no generic component value, selector language, callback, property bag, public
driver trait, or arbitrary assertion/query API.

Both mounted fixtures construct the accepted catalog with disabled and hidden
rows, call the production `MeteoriteTabsAdapter` or `SubwayTabsAdapter`, consume
`TabsProjection`, and commit only an emitted `SelectionProposed`. Manual arrow
movement preserves caller selection until Enter. Pointer order is focus,
proposal, then explicit commit. Invalid input preserves generation, selected
identity, and focused identity.

## Direct target receipts

### Meteorite Chromium

`docs/generated/accessibility/browser-runtime-receipt.json` now contains the
`body.mounted_tabs` receipt. The focused Dioxus WASM fixture receives CDP
keyboard and pointer events in Chromium `149.0.7827.53` (protocol `1.3`),
correlates `document.activeElement` through `data-mounted-tab-id`, proves
manual selection preservation, disabled/hidden skipping, exact transition
order, rejected-input preservation, unmount cleanup, and fresh remount. Two
runs normalize byte-for-byte. This is browser-automation delivery, not hardware
input, screen-reader operation, visual parity, or all-browser support.

### Subwayrat Linux PTY

[`mounted-tabs-subwayrat-pty-receipt.txt`](generated/headless/mounted-tabs-subwayrat-pty-receipt.txt)
is produced only when stdin and stdout are a real PTY. Concrete bytes become
Crossterm key events, pass through `SubwayTabsAdapter`, and render
`ProjectedTabBar` through Ratatui before a normalized receipt is written.
Regular-file execution fails without publishing a receipt. Two PTY runs are
byte-identical. Raw terminal input/output is discarded and never enters the
checked artifact. This exact Linux PTY path is not Windows/macOS, hardware
input, terminal-native accessibility, or visual parity evidence.

Both receipts contain only closed fixture IDs/statuses, generations, hashes,
and target/tool identities. Raw DOM/HTML/AX objects, terminal bytes,
screenshots, labels from outside the fixture, paths, environment, credentials,
handles, timestamps, process output, and unrestricted errors are excluded.
Explicit readiness, accepted generation, rendered-frame, and cleanup markers
are semantic or normalized success conditions; delays are finite external
failure bounds only.

## Boundaries and non-claims

Ratcore gained pure scenario/receipt values only. Browser/PTY/process/filesystem,
renderer, executor, clock, and platform mechanisms remain in focused fixture
shells or standalone tooling. Ordinary Ratcore, `met-widgets`, and `rat-widgets`
compilation does not require a running browser or PTY. Mounted focus observation
cannot authorize actions, execute effects, persist state, attach downstream
identity/revision/capability, repair externally authoritative state, or broaden
a renderer target.

Passing this profile advances only the exact maintained tabs focus/runtime cells
for Meteorite Chromium on Linux and Subwayrat Linux PTY. It does **not** claim
pixel/visual parity, screenshots, physical hardware, browser accessibility-tree
focus beyond the separately receipted AX profile, screen readers, assistive
actions, terminal-native accessibility, other browsers/OSes, unrelated
components, Iced/native renderer promotion, downstream integration, security,
release readiness, or whole-product support.

## Validation

```sh
./tools/check-workspace.sh mounted-tabs-policy
./tools/check-workspace.sh mounted-tabs-runtime
```

The policy profile is deterministic and checks closed data, package paths,
privacy, dependency boundaries, and checked receipt shapes. The runtime profile
additionally rebuilds and runs the exact Chromium fixture twice and the Linux
PTY fixture twice, rejects missing/non-PTY infrastructure, and compares fresh
normalized bytes with the checked receipts.
