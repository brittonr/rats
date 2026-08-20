# Chrome Primitives Specification Delta

## Purpose

Defines one grapheme-safe terminal-cell text policy for Subwayrat chrome measurement, truncation, ellipsis, and wrapping.

## ADDED Requirements

### Requirement: Terminal text helper inventory

r[chrome_primitives.terminal_text_inventory] The system MUST inventory terminal-cell measurement, truncation, ellipsis, and wrapping helpers in `rat-chrome` and direct consumers.

#### Scenario: Duplicate behavior remains visible

r[chrome_primitives.terminal_text_inventory.scenario]
- GIVEN heading, tooltip, breadcrumb, toolbar, menu, or notification code has a private text-width helper
- WHEN the inventory is built
- THEN each helper MUST have an owner, caller list, Unicode behavior, migration action, and compatibility evidence.

### Requirement: Shared Subwayrat terminal text module

r[chrome_primitives.terminal_text_model] `rat-chrome` MUST provide one renderer-owned module for terminal-cell width, grapheme boundaries, saturating width conversion, and bounded row output.

#### Scenario: Text domains remain distinct

r[chrome_primitives.terminal_text_model.scenario]
- GIVEN a string has different byte, scalar, grapheme, and cell counts
- WHEN the helper measures it
- THEN the output MUST use terminal cells for geometry and MUST preserve grapheme boundaries for slicing.

### Requirement: Grapheme-safe truncation

r[chrome_primitives.terminal_text_truncation] Plain and ellipsis truncation MUST return the longest permitted grapheme prefix without exceeding the requested cell width.

#### Scenario: Complex glyph is not split

r[chrome_primitives.terminal_text_truncation.scenario]
- GIVEN CJK text, a combining sequence, an emoji ZWJ sequence, a flag, or a variation-selector sequence
- WHEN a narrow cell limit truncates the text
- THEN the result MUST contain only complete graphemes and MUST NOT exceed the limit.

### Requirement: Bounded terminal text wrapping

r[chrome_primitives.terminal_text_wrapping] Wrapping MUST preserve explicit line breaks, prefer documented space boundaries, make progress for overwide graphemes, and terminate for zero-width input.

#### Scenario: Narrow wrapping keeps content finite

r[chrome_primitives.terminal_text_wrapping.scenario]
- GIVEN a zero-width row, an overwide grapheme, an overlong word, or explicit empty lines
- WHEN wrapping runs
- THEN it MUST return deterministic bounded rows without dropping an overwide grapheme or entering a loop.

### Requirement: Chrome helper migration

r[chrome_primitives.terminal_text_migration] Heading, tooltip, breadcrumb, toolbar, and menu rendering MUST use the accepted terminal-text module instead of private replacement truncation helpers.

#### Scenario: ASCII compatibility remains stable

r[chrome_primitives.terminal_text_migration.scenario]
- GIVEN existing ASCII chrome fixtures and approved Unicode correction fixtures
- WHEN all known callers use the shared helper
- THEN ASCII buffers MUST remain stable and each Unicode difference MUST identify the corrected grapheme or overflow fault.

### Requirement: Terminal text source and dependency boundary

r[chrome_primitives.terminal_text_boundary] The change MUST record the pinned external reference, license, copied regions, and notice result, while keeping terminal segmentation and width dependencies outside Ratcore.

#### Scenario: Reference use does not import a runtime

r[chrome_primitives.terminal_text_boundary.scenario]
- GIVEN the design uses `ratcn` terminal-text behavior as a reference
- WHEN dependencies and source adoption are reviewed
- THEN `rat-chrome` MAY add Unicode helpers, but Ratcore MUST NOT gain Ratatui, terminal-cell, `ratcn`, or component-runtime dependencies.

### Requirement: Terminal text verification

r[chrome_primitives.terminal_text_verification] The change MUST provide positive, edge, invalid, compatibility, dependency, duplicate-helper, focused-package, and source-adoption evidence.

#### Scenario: Basic width tests do not prove grapheme safety

r[chrome_primitives.terminal_text_verification.scenario]
- GIVEN ASCII and CJK width tests pass
- WHEN completion is evaluated
- THEN the change MUST remain incomplete without combining, ZWJ, flag, variation-selector, zero-width, migration, and duplicate-helper evidence.
