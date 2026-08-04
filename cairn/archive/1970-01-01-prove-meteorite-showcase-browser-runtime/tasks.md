## Phase 1: Profile and harness contract

- [x] [serial] r[meteorite_web_runtime.profile] Define a distinct `meteorite-showcase-web` compile/runtime profile, exact target/browser/runner identities, command hashes, feature selection, and required non-claims.
- [x] [parallel] r[meteorite_web_runtime.profile.scenario] Add policy negatives proving component-library compile and focused accessibility receipts cannot satisfy the showcase runtime profile.
- [x] [serial] r[meteorite_web_runtime.harness] Implement or extract a bounded loopback server/browser lifecycle harness with exact readiness, interaction, console, timeout, artifact, and cleanup rules.
- [x] [parallel] r[meteorite_web_runtime.harness.scenario] Self-test missing tool/browser/assets, malformed output, stale markers, mount/interaction timeout, browser exit, runtime/console failure, and cleanup failure without publishing success.

## Phase 2: Mounted production showcase

- [x] [serial] r[meteorite_web_runtime.mounted_showcase] Add finite production-linked readiness and state markers to `met-showcase` and build the actual application with `dx build --platform web`.
- [x] [parallel] r[meteorite_web_runtime.mounted_showcase.scenario] Prove the mounted app exposes expected showcase identity and representative component content without a second hand-authored fixture implementation.
- [x] [serial] r[meteorite_web_runtime.interactions] Add theme, overlay, keyboard, pointer, selection/tab, and rejected disabled/invalid browser scenarios that observe accepted post-transition state.
- [x] [parallel] r[meteorite_web_runtime.interactions.scenario] Prove unsupported, disabled, stale, or invalid interaction preserves prior accepted state and cannot be relabeled as success by a DOM marker.

## Phase 3: Receipts and portal status

- [x] [serial] r[meteorite_web_runtime.receipts] Generate separate compile, bundle, mounted-render, interaction, console, and cleanup evidence with exact source/browser/profile identity and bounded artifacts.
- [x] [parallel] r[meteorite_web_runtime.receipts.scenario] Reject stale source, changed commands, wrong browser/profile, missing scenarios, copied accessibility evidence, screenshots, and semantic-only artifacts.
- [x] [serial] r[meteorite_web_runtime.portal] Update the browser catalog, portal, workspace docs, portability matrix, CI selection, and evidence links only after all required runtime grades pass.
- [x] [serial] r[meteorite_web_runtime.verification] Run package/native regressions, repeated browser scenarios, existing accessibility separation checks, metadata/hygiene/quality reporting, and Cairn proposal/design/tasks gates plus strict validation.
