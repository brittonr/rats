## Context

Rats has a typed application-runtime convention and an RAII terminal shell in `rat-showcase`. It also has reusable Ratcore and Subwayrat crates.

The showcase is not a starter. It contains many components, evidence paths, and compatibility code that a first application does not need.

## Decisions

### 1. Support one first path

The first maintained path is a Linux terminal application. The starter uses Ratatui through Subwayrat and keeps Crossterm lifecycle code in its application shell.

The documentation names this scope directly. It does not imply Windows, macOS, browser, native desktop, or downstream support.

### 2. Keep the starter small

The starter contains one model, one typed message enum, one update function, one view, and one terminal shell. It demonstrates one declarative effect outcome.

The source also demonstrates no-op, invalid, and shutdown paths. It does not copy the complete showcase architecture.

### 3. Reuse the accepted runtime shape

The update path exposes accepted state, effects, diagnostics, and invalidation. Physical events are normalized in the shell before update logic runs.

This change does not add a universal Ratcore runtime trait. The starter documents the convention through concrete code.

### 4. Separate user documentation from maintainer evidence

The README starts with purpose, supported paths, installation, and a minimal run command. Maintainer validation commands remain in a later section.

The quickstart uses at most five copyable commands before the first running application. It requires no source edit before the first run.

### 5. Inventory package intent before publication

A checked inventory assigns one role and one maturity state to each package. Public packages receive complete Cargo metadata and Rustdoc entrypoints.

Internal tools, examples, evidence fixtures, and experimental packages use `publish = false`. This change does not release a crate.

### 6. Validate documentation as an interface

A repository check resolves every local path and command named by the quickstart. It rejects old package names, missing files, and unsupported platform claims.

A Linux smoke check builds the starter and drives one accepted action plus one rejected action. It verifies clean shutdown and terminal restoration.

## Validation Strategy

- Build and test the starter from the repository root.
- Run pure update tests without a terminal.
- Run one Linux PTY smoke with accepted input, rejected input, resize, and quit.
- Check README links, package names, commands, metadata roles, and license agreement.
- Seed a stale package name, missing starter path, and false platform claim.

## Risks

- The starter can become another showcase. Keep its feature count fixed and small.
- Package metadata can imply release readiness. The inventory keeps publication status separate from public API intent.
- Nix setup can obscure the first run. Provide one repository wrapper command and one direct Cargo command for an existing dev shell.
