# Developer Onboarding Specification Delta

## Purpose

Defines one maintained path from a clean Rats checkout to a working Linux terminal application.

## ADDED Requirements

### Requirement: Supported first path

r[developer_onboarding.supported_path] The project MUST name one maintained Linux terminal path as the first application path and list other targets separately.

#### Scenario: First-path scope is explicit

r[developer_onboarding.supported_path.scenario]
- GIVEN a user reads the root README
- WHEN the supported-path section is displayed
- THEN it MUST name the starter command, Linux terminal scope, browser entrypoints, and experimental targets without Windows or macOS claims.

### Requirement: Maintained starter application

r[developer_onboarding.starter_application] The project MUST include a small starter that uses public Rats APIs and the accepted typed application-runtime shape.

#### Scenario: Starter demonstrates the complete update boundary

r[developer_onboarding.starter_application.scenario]
- GIVEN the starter receives normalized input
- WHEN its update function handles accepted, rejected, effect-result, resize, or quit messages
- THEN it MUST return explicit state, effects, diagnostics, and invalidation while terminal lifecycle remains in the shell.

### Requirement: Linux starter runtime smoke

r[developer_onboarding.starter_runtime_smoke] The starter MUST have direct Linux PTY evidence for render, input, resize, rejection, shutdown, and terminal restoration.

#### Scenario: Failed setup cannot pass

r[developer_onboarding.starter_runtime_smoke.scenario]
- GIVEN the starter lacks a TTY, cannot acquire a terminal capability, or uses a stale command
- WHEN runtime validation runs
- THEN it MUST fail with a bounded diagnostic and MUST NOT publish a passing starter receipt.

### Requirement: Short quickstart

r[developer_onboarding.quickstart] The root documentation MUST provide no more than five copyable commands before the first starter run.

#### Scenario: Quickstart works without source edits

r[developer_onboarding.quickstart.scenario]
- GIVEN a clean checkout with the documented Linux prerequisites
- WHEN the user runs the quickstart commands in order
- THEN the starter MUST build and run without manual source changes or knowledge of internal validation profiles.

### Requirement: Package intent inventory

r[developer_onboarding.package_inventory] The project MUST classify each workspace package by role, maturity, publication intent, supported target, and documentation entrypoint.

#### Scenario: Inventory covers the workspace exactly

r[developer_onboarding.package_inventory.scenario]
- GIVEN current Cargo workspace metadata
- WHEN the package inventory is checked
- THEN each member MUST appear once and unknown, duplicate, missing, or incomplete rows MUST fail.

### Requirement: Public package metadata

r[developer_onboarding.package_metadata] Each inventory-approved public package MUST provide accurate repository, documentation, README, license, and publication metadata.

#### Scenario: Internal packages cannot appear publishable

r[developer_onboarding.package_metadata.scenario]
- GIVEN a package is an application, example, internal tool, evidence fixture, or experiment
- WHEN package metadata is checked
- THEN it MUST be non-publishable unless a later Cairn changes its role with release evidence.

### Requirement: Onboarding verification

r[developer_onboarding.verification] The onboarding path MUST have documentation, metadata, pure transition, Linux runtime, failure, and freshness evidence.

#### Scenario: Onboarding evidence stays bounded

r[developer_onboarding.verification.scenario]
- GIVEN the focused onboarding profile passes
- WHEN support status is published
- THEN the claim MUST remain limited to the checked starter, commands, packages, and Linux runtime evidence.
