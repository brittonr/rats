# Ratcore

Ratcore contains renderer-neutral, deterministic application logic shared by Subwayrat and Meteorite.

It does not own terminals, browsers, clocks, files, processes, executors, or downstream application authority. See [`../docs/ratcore-invariants.md`](../docs/ratcore-invariants.md) for the maintained boundaries and evidence.

## Publication status

Ratcore is `approved` for publication preparation and is **not published**.
The checked dossier is
[docs/ratcore-publication.md](https://github.com/brittonr/rats/blob/main/docs/ratcore-publication.md);
the written semver policy is
[SEMVER.md](https://github.com/brittonr/rats/blob/main/ratcore/SEMVER.md); the
changelog is [`CHANGELOG.md`](CHANGELOG.md).

`cargo xtask check ratcore-publication` verifies the package contents, the
checked public-API baseline, the declared release targets, and the owner
decision. Readiness is not publication: a `publish` decision at this version
must be recorded in
[docs/publication-decisions.tsv](https://github.com/brittonr/rats/blob/main/docs/publication-decisions.tsv)
before the inventory row may move to `published`, and no automated job runs
`cargo publish`.

## Release targets

r[ratcore.targets]

The block below declares only exact targets whose `pure-core` cells are
`Supported` at the release source hash
`afd1dbc6f17ec24c96884ce0b41b9d9677a09298`. Both declared targets pass; the
Windows and macOS cells are still `missing`, so `cargo xtask matrix check
--require-fresh pure-core` reports those cells missing and readiness stays
blocked. Declare a target here only after its exact cell receipts are
refreshed.

```targets
wasm32-unknown-unknown
x86_64-unknown-linux-gnu
```
