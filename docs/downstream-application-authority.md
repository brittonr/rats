# Downstream application authority boundary

## Claim and scope

Rats supplies reusable pure component logic and renderer adapters. It does not automatically own an application's canonical objects, protocol, persistence, policy, processes, transport, or effects. The governing rule is owner-relative: every mutable domain has exactly one canonical writer and final validator/effect owner.

A standalone application may explicitly choose a bounded Ratcore model as its sole canonical model. An application that already receives canonical state from a daemon or service instead consumes Rats as controlled component behavior through a one-way frontend adapter. Equal labels, strings, or integers do not merge those authority domains.

This is an architecture contract, not a Tile support promise, plugin ABI, universal component trait, or general application protocol.

## Pinned Tile inventory

Tile is the concrete audited consumer at clean Git revision `62df72ca1ebbb33d96ca3c2714efed15054afe99`. Repository-owned Tile code is `AGPL-3.0-or-later`; it is reviewed only as external consumer evidence and no Tile code or type is copied into Rats.

At that revision, `crates/tile-tui/Cargo.toml` directly consumes exactly these Rats frontend crates through sibling paths:

- `rat-chrome`;
- `rat-keymap`;
- `rat-leaderkey`;
- `rat-scrolltile`;
- `rat-widgets`.

The same frontend depends on Tile's own `tile-core`, `tile-desktop-contract`, and `tile-protocol`. A complete `tile-tui` render snapshot therefore does not transfer canonical authority into the frontend or Rats. The checked inventory is `docs/generated/downstream-authority/tile-inventory.tsv`.

| Fact | Canonical owner at the pinned revision | Rats relationship |
| --- | --- | --- |
| Session, tab, pane, buffer/resource, stable view, and workspace identity | `tile-core` | May be adapted to caller IDs or component-local IDs; Rats does not allocate, retire, repair, or persist them. |
| Workspace and object generations/revisions | `tile-core` and `tile-protocol` | Must accompany mappings and be revalidated before command translation. |
| Workspace/view domain state | Tile core/daemon | Enters a frontend as a fresh accepted snapshot. A render cache is not canonical state. |
| Commands, events, wire revisions, outcomes | `tile-protocol` and daemon handlers | Rats intents are translated only at the downstream edge; reusable Rats does not define Tile DTOs. |
| Persistence, restart recovery, PTYs, tasks, jobs, managed agents | `tile-daemon` and its runtime services | Rats can display supplied status and emit requests but cannot restore continuity or run effects. |
| Remote routes, snapshots, capability/delegation and delivery | `tile-transport` plus daemon admission | Endpoint, wire, route, and capability authority stays outside Rats. |
| Workspace focus, reveal, input ownership, capture and protected recovery | Tile core/protocol/daemon and host policy | Component focus and key normalization remain local presentation/request behavior. |
| Accessibility reading context and assistive action policy | Tile application/platform policy; broader presentation remains planned at the pinned revision | Rats semantic trees are controlled projections, not publication or assistive-action authority. |
| Diagnostics, privacy/redaction, authorization and effects | The Tile domain owner and effect shell | Rats renders caller-supplied bounded facts and local diagnostics only. |

Tile's own documentation marks the whole product experimental and scopes narrower readiness separately. A source compile cannot expand those claims.

## Generic authority matrix

`docs/generated/downstream-authority/authority-matrix.tsv` covers standalone Rats-owned state, renderer-controlled facts, application-owned effects, controlled components, and externally authoritative services. Its required flow is:

```text
fresh downstream snapshot/event
  -> downstream-owned frontend adapter
  -> Rats component model/projection input
  -> pure Rats transition
  -> typed Rats intent/request
  -> downstream adapter attaches current object IDs, revision, provenance,
     capabilities, policy and authorization context
  -> downstream command validation/effect owner
  -> typed outcome and fresh snapshot back into the component
```

Snapshots move inward. Projections stay local. Intents move outward. Commands exist only after current downstream validation. Outcomes and refresh snapshots return inward. A proposal fails review when two layers can canonically persist, repair, focus, authorize, or mutate the same object, or when no final validator/effect owner is named.

## Identity and generation

Reusable collections should preserve caller-owned IDs through generic values when that remains ergonomic. A family may instead use a nominal component-local ID with an explicit frontend mapping. That mapping must be bounded, scoped to an accepted snapshot, one-directional, and joined to the downstream generation/revision.

A component-local `ViewId("11")` is not Tile's `ViewId(11)`, just as a Rats action ID is not a Tile action identity. Display or backing equality grants no conversion. Rats cannot allocate, retire, persist, repair, rebind, or infer continuity for an external object. Restart invalidates ephemeral maps until a fresh downstream snapshot is accepted.

`tools/downstream-authority-examples.rs` demonstrates separate nominal IDs, a bounded mapping, typed component intents, current-revision translation, and capability/authorization rejection. The validation rail also compiles a negative assignment proving equal backing values do not make the two ID types interchangeable.

## Intents, actions, and generated surfaces

Rats reducers may emit selection proposals and activation, focus, dismiss, navigation, inspection, or recovery requests. They are not downstream commands. Semantic exposure, pointer/key routing, generated component IR, command palettes, accessibility nodes, and inspection rows cannot retain downstream callbacks or execute effects directly.

A downstream adapter must look up the current target and attach current revisions, source/cause, capabilities, policy and authorization. Stale, missing, disabled, hidden, malformed, unsupported, or contextually blocked requests remain diagnostics. Only the downstream owner commits a command. Renderer handlers normalize physical input and dispatch logical messages; they do not select application authority.

## Focus, input, recovery, and accessibility

Rats may own roving focus inside a component, modal traversal/restoration, semantic projection, and controlled navigation state. Those facts do not directly move application workspace focus or host seat focus, reveal a private object, claim attention, clear global input capture, disable protected recovery bindings, mutate an accessibility reading context, or deliver an assistive action.

The downstream application receives a request and applies current revision, capture, privacy, focus-steal, recovery and platform policy. Browser accessibility-tree presence and local physical focus remain separate evidence from application or assistive-platform action authority.

## Persistence and diagnostics

A frontend over external state does not shadow-persist workspaces, views, action catalogs, keymaps, focus, process/job state, revisions, recovery records, or protocol objects. Restart begins by obtaining a fresh downstream snapshot. Local bytes never fabricate external continuity.

Explicitly frontend-local preferences may be persisted only with a named application-shell owner, bounded payload, reset/conflict policy, and a permitted association to a stable external ID. Such preferences cannot repair or recreate the external object.

Rats may produce component-local diagnostics and display caller-supplied bounded, redacted facts. It does not independently poll private daemon state, derive canonical frame/worker/pipeline/process counters, convert diagnostics into state, or authorize repair/effects from diagnostic presence.

## Dependency boundary

`ratcore` and `iced-widgets` are also checked against the in-repository Folio
application. Folio owns EPUB parsing, text layout, narration, audio, library
persistence, SAF/folder I/O, and the Android lifecycle; reusable Rats code may
not name `folio_engine`/`folio_reader` or declare a `folio-engine`/`folio-reader`
dependency. `cargo xtask check downstream-authority` scans both reusable trees
and fails with the offending file and downstream type. Folio consumes shared
projections by path and commits its own state and effects.

Ratcore and reusable default packages must remain free of Tile/downstream crates, protocol/storage/effect DTOs, sibling paths, generated downstream targets, environment discovery and build-time downstream requirements. Adaptation belongs in the downstream repository's frontend edge. Normal metadata and workspace profiles pass with no Tile checkout, network, process, or downstream tool.

An optional compile check is permitted only when `TILE_SOURCE` explicitly names a clean checkout at the exact pinned revision and its sibling Rats path resolves to this checkout. `tools/check-tile-compatibility.sh` uses an external target directory, records pre/post Git state, runs `cargo check --locked -p tile-tui`, and publishes only the bounded compile-class receipt.

Absent source, a dirty or wrong revision, path mismatch, unavailable toolchain, failed compile, skipped run, or checkout mutation is non-passing. Success means only that the named `tile-tui` source revision compiled against this Rats checkout. It is not runtime, semantic, authority, security, accessibility, release, product-support, or other-revision evidence.

The closeout attempt selected the clean pinned checkout and failed closed because Tile's checked `Cargo.lock` requires an update while the convention requires `--locked`. The source remained clean and unchanged. `docs/generated/downstream-authority/tile-compatibility-blocker.txt` records this non-passing result; there is intentionally no passing compatibility receipt.

## Review gate for future Cairns

Any Cairn adding shared identity/state, persistence, action/focus/input/recovery authority, accessibility navigation, diagnostics/inspection, generated component shapes, jobs/processes, or protocol-like records must answer:

1. Can a downstream caller already own this domain?
2. Which layer is the sole canonical writer and final validator/effect owner?
3. What fresh snapshot and generation enter the adapter?
4. Which Rats output is only a proposal or request?
5. Where are current identity, revision, provenance, capability and authorization attached?
6. What cannot be persisted, repaired, inferred, polled or executed locally?
7. Which renderer/platform facts and stronger support claims remain separate?
8. Does ordinary metadata still work without any downstream checkout?

An explicit standalone application that selects Ratcore as sole authority can answer accordingly. Renderer geometry/lifecycle, application persistence/effects, and unsupported platform claims still remain in their established layers.

## Closeout evidence

The accepted contract is `.cairn/specs/downstream-application-authority/spec.md`; completed proposal/design/tasks are archived at `.cairn/archive/2026-08-02-codify-downstream-application-authority-boundaries/`.

`./tools/check-workspace.sh downstream-authority`, `metadata`, `hygiene`, and the updated maintained `all` aggregate pass. The profile runs two positive/stale/capability/authorization example tests, a compiler-rejected nominal-ID assignment, six forbidden dependency/DTO/callback/persistence seeds, an ambiguous-owner matrix seed, checked inventory/matrix/receipt freshness, downstream-free metadata, and ordinary Ratcore/Subwayrat/Meteorite package checks. The plain example also passes `rustc -D warnings`.

The explicit optional profile fails with exit 65 when `TILE_SOURCE` is absent. Against the clean pinned Tile source it fails with Cargo exit 101 because `cargo check --locked -p tile-tui` would require changing Tile's lockfile; pre/post Git state remains clean. This is recorded as a blocker, not compatibility evidence.

Fail-closed root `quality` still reports the existing workspace set of stable Octet IDs absent from `tools/octet-baseline-stable-ids.txt`; it names no downstream-authority source path and no baseline or lint policy changes here. Strict Cairn validation passed before and after semantic sync/archive with no issues or findings.

## Validation

Run the standalone boundary rail:

```bash
./tools/check-workspace.sh downstream-authority
```

Optionally run the pinned consumer compile:

```bash
TILE_SOURCE=/absolute/path/to/clean/tile \
  ./tools/check-workspace.sh downstream-authority-compat
```

The first profile validates inventory/matrix shape, positive and compile-fail examples, seeded forbidden imports/persistence/callback/authority rows, dependency/source boundaries, normal metadata and package builds, and checked artifact freshness without consulting Tile. The second profile is never part of maintained `all` and cannot silently skip.
