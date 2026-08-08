## Why

Rats has many reusable crates and strong internal evidence. A new user still lacks one short path from a clean checkout to a working application.

The root README lists workspace checks before it explains how to build an application. Package roles, maturity, and support boundaries are also difficult to discover.

## What Changes

- Add one maintained Linux terminal starter that uses public Rats APIs.
- Use the accepted typed application-runtime shape in the starter.
- Add a short quickstart with copyable setup, build, run, and test commands.
- Publish a package map for Ratcore, Subwayrat, Meteorite, Ratzilla, and experimental Iced.
- Classify packages as public library, application, example, internal tool, evidence fixture, or experimental package.
- Add complete repository, documentation, README, license, and publication metadata for packages that the inventory marks public.
- Add a root license file that matches the workspace license declaration.
- Add fail-closed checks for stale commands, missing starter files, and false support claims.

## Out of Scope

- Windows or macOS support, validation, documentation, or release claims.
- A universal application trait, renderer, executor, or component framework.
- Publishing every workspace crate to crates.io.
- A browser starter in this change. Existing browser entrypoints remain documented separately.
- New widgets, PTY integration, native Iced promotion, or downstream application integration.

## Impact

- **Files**: root README and license, package manifests, a maintained starter package, starter documentation, validation tools, and workspace evidence.
- **API**: the starter uses current public contracts. It does not create a mandatory runtime trait.
- **Dependencies**: starter-only dependencies stay in the starter package. Reusable defaults do not gain terminal lifecycle dependencies.
- **Testing**: clean Linux build/run smoke, pure transition tests, stale documentation negatives, package metadata checks, and Cairn gates.
