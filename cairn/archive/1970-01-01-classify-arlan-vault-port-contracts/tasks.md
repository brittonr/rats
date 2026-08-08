## Phase 1: Snapshot and source audit

- [x] [serial] r[arlan_vault_port_catalog.snapshot] Validate the extracted manifest, all 39 prompt directories, 125 source files, checksums, upstream routes, MIT indication, and the 20 currently inventoried non-vendored asset URLs; fail on drift instead of refreshing implicitly.
- [x] [parallel] r[arlan_vault_port_catalog.source_adoption] Generate the per-source adoption table with reference checksum, target disposition, adaptation class, notice requirement, and separate asset-rights status.
- [x] [parallel] r[arlan_vault_port_catalog.source_adoption.scenario] Add malformed audit fixtures for missing source checksums, copied regions without notices, unknown adaptation classes, and assets incorrectly marked covered by the source license.

## Phase 2: Port catalog and ownership

- [x] [serial] r[arlan_vault_port_catalog.roster] Add stable port IDs and the exact 18/12/9 batch partition for every extracted slug.
- [x] [parallel] r[arlan_vault_port_catalog.roster.scenario] Reject missing, duplicate, unknown, cross-batch, and newly discovered unclassified entries deterministically.
- [x] [serial] r[arlan_vault_port_catalog.contract] Record bounded semantic inputs, state, explicit time/seed, pointer intents, resources, capabilities, reduced-motion policy, renderer degradation, owners, and evidence targets for every row.
- [x] [parallel] r[arlan_vault_port_catalog.contract.scenario] Prove the shared catalog contains no DOM, Canvas, WebGL, CSS, SVG, Ratatui, terminal, filesystem, media handle, clock, RNG, callback, executor, or downstream application type.
- [x] [serial] r[arlan_vault_port_catalog.scene_boundary] Record effect-specific projection rules and the prohibition on promoting the deferred generic scene intent through this program.
- [x] [parallel] r[arlan_vault_port_catalog.scene_boundary.scenario] Reject an open property bag, arbitrary renderer command, opaque resource handle, mutable scene authority, or claim that Ratzilla is an independent second graphics consumer.

## Phase 3: Rollout and evidence policy

- [x] [serial] r[arlan_vault_port_catalog.evidence] Define per-renderer support/evidence states that keep unsupported, approximated, semantic-only, compile-only, snapshot, and direct runtime evidence distinct.
- [x] [parallel] r[arlan_vault_port_catalog.evidence.scenario] Reject complete support without exact target/fixture/artifact/runtime evidence and reject a terminal approximation presented as exact browser visual parity.
- [x] [serial] r[arlan_vault_port_catalog.verification] Publish `docs/arlan-vault-port-plan.md`, generated catalog/audit tables, dependent-change graph, focused validation profile, and Cairn gate evidence.

## Drain closeout

The immutable reference snapshot is checked by `tools/check-arlan-vault-port-catalog.sh`.
The typed Ratcore catalog covers all 39 entries and validates the 18/12/9 batch
partition; generated source adoption and evidence tables cover 125 source files
and keep the 20 asset URLs separate. `docs/arlan-vault-port-plan.md` records
ownership, scene defer, source notices, evidence grades, and the dependent
implementation graph. The catalog is accepted as a semantic contract only;
implementation batches must still provide their own defining behavior and
runtime evidence before claiming support.
