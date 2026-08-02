# Snapshot docs workflow

Snapshot documentation is generated evidence from fixture metadata and renderer artifacts.

## Regenerate

1. Render supported Subwayrat fixtures through the `rat-typst` terminal renderer.
2. Render supported Meteorite fixtures through the DOM/CSS evidence adapter until a browser-backed renderer is approved.
3. Rebuild `docs/generated/snapshot-manifest.md` with BLAKE3 artifact hashes.
4. Regenerate component pages under `docs/generated/components/` from fixture states, controls, edge cases, snippets, and artifact references.

## Review

Review these changes together:

- fixture source changes;
- rendered artifacts;
- manifest entries, including fixture ID, renderer label, path, logical size, generator version, and BLAKE3 hash;
- generated component pages;
- validation output from the snapshot manifest checker.

Snapshot validation must report stale hashes, missing artifacts, duplicate IDs, unsupported renderers, and missing snippets without rewriting files implicitly.

## Parity gate

The parity manifest gate validates every supported row from the showcase fixture parity baseline. A supported renderer must have:

- a generated component page matching the row's documentation target;
- a snapshot manifest entry for the renderer adapter (`subwayrat-typst` for Subwayrat, `meteorite-dom` for Meteorite);
- a present artifact whose BLAKE3 hash matches the manifest.

Unsupported renderers remain visible in the parity matrix with an explicit reason instead of requiring generated evidence.

## Experimental Iced evidence roles

The Iced pilot does not extend the maintained visual parity gate. Its experimental policy scope registers `iced-compile`, `iced-replay`, `iced-semantic`, and `iced-native-smoke` as distinct adapters. `iced-showcase::evidence` validates each artifact against its role and rejects Iced semantic bytes if they are attached to `VisualSnapshot`. No Iced visual adapter is registered because the pilot has no reviewed framebuffer/window capture path. The checked native receipt proves one bounded Linux X11/Xvfb window/render/interaction path, not pixel output or platform accessibility. See `docs/iced-native-renderer.md`.
