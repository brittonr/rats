## Phase 1: Compatibility baseline and effect contracts

- [x] [serial] r[reusable_host_effects.contracts] Freeze current pure selection, image-preparation, completion, diff, history, and notification behavior and inventory all consumers of their effectful convenience APIs.
- [x] [serial] r[reusable_host_effects.contracts] Add bounded feature-specific request/snapshot/outcome contracts and application message return paths without callbacks, handles, executors, or a universal platform trait.
- [x] [parallel] r[reusable_host_effects.contracts.scenario] Test accepted, unsupported, denied, stale, malformed, failed, and capacity-pressure effects return through later messages and preserve previous component state on rejection.

## Phase 2: Clipboard and terminal host extraction

- [x] [serial] r[reusable_host_effects.clipboard] Replace canonical `rat-selection` direct copying with a bounded clipboard intent and move Wayland detection, `wl-copy`, OSC 52, stdout, and mechanism selection to a named app-shell/terminal adapter.
- [x] [parallel] r[reusable_host_effects.clipboard.scenario] Test empty/no-request, accepted, unsupported, denied, process-failed, writer-failed, and content-free diagnostic paths with no hidden fallback or false success.
- [x] [serial] r[reusable_host_effects.terminal_image] Move process environment discovery, `/dev/tty` acquisition, and implicit writer selection out of `rat-image` reusable defaults while preserving finite preparation and explicit supplied-writer outcomes.
- [x] [parallel] r[reusable_host_effects.terminal_image.scenario] Prove native, Windows-target, and WASM reusable builds do not require `/dev/tty` or ambient terminal facts and that rejected/unavailable writes preserve the hardened no-partial-validation behavior.

## Phase 3: Filesystem, persistence, and time extraction

- [x] [serial] r[reusable_host_effects.filesystem] Replace widget-owned path parsing/directory reads with bounded structured completion queries and directory snapshots carrying supplied display/insertion/eligibility and opaque lookup facts.
- [x] [parallel] r[reusable_host_effects.filesystem.scenario] Test Unix, Windows, browser-virtual, remote/opaque, case-policy, separator, denied, stale, non-Unicode/unrepresentable, deterministic-order, and no-current-directory-mutation cases.
- [x] [serial] r[reusable_host_effects.filesystem] Make supplied-content diff construction authoritative and move file identity, reads, encoding, permission, missing/deleted, and freshness handling to the caller adapter.
- [x] [parallel] r[reusable_host_effects.filesystem.scenario] Distinguish missing, deleted, denied, decode-failed, stale, unchanged, new, and modified supplied facts without treating every read failure as deletion.
- [x] [serial] r[reusable_host_effects.history] Disable command-history persistence from reusable defaults, retain bounded in-memory navigation/pure codec only as justified, and move storage/retention/privacy/error policy to a named application adapter.
- [x] [parallel] r[reusable_host_effects.history.scenario] Test missing, denied, malformed, future, duplicate/excessive, read/write/flush-failed, and explicit reset outcomes without silently replacing accepted history or adopting an undeclared persistence schema.
- [x] [serial] r[reusable_host_effects.time] Make explicit observed-time/elapsed notification APIs canonical and move clock reads, timer scheduling, suspension, and browser/native clock conversion to application shells.
- [x] [parallel] r[reusable_host_effects.time.scenario] Compare deterministic creation/expiry/tick transitions across supplied native/browser observations and reject ambient `now`, wall-time, timezone, or environment reads in reusable logic.

## Phase 4: Defaults, authority, and verification

- [x] [serial] r[reusable_host_effects.defaults] Update Cargo defaults/features and dependency direction so affected reusable profiles contain no native persistence, environment/process, terminal acquisition, browser-global, or backend effect execution and compatibility adapters are explicit.
- [x] [parallel] r[reusable_host_effects.defaults.scenario] Inspect default, no-default, native-adapter, and WASM feature graphs and prove Cargo feature unification cannot change canonical reusable transition ownership.
- [x] [serial] r[reusable_host_effects.authority] Document and enforce application/downstream ownership for canonical paths/resources, clipboard/privacy, persistence, terminal writers, capabilities, revisions, policy, authorization, and fresh outcomes.
- [x] [parallel] r[reusable_host_effects.authority.scenario] Add equal-display-label, stale mapping, missing capability, denied policy, and external resource seeds proving Rats does not read, repair, persist, or execute by identity coincidence.
- [x] [serial] r[reusable_host_effects.verification] Publish compatibility migrations and host-effect evidence; run affected package formatting/tests/lints, `rat-showcase`, WASM/subwayrat-web, default-feature/dependency/source checks, metadata, portability/authority rails, and Cairn gates.
- [x] [parallel] r[reusable_host_effects.verification.scenario] Verify no ambient compatibility bypass, silent I/O loss, partial effect on rejection, broad host-mechanism claim, downstream authority leak, or new runtime/executor dependency remains at closeout.
