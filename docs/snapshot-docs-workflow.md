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
- a snapshot manifest entry for the renderer adapter (`subwayrat-typst` for Subwayrat, `meteorite-dom` for Meteorite, `iced-visual` for Iced);
- a present artifact whose BLAKE3 hash matches the manifest.

Unsupported renderers remain visible in the parity matrix with an explicit reason instead of requiring generated evidence.

## Iced evidence roles

Iced is a maintained family, and its visual adapter extends the maintained visual parity gate. The `iced.evidence` scope registers `iced-compile`, `iced-replay`, `iced-semantic`, `iced-native-smoke`, and `iced-visual` as five distinct adapters, and only `iced-visual` is a member of `snapshot-docs.visual`. `iced-showcase::evidence` validates each artifact against its role and rejects Iced semantic bytes if they are attached to `VisualSnapshot`. `iced-visual` produces PNG captures of the supported fixtures offscreen with the embedded font, bound to the exact target triple, Iced release, renderer, font identity, size, and BLAKE3 in `docs/generated/iced/visual-manifest.json`. The shared snapshot manifest embeds the three captures of the shared fixtures (`dialog.basic`, `chrome.shell`, `theme.tokens`) with the generator label `iced-visual-v1`, so the parity gate requires them for every supported Iced cell and the shared validator rejects an entry relabeled as the semantic adapter. The two workspace replay captures are checked only against the Iced manifest because they have no shared catalog row. Regenerate Iced captures with `iced-showcase --generate-evidence` from `x86_64-unknown-linux-gnu`, then regenerate the shared pages; validation never rewrites them. The checked native receipt proves one bounded Linux X11/Xvfb window/render/interaction path, not pixel output or platform accessibility. See `docs/iced-native-renderer.md`.
