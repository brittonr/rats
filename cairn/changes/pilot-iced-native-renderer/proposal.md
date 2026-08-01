## Why

Rats currently proves shared behavior through a terminal-cell stack and a DOM/CSS stack. Meteorite can serve desktop applications through web technology, but the workspace has no native retained-widget/GPU renderer that does not rely on a terminal or WebView. An Iced target would fill that surface gap and provide a stronger test of Ratcore's renderer-neutral models, reducers, theme semantics, action projections, and pointer routing.

A full third component library would create substantial framework, graphics, platform, compile-time, accessibility, and maintenance cost before reuse is proven. The first change should therefore be an opt-in `iced-native` pilot with a bounded fixture and replay slice, explicit evidence, and a promotion decision rather than an immediate parity promise.

## What Changes

- Audit and pin a compatible `iced` release, selected native backend/features, Rust/MSRV compatibility, license, dependency impact, and supported first platform before adding it to the workspace.
- Add an experimental `iced` renderer family and `iced-native` target through the policy introduced by `generalize-renderer-target-policy`.
- Add a private/experimental `iced-showcase` package under a dedicated `iced/` stack directory; keep adapter modules local until reuse justifies public crates.
- Render the shared `theme.tokens` and `chrome.shell` fixtures and a shared workspace-shell replay projection through Iced-owned widgets and layout.
- Normalize selected Iced keyboard, pointer, wheel, resize, focus, and window-close messages into existing Ratcore inputs, with checked coordinate conversion and deterministic unsupported diagnostics.
- Project shared theme roles into Iced-owned theme/style values without exposing Iced types from Ratcore.
- Replay the existing workspace-shell positive and negative scripts through the Iced adapter and compare authoritative state, effects, diagnostics, and BLAKE3 evidence with existing renderer-neutral outcomes.
- Add a native launch/render smoke that exits deterministically after proving the selected fixtures mount and process a bounded interaction; keep unavailable platforms and backend limitations visible.
- Publish pilot parity rows and record a promote, defer, or remove decision. Promotion to a maintained/public Iced stack requires a follow-up Cairn.

## Out of Scope

- Porting all Subwayrat widgets or Meteorite components, claiming full feature parity, or publishing a stable Iced component API.
- Replacing Meteorite desktop/web support, embedding Ratatui in Iced, or implementing Iced web/mobile targets.
- Adding `iced_term`, a PTY, terminal emulator, process service, persistence backend, or remote transport.
- Moving Iced `Element`, `Task`, `Subscription`, events, themes, windows, renderer state, graphics resources, or accessibility tree ownership into Ratcore.
- Introducing a universal cross-framework widget, renderer, application, or runtime trait.
- Treating semantic projection artifacts as pixel snapshots or compile success as native render proof.

## Impact

- **Files**: root workspace manifest/lockfile, a new `iced/crates/iced-showcase` package, Ratcore renderer registry consumers and Iced-specific adapter tests, workspace validation scripts/docs, renderer parity/fixture/theme/pointer/replay evidence, and Cairn specs.
- **Dependencies**: Iced and selected transitive window/graphics dependencies are confined to the new package and explicit validation profile; Ratcore, Subwayrat, Meteorite, and reusable default feature sets remain free of Iced.
- **Platforms**: the first maintained evidence target is the repository's native Linux host unless dependency audit selects and proves another bounded target; macOS, Windows, browser, and mobile remain unverified or unsupported with reasons.
- **Testing**: dependency/features audit, pure adapter tests, theme and fixture projections, positive/negative replay, invalid coordinates/buttons/modifiers, native compile and deterministic launch/render smoke, dependency-direction checks, focused quality checks, and Cairn gates.
- **Coordination**: this change depends on `generalize-renderer-target-policy`. The no-Iced decisions in the application-runtime and terminal-session Cairns remain true for Ratcore, Subwayrat, Dioxus bindings, and terminal integration; this dedicated package is the only approved Iced dependency surface.