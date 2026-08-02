# Editor Document View Contract Evaluation Specification

## Purpose

Defines the evidence and decision gate required before Rats introduces shared document/view, text-position, decoration, edit-transaction, or editor-history contracts inspired by Emacs buffer/window semantics.

## ADDED Requirements

### Requirement: Emacs document/view source adoption record

r[editor_document_view.source_adoption] The evaluation MUST record a reviewed immutable GNU Emacs source or documentation identity, applicable license, evaluated buffer/window, point/mark, narrowing, overlay, and undo concepts, rejected mutable/dynamic runtime behavior, copied regions if any, and attribution obligations.

#### Scenario: Emacs reference does not imply source reuse

r[editor_document_view.source_adoption.scenario]
- GIVEN GNU Emacs informs document/view evaluation
- WHEN source-adoption evidence is reviewed
- THEN the evidence MUST distinguish conceptual adaptation from copied code or tests, preserve explicitly approved notices, and reject undocumented GPL implementation copying or Emacs runtime coupling.

### Requirement: Editor ownership inventory

r[editor_document_view.inventory] The evaluation MUST inventory every current buffer, document, editor, content, view, cursor, selection, revision, fold, decoration, and history concept across Ratcore, Subwayrat, Meteorite, workspace adapters, replay, and persistence plans with its authoritative owner and consumers.

#### Scenario: Renderer buffer is not treated as application content

r[editor_document_view.inventory.scenario]
- GIVEN the workspace uses “buffer” for application content, prompt text, streaming storage, and Ratatui render cells
- WHEN the inventory is validated
- THEN each role MUST have distinct ownership and terminology, and shared-contract evidence MUST NOT conflate renderer output with an editable document.

### Requirement: Document/view terminology matrix

r[editor_document_view.terminology] The evaluation SHALL distinguish application-owned documents, per-presentation views, workspace panes, bounded prompt editors, output storage, and renderer buffers and SHALL record identity, state, lifecycle, and effect ownership for each.

#### Scenario: Pane and document lifecycle remain independent

r[editor_document_view.terminology.scenario]
- GIVEN a pane displays a view of one document
- WHEN terminology and lifecycle are evaluated
- THEN closing the pane MUST NOT be assumed to delete the document, and document, view, pane, prompt, and render-buffer identities MUST remain separate candidate namespaces.

### Requirement: Downstream document/view authority boundary

r[editor_document_view.external_authority_boundary] The evaluation MUST pin and inventory Tile or another reviewed downstream application's canonical resource, buffer, view, lens, generation, focus, input/capture, protocol, persistence, and daemon ownership before claiming compatibility, and any candidate Rats contract MUST use caller-owned/generic identity or an explicit adapter rather than becoming that application's object authority.

#### Scenario: Rats projection cannot become canonical Tile state

r[editor_document_view.external_authority_boundary.scenario]
- GIVEN Tile owns stable `ResourceId`, `BufferId`, `ViewId`, lens lifecycle, focus policy, protocol revisions, capture/input authority, and durable workspace state
- WHEN a candidate Rats document/view fixture or adapter consumes Tile-provided data
- THEN Tile identities and generations MUST remain caller-owned, Rats MUST NOT allocate, serialize, persist, repair, focus, authorize, or route those objects, equal backing values MUST NOT collapse identity domains, and any returned intent MUST require translation into a current revision-fenced Tile command.

### Requirement: Shared document/view consumer gate

r[editor_document_view.consumer_gate] No production Ratcore document/view API SHALL be proposed until evidence names at least two maintained consumers with the same pure semantics, one concrete application or renderer integration, measurable duplication removed, ownership, compatibility impact, and reason existing adapters are insufficient.

#### Scenario: Hypothetical editor demand does not pass the gate

r[editor_document_view.consumer_gate.scenario]
- GIVEN only one renderer-local widget or a hypothetical future Meteorite editor needs the candidate behavior
- WHEN the consumer gate is evaluated
- THEN the decision MUST localize or defer the work and MUST NOT create a placeholder shared API or cross-renderer parity claim.

### Requirement: Private document/view candidate fixtures

r[editor_document_view.candidate_fixtures] The evaluation MAY define private plain fixtures for stable document and view identity, monotonic revision, metadata/capabilities, pane attachment, zero-to-many views, and generation-checked replacement, but those fixtures MUST NOT constitute a public production API.

#### Scenario: Multiple views preserve independent state

r[editor_document_view.candidate_fixtures.scenario]
- GIVEN two view fixtures reference one document revision
- WHEN one view changes cursor, selection, viewport, fold, or narrowing candidate state
- THEN the other view MUST remain independent, while stale/missing document references and invalid replacement MUST produce deterministic diagnostics and preserve the previous accepted fixture.

### Requirement: Application-owned document content boundary

r[editor_document_view.ownership_boundary] Candidate shared document/view facts MUST exclude authoritative text/file storage, paths and handles, loading and saving, watchers, parsing, async execution, authorization, application repositories, and renderer objects.

#### Scenario: Document metadata does not perform I/O

r[editor_document_view.ownership_boundary.scenario]
- GIVEN a candidate snapshot names a document identity, revision, title, dirty/read-only state, or capability
- WHEN it is validated or projected
- THEN evaluation behavior MUST use supplied values only and MUST NOT read text, open files, save content, start a watcher, invoke a parser, or access renderer/application handles.

### Requirement: Unicode text-position evaluation

r[editor_document_view.position_evaluation] The evaluation MUST compare UTF-8 byte, Unicode scalar, grapheme, line/intra-line, UTF-16, and terminal display-cell position models, including conversion ownership, complexity, edit remapping, invalid boundaries, and stale revision policy before recommending a public position or range type.

#### Scenario: Display columns do not silently become document offsets

r[editor_document_view.position_evaluation.scenario]
- GIVEN text contains multibyte scripts, combining marks, emoji/ZWJ, tabs, wide or zero-width cells, or CRLF
- WHEN position candidates are compared across terminal, DOM/LSP, and storage boundaries
- THEN conversions and failures MUST be explicit, invalid boundaries MUST be diagnosed, and terminal display columns MUST NOT be treated as canonical document offsets without evidence.

### Requirement: Revision-bound decoration evaluation

r[editor_document_view.decoration_evaluation] The evaluation MUST classify diagnostics, search hits, links, selections, folds, and annotations as candidate revision-bound projections with stable source/layer identity and semantic roles while keeping text mutation, renderer style, geometry, and arbitrary domain payload local.

#### Scenario: Stale decoration does not annotate new text

r[editor_document_view.decoration_evaluation.scenario]
- GIVEN a decoration references an old document revision, invalid range, missing source, hidden layer, or unknown semantic role
- WHEN the candidate projection is evaluated
- THEN it MUST fail or remain unavailable with deterministic diagnostics and MUST NOT be silently applied to current content or converted into renderer-specific shared state.

### Requirement: Edit transaction and undo ownership evaluation

r[editor_document_view.transaction_evaluation] The evaluation MUST distinguish document edit intents, revision preconditions, transaction grouping, coalescing, inverse/checkpoint history, dirty-state changes, save effects, and domain-specific undo ownership without implementing one universal history manager.

#### Scenario: Unrelated histories remain separate

r[editor_document_view.transaction_evaluation.scenario]
- GIVEN prompt submission history, document edits, outline changes, docking/layout operations, workspace commands, and persistence effects have different invariants
- WHEN transaction ownership is evaluated
- THEN the decision MUST keep or justify each domain boundary and MUST reject an untyped global stack that stores callbacks or restores unrelated state accidentally.

### Requirement: Editor feasibility matrix

r[editor_document_view.renderer_matrix] The evaluation SHALL publish separate feasibility and evidence for shared model, physical input, text editing, rendering, positions, decorations, accessibility, transactions, replay, and persistence across maintained renderer and application targets.

#### Scenario: Semantic fixture is not editor parity proof

r[editor_document_view.renderer_matrix.scenario]
- GIVEN plain identity/revision fixtures pass and a terminal widget can render text
- WHEN feasibility is reported
- THEN production editing and cross-renderer parity MUST remain unsupported or partial until mounted adapters and behavior evidence exist, with reasons and next actions visible.

### Requirement: Explicit document/view decision

r[editor_document_view.decision] The evaluation MUST record promote, localize, defer, or reject with consumers, ownership, text-position outcome, decoration/transaction boundaries, compatibility, dependency cost, and named follow-up Cairns or revisit triggers.

#### Scenario: Evaluation cannot become an API implicitly

r[editor_document_view.decision.scenario]
- GIVEN candidate fixtures and matrices are complete
- WHEN the evaluation closes
- THEN promotion MUST open bounded implementation Cairns, localization MUST name the renderer/editor owner, and defer/reject MUST add no production document/view API or parity claim.

### Requirement: Editor evaluation dependency boundary

r[editor_document_view.dependency_boundary] The evaluation MUST NOT add Emacs, rope, parser, editor, LSP, filesystem, watcher, persistence, renderer, Unicode-segmentation, collaboration, or async-runtime dependencies to Ratcore or reusable default feature sets.

#### Scenario: Evaluation remains non-implementing

r[editor_document_view.dependency_boundary.scenario]
- GIVEN source, candidate, Unicode, and renderer feasibility are evaluated
- WHEN dependency metadata is compared
- THEN no production editor or storage dependency may be attributed to this change, and any plain test-only support MUST be explicitly justified and bounded.

### Requirement: Editor document/view evaluation verification

r[editor_document_view.verification] Closeout MUST publish source, inventory, terminology, downstream-authority, consumer, candidate, Unicode position, decoration, transaction, renderer, decision, dependency, and Cairn evidence without claiming implementation.

#### Scenario: Verification follows the selected outcome

r[editor_document_view.verification.scenario]
- GIVEN the selected outcome is promote, localize, defer, or reject
- WHEN closeout validation runs
- THEN evidence MUST name the exact next work or stopping condition, tested evaluation fixtures, unresolved risks, and absence of unapproved public APIs or dependencies.
