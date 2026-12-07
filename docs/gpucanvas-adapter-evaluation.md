# Optional gpucanvas adapter qualification

## Decision

**Defer.** No gpucanvas, HTML-in-Canvas, React or GPU dependency is added, and the DOM renderer remains the only maintained Meteorite path. This is not a rejection of the idea: the upstream evidence needed to qualify it does not exist yet, so an adopt decision cannot be honest.

The required evidence is owned by [Graphics Lab](https://github.com/OnixResearch/graphics-lab) issues [#1](https://github.com/OnixResearch/graphics-lab/issues/1) (bounded runner and plain-DOM baseline), [#2](https://github.com/OnixResearch/graphics-lab/issues/2) (adapter correctness/freshness) and [#3](https://github.com/OnixResearch/graphics-lab/issues/3) (matched trials and report). On 2026-12-07 all three were open with no comments or linked reports at `OnixResearch/graphics-lab` commit `0e745a689d2a` (the repository contains the CPU oracle and protocol, not a browser result). That is the exact blocked cell: no report identity, adapter revision, browser cohort or workload envelope exists to qualify against.

The mounted Rats cell is separately blocked. The maintained browser evidence pins exact Chromium `149.0.7827.53` (`docs/performance-evidence.md`), while this host exposes Chromium `157.0.8103.38`. A 157 receipt cannot stand in for the pinned engine identity, so no mounted adapter measurement is recorded here.

## Named cohort

The first cohort, selected from the story inventory in [#12](https://github.com/brittonr/rats/issues/12) and [#14](https://github.com/brittonr/rats/issues/14), is:

| Story | Controlled facts to preserve |
| --- | --- |
| `runtime-evidence` | pointer/keyboard counters, selected tab, dialog open/close, rejected disabled action |
| `form-controls` | text input and invalid email |
| `data-table-basic` | snapshot generation, selection and scrolling |
| `tree` | controlled expansion and selection |
| `searchable-select` | query, open state and selected option |
| `theme-switch` | dark/light theme and reduced-motion preference |

These are existing Meteorite demos identified by the `data-met-showcase-id="met-showcase"` marker. A later adapter run must bind the exact `met-showcase` build/bundle identity; this record does not claim one.

## Candidate source

The inspected candidate remains gpucanvas revision `338a88d390dfa68ad10e43625d5fbf179f37c38e` (MIT). No source is vendored or copied. A future adapter must record the selected revision, license notice and any reused regions before it is considered.

## Qualification cells

`docs/generated/gpucanvas-qualification/qualification.tsv` is the checked matrix. Adoption requires every `adopt-required` row to be `pass` with an exact evidence identity. Today only dependency isolation and source identification pass; the browser, correctness, freshness, lifecycle and mounted-consumer cells are missing or blocked.

## Boundaries

- No default-renderer change; separate follow-up review required even after a passing qualification.
- No public Ratcore scene, inspector, compositor or HTML/CSS engine contract.
- Normal builds, the DOM gallery and comparison mode must not require the GPU API, React, a service or private Rats source.
- Controlled state stays with the Meteorite parent; the adapter may paint it but may not duplicate or repair it.

## Validation

```bash
bash tools/check-gpucanvas-qualification.sh
```

The check validates the matrix/decision, refuses an adopt decision while required evidence is missing, and fails if a gpucanvas/React/GPU dependency enters the workspace.
