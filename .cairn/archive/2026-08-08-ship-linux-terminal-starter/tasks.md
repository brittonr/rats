## Phase 1: Baseline and package intent

- [x] [serial] r[developer_onboarding.package_inventory] Inventory every workspace package by role, maturity, publication intent, supported target, and primary documentation entrypoint.
- [x] [parallel] r[developer_onboarding.package_inventory.scenario] Add malformed inventory cases for duplicate packages, missing members, unknown roles, and public packages without documentation metadata.
- [x] [serial] r[developer_onboarding.supported_path] Record the exact Linux terminal support claim and the separate existing browser entrypoints.
- [x] [parallel] r[developer_onboarding.supported_path.scenario] Reject missing starter commands, merged target claims, and Windows or macOS claims.

## Phase 2: Starter application

- [x] [serial] r[developer_onboarding.starter_application] Add the maintained Linux terminal starter with a model, messages, update logic, view, and renderer-owned terminal shell.
- [x] [parallel] r[developer_onboarding.starter_application.scenario] Add pure tests for accepted, rejected, no-op, resize, effect-result, and quit messages.
- [x] [parallel] r[developer_onboarding.starter_runtime_smoke] Add a Linux PTY smoke for render, input, resize, rejection, shutdown, and terminal restoration.
- [x] [parallel] r[developer_onboarding.starter_runtime_smoke.scenario] Add missing-TTY, setup-failure, and stale-command negatives that cannot report starter success.

## Phase 3: Public documentation and metadata

- [x] [serial] r[developer_onboarding.quickstart] Rewrite the README opening and add a quickstart with no more than five commands before first run.
- [x] [parallel] r[developer_onboarding.quickstart.scenario] Check every quickstart path, package name, command, and documentation link.
- [x] [serial] r[developer_onboarding.package_metadata] Add the root license and complete metadata for inventory-approved public packages.
- [x] [parallel] r[developer_onboarding.package_metadata.scenario] Mark internal, evidence, example, and experimental packages non-publishable and reject role/metadata disagreement.

## Phase 4: Evidence and closeout

- [x] [serial] r[developer_onboarding.verification] Add a focused workspace profile for starter, documentation, inventory, metadata, and Linux runtime evidence.
- [x] [parallel] r[developer_onboarding.verification.scenario] Run metadata, starter tests, Linux PTY smoke, documentation checks, hygiene, quality, and Cairn gates without adding Windows or macOS work.
