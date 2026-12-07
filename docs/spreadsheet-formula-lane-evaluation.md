# S-expression rows and remote evaluators: formula-lane evaluation

## Decision

**Reject the remote-evaluator and URI-code lanes. Defer the S-expression row lane. Keep the existing local A1 engine and interaction reducer unchanged.**

No lane is admitted in this change. A "local A1 formulas only" outcome is the correct stopping point given the evidence:

- `rat-spreadsheet` parses only local infix A1 formulas; it has no S-expression reader, row-as-function address space, pending/remote value or asynchronous function callback.
- `CellValue` has no honest place for a pending, failed-asynchronously or remote result. Reusing the UI interaction reducer's `PendingKind` would mix presentation work with canonical cell values.
- The pinned Entangle prototype evaluates unsandboxed Clojure `eval`, does not implement `$N`/`$*`/`reduce`, and is GPL-2.0 while rats is MIT. It is a design reference only; no source is copied or vendored.
- Entangle's `$N` means the nth row's output. `org-compat` already uses `$N` for column N on the current row. The two meanings must never share a surface.

## Checked decision matrix

`docs/generated/spreadsheet-formula-lane/decision.tsv` records each proposal and its disposition:

| Proposal | Decision | Reason |
| --- | --- | --- |
| S-expression row-as-function lane | Defer | No named consumer; introduces a second formula language and address space; no pending model or auth/time bounds |
| Remote evaluator | Reject | Synchronous `FunctionRegistry`; no pending/error value; no authorization, timeout, retry or sandbox contract |
| URI-referenced Git/HTTP code | Reject | Would fetch and execute external code; fails the repository's fail-closed boundary |
| Entangle `$N` aliasing of org-compat `$N` | Reject | Row-output and column meanings would be ambiguous |
| Existing local A1 engine | Unchanged | Parser, AST, registry, evaluator, dependency graph and interaction reducer are not modified |

## Executable constraints

`subwayrat/crates/rat-spreadsheet/src/formula/lane_evaluation.rs` pins the current shape:

- S-expression and row-pipeline inputs (`(+ 1 2)`, `$1`, `$*`, `reduce`) do not parse as A1 formulas;
- `CellValue` has an exhaustive local-only match, so adding a pending/remote variant forces this decision to be revisited at compile time;
- custom functions remain synchronous `Fn(&[CellValue]) -> CellValue` and unknown names stay local errors.

The rail `tools/check-spreadsheet-formula-lane-evaluation.sh` runs the focused tests and checks that no async/network dependency entered `rat-spreadsheet`.

## If a lane is revisited

A future proposal must be a separate default-off design with:

- a distinct row-function syntax and address namespace that cannot collide with A1 or org `$N`;
- an explicit pending/failed/cancelled canonical value model and deterministic invalidation;
- a fail-closed sandbox for any remote evaluator, with authentication, time bounds, cancellation, retry and result-authority rules;
- no URI-fetched executable code;
- a named product consumer and measured need before touching the local engine.

## Validation

```bash
bash tools/check-spreadsheet-formula-lane-evaluation.sh
```
