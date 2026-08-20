## Phase 1: Inventory and failing evidence

- [x] [serial] r[application_runtime.retained_surface] Inventory showcase geometry, hit maps, focus, modal facts, capture, draw failure, resize, and input-routing owners.
- [x] [parallel] r[application_runtime.retained_surface.scenario] Classify retained renderer facts and reject component, callback, payload, effect, clock, terminal, and authoritative state.
- [x] [serial] r[application_runtime.retained_surface_verification] Record the pinned `ratcn` retained-surface reference, MIT terms, copied regions, and rejected runtime coupling.
- [x] [parallel] r[application_runtime.retained_surface_verification.scenario] Add failed-draw and stale-authority tests. Run them and record the decisive pre-change failures.

## Phase 2: Candidate and commit lifecycle

- [x] [serial] r[application_runtime.retained_surface_commit] Add candidate construction and commit only after draw and candidate validation succeed.
- [x] [parallel] r[application_runtime.retained_surface_commit.scenario] Simulate partial candidate construction followed by draw failure and prove the old surface remains active.
- [x] [serial] r[application_runtime.retained_surface_initial] Define typed behavior before the first successful draw.
- [x] [parallel] r[application_runtime.retained_surface_initial.scenario] Test startup key, pointer, paste, and resize input without a surface.
- [x] [serial] r[pointer_input_routing.retained_validation] Validate duplicate targets, bounds, z-order policy, modal roots, capture relationships, and diagnostic bounds.
- [x] [parallel] r[pointer_input_routing.retained_validation.scenario] Prove each invalid candidate preserves previous routing and reports the candidate fault.

## Phase 3: Generation and routing

- [x] [serial] r[application_runtime.retained_surface_generation] Attach surface generation and typed target facts to routed proposals.
- [x] [parallel] r[application_runtime.retained_surface_generation.scenario] Test replacement, resize, removed target, changed target, and stale generation rejection.
- [x] [serial] r[pointer_input_routing.retained_surface] Route normalized pointer input only through the committed hit map.
- [x] [parallel] r[pointer_input_routing.retained_surface.scenario] Prove partial candidate regions never receive input after a failed draw.
- [x] [serial] r[pointer_input_routing.retained_capture] Bind capture to target and surface generation, then cancel it after stale or removed-target replacement.
- [x] [parallel] r[pointer_input_routing.retained_capture.scenario] Prove a stale drag move or release cannot activate another region.

## Phase 4: Authority and pilot boundary

- [x] [serial] r[application_runtime.retained_surface_authority] Revalidate current action, context, target, revision, capability, and authorization after routing.
- [x] [parallel] r[application_runtime.retained_surface_authority.scenario] Test old visible enabled state against current disabled, stale, or unauthorized state with no effect.
- [x] [serial] r[application_runtime.retained_surface_boundary] Keep the one-pass implementation private to `rat-showcase` and add public-runtime absence checks.
- [x] [parallel] r[application_runtime.retained_surface_boundary.scenario] Record that pilot evidence does not promote Ratcore geometry, a component trait, or a shared executor.
- [x] [parallel] r[application_runtime.retained_surface_verification] Run showcase, Ratcore pointer, application runtime, modal dependency, authority, dependency, format, Clippy, and Cairn checks.
