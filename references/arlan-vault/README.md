# Arlan Vault reference snapshot

This directory is a source-reference extraction of [arlan.me/vault](https://arlan.me/vault),
fetched at `2026-08-07T02:22:02Z` before any Rats ports were written.

- Entries: 39
- Detail pages with directly published source: 16
- License stated by upstream: MIT (the site says “MIT → free to copy”)
- Author identified by upstream metadata: Arlan Marat

Each `entries/<slug>/` directory can contain:

- `prompt.md`: upstream's complete implementation prompt;
- `upstream.md`: upstream's detail-page article and code listing;
- `source/`: source files extracted without semantic changes.

The extractor splits fenced source blocks into files, but preserves every original prompt.
Media, fonts, Next.js bundles, and binary assets are **not vendored**. Their discovered URLs
are inventoried in `manifest.json`; some may have separate third-party rights.

Regenerate from the repository root with:

```sh
tools/scrape-arlan-vault.pl
```

`CHECKSUMS.sha256` covers the extracted snapshot except itself. This is reference material,
not compiled workspace code and not yet a claim of Rats feature parity.
