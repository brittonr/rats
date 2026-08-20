# Reusable Host Effects Isolation Specification

## Purpose

Separates reusable component behavior from ambient clipboard, terminal, filesystem, persistence, and clock effects while preserving application and downstream authority.

## ADDED Requirements

### Requirement: Reusable host operations use typed data boundaries

r[reusable_host_effects.contracts] Reusable component paths MUST consume caller-supplied snapshots, capability facts, content, or observed time and emit feature-specific typed intents, diagnostics, and outcomes without storing callbacks, handles, executors, backend objects, or host resources in component state.

#### Scenario: Effect outcome returns through a later message

r[reusable_host_effects.contracts.scenario]
- GIVEN a pure transition emits a host request
- WHEN an application adapter accepts, rejects, or fails the operation
- THEN the result MUST return as typed data through the owning application transition and MUST NOT mutate the component directly from the adapter.

### Requirement: Selection clipboard behavior is shell-owned

r[reusable_host_effects.clipboard] Selection logic MUST produce a bounded clipboard request without reading environment variables, launching processes, choosing OSC 52/native mechanisms, or writing process output; the shell or a named terminal adapter MUST own capability selection and execution.

#### Scenario: Missing clipboard capability produces no hidden fallback

r[reusable_host_effects.clipboard.scenario]
- GIVEN selected text is non-empty but system clipboard and OSC 52 capabilities are unavailable or denied
- WHEN copy is requested
- THEN the component MUST receive an explicit unsupported or denied outcome and MUST NOT probe Wayland, spawn `wl-copy`, write stdout, or claim success.

### Requirement: Terminal-image defaults do not acquire host resources

r[reusable_host_effects.terminal_image] `rat-image` default reusable APIs MUST retain finite checked preparation while process-environment detection, controlling-terminal acquisition, and implicit writer selection are confined to an app-shell or explicitly target-scoped adapter surface; supplied-writer execution MUST preserve the existing typed no-validation-after-write contract.

#### Scenario: Windows or browser use does not evaluate `/dev/tty`

r[reusable_host_effects.terminal_image.scenario]
- GIVEN a caller uses image admission or preparation on a non-Unix or browser target
- WHEN the default reusable API is built or run
- THEN no `/dev/tty` path, terminal environment read, or implicit stdout fallback MUST be required, and unavailable host writing MUST remain a separate typed outcome.

### Requirement: Filesystem completion and diffing consume supplied facts

r[reusable_host_effects.filesystem] Reusable path completion MUST operate on a structured query and caller-supplied directory-entry snapshot, and reusable diff construction MUST operate on supplied labels and content; directory parsing, `Path`/`OsString` authority, separator policy, file reads, current directory, and permission handling MUST remain application-adapter concerns.

#### Scenario: Host path syntax is not fabricated by the widget

r[reusable_host_effects.filesystem.scenario]
- GIVEN a shell supplies entries for Windows, Unix, a browser virtual filesystem, or a downstream resource namespace
- WHEN completion candidates are projected
- THEN the widget MUST use supplied insertion/display facts and MUST NOT concatenate `/`, assume case sensitivity, discard opaque identity, change process current directory, or infer file existence.

### Requirement: Command history persistence is application-owned and non-default

r[reusable_host_effects.history] Command-history navigation and bounded entries MUST remain in-memory by default; encoding MAY remain pure, but storage paths, directory creation, reads, writes, retention, privacy, export/delete, and error policy MUST be owned by a named application persistence adapter with typed outcomes.

#### Scenario: Persistence failure is not silently converted to empty history

r[reusable_host_effects.history.scenario]
- GIVEN a history load encounters missing, denied, malformed, future, or I/O-failed storage
- WHEN the adapter reports the result
- THEN those cases MUST remain distinguishable, accepted in-memory history MUST not be overwritten implicitly, and reusable defaults MUST perform no filesystem operation.

### Requirement: Reusable notification timing is explicitly supplied

r[reusable_host_effects.time] Notification creation, expiry, and tick transitions MUST accept an explicit caller-owned observed timeline or elapsed duration, while clock reads, timer scheduling, suspension policy, and wall-clock conversion remain renderer/application-shell concerns.

#### Scenario: Deterministic expiry uses the supplied observation

r[reusable_host_effects.time.scenario]
- GIVEN identical notification state and identical supplied observation values
- WHEN expiry is evaluated on native and browser adapters
- THEN the accepted state and diagnostics MUST match without reading `Instant::now`, browser globals, wall time, timezone, or process environment inside reusable logic.

### Requirement: Reusable default features are side-effect free

r[reusable_host_effects.defaults] The default feature set of every affected reusable crate MUST exclude native filesystem persistence, environment discovery, process launch, controlling-terminal acquisition, browser-global access, and backend-specific effect execution; compatibility adapters MUST be explicit and MUST NOT be activated transitively by unrelated reusable consumers.

#### Scenario: Feature unification cannot hide a host edge

r[reusable_host_effects.defaults.scenario]
- GIVEN an application enables a native adapter elsewhere in the dependency graph
- WHEN a reusable package is inspected and built for its portable profile
- THEN its canonical APIs and ownership MUST remain data-only, and validation MUST reject a backend feature that silently changes reusable transition behavior.

### Requirement: External authority remains outside reusable effects

r[reusable_host_effects.authority] Rats requests MUST NOT authorize filesystem, clipboard, persistence, terminal, process, or downstream resource effects; the current application owner MUST attach identity, revision, capability, privacy, policy, and authorization before execution and return a fresh outcome or snapshot.

#### Scenario: Equal display path does not grant resource authority

r[reusable_host_effects.authority.scenario]
- GIVEN a completion or diff row displays text equal to a downstream path or resource label
- WHEN activation is requested
- THEN Rats MUST NOT read, persist, repair, or mutate that resource from display equality, and only the downstream adapter MAY resolve the current canonical object.

### Requirement: Host-effect isolation is verified across portable profiles

r[reusable_host_effects.verification] Closeout MUST include default-feature dependency checks, forbidden-source checks, pure positive/negative tests, native adapter tests, WASM compilation for web-consumed crates, compatibility migration evidence, and exact non-claims for mechanisms without direct runtime evidence.

#### Scenario: Compilation alone does not prove host mechanism support

r[reusable_host_effects.verification.scenario]
- GIVEN clipboard, terminal writer, path, persistence, or clock adapters compile for a target
- WHEN evidence is summarized
- THEN compile support MAY be recorded but runtime mechanism support MUST remain missing or partial until direct target-scoped execution evidence exists.
