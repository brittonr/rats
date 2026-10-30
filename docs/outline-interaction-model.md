# Outline interaction model

`rat-outline` now has a local, pure update model. This change does not add a shared editor contract to Ratcore.

## Ownership inventory

| Fact or operation | Previous owner | Canonical owner | Migration action | Evidence |
|---|---|---|---|---|
| Document lines and cursor | `rat_editor::Editor` inside `OutlineState` | `OutlineModel` for new code; compatibility `Editor` for old code | Send typed edit, replacement, and cursor messages | Model edit and replacement tests |
| Content revision | Not explicit | `OutlineModel` | Attach the observed `ContentRevision` to content and parser messages | Stale revision tests |
| Heading index | `OutlineState.headings` plus a dirty flag | Accepted `OutlineModel.headings` | Build the candidate index before commit | Atomic edit and parser failure tests |
| Heading identity | Line and level coincidence | Local `HeadingId` | Preserve identity by matching semantic facts, then line and level | Subtree move identity test |
| Fold facts | `HeadingInfo.fold` | `OutlineModel` | Use fold messages; project visible lines without repair | Fold and projection tests |
| TODO policy | `OutlineState.todo_keywords` | `OutlineModel` | Use a bounded policy and `CycleTodo` | TODO transition tests |
| Parser selection | Built-in enum or stored boxed callback | `ParserStrategy` identity facts | Store built-in values or custom identity facts only | Custom parser tests |
| Custom parser behavior | Box stored in mutable state | Caller | Supply `CustomParserCapability` for one update | Missing, stale, and malformed parser tests |
| Viewport rows and scroll | `OutlineState` and render method | Renderer | Supply `ViewportFacts` to `project`; keep `OutlineRendererState` beside the model | Narrow and repeated projection tests |
| Terminal area, gutter, styles, and hit map | `Outline` and render locals | `OutlineRendererState` and renderer | Do not put these facts in `OutlineModel` | Source boundary and render test |
| History | `rat_editor::Editor` compatibility state | Application or compatibility editor | The local model does not add an undo manager | Dependency and API review |
| Save, file, and downstream effects | Application | Application | Receive `OutlineIntent`, then attach current external identity, revision, capability, and authorization | Intent boundary test |

## Policy

### Revisions and atomic index updates

`ContentRevision` identifies accepted content, parser, and built-in TODO policy facts. A stale message is rejected.

An accepted content or parser change follows this sequence:

1. Copy the accepted model.
2. Apply the candidate edit.
3. Check line, byte, heading, level, and revision bounds.
4. Run the selected parser.
5. Build all heading facts.
6. Commit the content, cursor, revision, and index together.

A failure returns the previous complete model. There is no accepted dirty state.

### Heading identity and folds

`HeadingId` is local to one model lifetime. It is not an application document ID.

An index rebuild first matches an unused previous heading by level and semantic facts. It then tries the same line and level. It allocates a new ID only when neither match succeeds. The matched heading keeps its fold state.

This policy preserves identity during subtree movement. Duplicate headings remain deterministic, but the model does not claim global identity.

### Parser boundary

Org and Markdown parsing use explicit `ParserStrategy` values.

A custom strategy stores only `ParserIdentity { key, revision }`. The caller supplies a scoped `CustomParserCapability` to creation or update. Identity facts must match exactly. The model does not store a callback or a raw pointer.

A missing capability, identity mismatch, zero level, excessive level, excessive heading count, or parser failure rejects the complete candidate.

### TODO policy and parsed headings

Built-in Org and Markdown parsers recognize the configured TODO cycle keywords as well as the default keywords. A default keyword such as `WAIT` remains a parsed TODO even if it is not in the current cycle; cycling it replaces it with the first configured keyword.

`SetTodoKeywords` reparses existing built-in headings before committing the new policy and advances `ContentRevision`, so a following content edit must use the new revision. The compatibility `OutlineState::set_todo_keywords` also rebuilds immediately, and `parser()` reflects the configured keywords. Custom parsers own their own heading facts: changing their TODO cycle does not reparse headings or advance the content revision.

The pure model and compatibility shell use the same TODO token rewriter. Cycling preserves whitespace before the keyword and the remaining heading bytes (including priority, title, and tags); removing a keyword consumes only its token and one following space, if present.

### Structural edits

Promotion, demotion, insertion, TODO cycling, and subtree movement operate on a copied model. Built-in marker edits are bounded to levels 1 through 64. Custom parsers do not imply marker-edit authority: the model rejects applicable TODO cycling, promotion, demotion, and insertion with `InvalidStructure` (level-one promotion remains an `Ignored` no-op). `project` does not offer TODO cycling, promotion, or demotion for a custom strategy. The compatibility `handle_action` returns `Noop` for those marker edits and leaves the text and index intact. Folding and subtree moves remain available because they do not rewrite marker syntax.

The compatibility shell also returns `Noop` before changing text when demotion would move any heading in the subtree beyond level 64 or subheading insertion would create level 65. It still permits a same-level sibling at level 64. These actions cannot turn an accepted-depth document into one the pure model rejects for heading depth.

`project` offers `EligibleAction::Demote` only when every heading in the current subtree can advance one level. It uses the same depth preflight as `OutlineMessage::Demote`, so a level-64 descendant removes that action from the renderer-facing projection before an update would reject it; promotion remains independently eligible.

Sibling moves rotate the adjacent line slices in both the typed candidate and compatibility helpers. This preserves unequal-sized subtrees, nested headings, and blank body lines without cloning the subtree strings again. The exported helpers accept mutable slices; the typed update's accepted-state copy and the compatibility action's buffer reload remain separate ownership boundaries.

A no-op, such as promotion at level 1 or movement without a sibling, is `Ignored`. Invalid or stale input is `Rejected`. An applied change is `Accepted`.

### Viewport and rendering

`project(&OutlineModel, ViewportFacts)` derives visible lines, heading and fold facts, cursor facts, eligible actions, diagnostics, invalidation, and a bounded scroll request.

Projection does not change the model or renderer state. A renderer can copy the returned scroll request into its own `OutlineRendererState` after projection.

The compatibility `StatefulWidget` now reads an immutable index. It calculates scroll locally and does not rebuild the index or write scroll state during rendering.

### Limits

The model accepts at most:

- 100,000 lines;
- 1,048,576 bytes in one line;
- 100,000 headings;
- heading level 64;
- 64 TODO keywords;
- 64 bytes in one TODO keyword;
- 1,000,000 visible rows.

Lines cannot contain embedded carriage returns or newlines.

## Compatibility

Existing code can continue to use `OutlineState`, `handle_action`, and `Outline`.

Compatibility actions now complete index rebuilds at the action boundary. `mark_dirty` performs an immediate rebuild. `ensure_index` remains as a no-op for source compatibility. Rendering no longer repairs semantic facts.

`OutlineState::load_text` treats one final `\n` as a file terminator, including after multibyte UTF-8 text; earlier blank lines remain in the editor. This is a compatibility-shell text-loading rule, not a change to `OutlineModel`'s line-vector input.

Compatibility structural actions reload in-memory line vectors with a separate final terminator for `load_text` to consume. Subtree moves, promotion/demotion, and heading insertion therefore retain any existing trailing empty lines.

Compatibility `Action::InsertHeading` places a same-level heading after the current heading's entire subtree, including its body and children. With no current heading it inserts after the cursor line; `Action::InsertSubheading` always inserts after the cursor line. The pure model's `OutlineMessage::InsertHeading` retains its separately specified after-current-line behavior.

New code should use these owners:

1. Store `OutlineModel` as semantic state.
2. Store `OutlineRendererState` beside it.
3. Convert logical input to `OutlineMessage`.
4. Call `update` with a custom parser capability only when required.
5. Replace the model with `transition.model`.
6. Send `OutlineIntent` to the application boundary.
7. Call `project` with renderer-owned `ViewportFacts`.
8. Render the immutable projection.

The current showcase remains on the compatibility shell. Its behavior remains available while new callers migrate.

## Intentional changes

- Render no longer rebuilds a heading index.
- Render no longer changes scroll state.
- Compatibility text actions rebuild the index before returning instead of leaving a dirty state.
- New transitions distinguish accepted, ignored, and rejected requests.
- Custom parser identity mismatch and malformed output fail closed.
- Custom parser structural marker edits are rejected because their marker policy is unknown.

The local reducer does not establish Meteorite editor parity. It does not add a shared document, view, text-position, decoration, history, persistence, or authorization contract.

## Authority boundary

`OutlineIntent::SaveRequested` contains a local revision and a content snapshot. It cannot save a file or mutate an external document.

Before an effect, the application must attach its current document identity, revision, capability, and authorization. Equal strings or integers do not merge the local and application identity domains.

## Verification

The focused evidence for this change is:

- 56 `rat-outline` tests pass;
- strict `rat-outline` Clippy passes for all targets with `--no-deps -D warnings`;
- package-scoped formatting passes;
- repeated projection preserves the complete model;
- repeated compatibility rendering preserves lines, headings, folds, cursor, and scroll;
- stale revisions and malformed custom parser output preserve the complete previous model;
- source inspection finds no unsafe parser pointer;
- the showcase and Ratzilla knowledge consumer compile or pass their focused tests;
- the downstream-authority profile passes;
- `cargo tree` shows no new dependency.

Commands:

```text
./subwayrat/.cargo-check.sh fmt --manifest-path subwayrat/crates/rat-outline/Cargo.toml -- --check
./subwayrat/.cargo-check.sh test -p rat-outline --all-targets
./subwayrat/.cargo-check.sh clippy -p rat-outline --all-targets --no-deps -- -D warnings
./subwayrat/.cargo-check.sh test -p rat-showcase --no-run
./subwayrat/.cargo-check.sh test -p rat-ratzilla knowledge
./tools/check-workspace.sh downstream-authority
./subwayrat/.cargo-check.sh tree -p rat-outline --edges normal
```

The archive receipt also includes the proposal, design, task, spec, and accepted-spec Cairn gates.
