# Snapshot docs workflow

Snapshot documentation is generated evidence from fixture metadata and renderer artifacts.

## Regenerate

1. Render supported Subwayrat fixtures through the `rat-typst` terminal renderer.
2. Render supported Meteorite fixtures through the DOM/CSS evidence adapter until a browser-backed renderer is approved.
3. Rebuild snapshot manifests with BLAKE3 artifact hashes.
4. Regenerate component pages from fixture states, controls, edge cases, snippets, and artifact references.

## Review

Review these changes together:

- fixture source changes;
- rendered artifacts;
- manifest entries, including fixture ID, renderer label, path, logical size, generator version, and BLAKE3 hash;
- generated component pages;
- validation output from the snapshot manifest checker.

Snapshot validation must report stale hashes, missing artifacts, duplicate IDs, unsupported renderers, and missing snippets without rewriting files implicitly.
