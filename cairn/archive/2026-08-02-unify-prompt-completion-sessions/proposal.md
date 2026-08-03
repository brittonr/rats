## Why

Rats has several prompt-like surfaces but no shared prompt contract. Meteorite's command palette, Subwayrat's `rat-fuzzy`, `rat-editor`, quick capture, tag completion, and other inputs each combine some subset of query text, candidates, active selection, history, acceptance, cancellation, disabled state, and diagnostics. The active Dioxus command-model Cairn correctly creates one production command-palette reducer, but promoting every prompt by copying that model would create another family of near-duplicates.

GNU Emacs demonstrates the value of one minibuffer/completion protocol shared by commands while callers retain domain-specific completion and validation. Rats should adapt that behavioral seam as bounded prompt sessions and immutable completion snapshots, not copy recursive editing, dynamic Lisp hooks, file-name handlers, global minibuffer state, Emacs keybindings, or GPL implementation code.

## What Changes

- Audit a pinned GNU Emacs source/documentation revision, license, minibuffer/completion/history semantics, adopted concepts, rejected runtime behavior, and attribution obligations.
- Inventory prompt-like state, candidate models, matching, movement, history, validation, acceptance, and callback ownership across Ratcore, Subwayrat, Meteorite, replay, and the terminal IDE shell.
- Define a renderer-neutral prompt-session contract with stable session identity, committed input value and revision, prompt metadata, completion policy, active candidate identity, lifecycle state, acceptance policy, history policy, outputs, and deterministic diagnostics.
- Accept generation-bound immutable candidate snapshots supplied by applications or adapters; Ratcore performs no filesystem, network, process, browser, clock, or async-provider work.
- Reuse the existing fuzzy core and action projections where applicable while allowing domain adapters to supply explicit ordering or no completion.
- Add pure query, candidate replacement, movement, active-candidate repair, history navigation, submit, cancel, validation-update, and reset transitions.
- Model caller-supplied history snapshots by namespace, including draft restoration and explicit disabled history, while leaving persistence and sensitive-data policy application-owned.
- Model free-text and candidate acceptance as typed outputs containing stable identity/text and observed generation; domain effects and final parsing remain caller-owned.
- Pilot the contract by promoting the production command-palette model through an action-prompt adapter and by adapting one Subwayrat prompt path, without forcing unrelated form, date, select, or editor components into the abstraction.
- Add Meteorite/Subwayrat projections and production-reducer replay evidence for normal, empty, disabled, stale, changing-catalog, history, validation, submit, and cancellation behavior.

## Out of Scope

- A universal text editor, form framework, async completion-provider trait, data-fetching runtime, command executor, or global prompt singleton.
- Owning cursor geometry, text selection, IME/composition, focus APIs, DOM input elements, Ratatui editor rendering, or platform event objects in Ratcore.
- Recursive minibuffers or an unrestricted prompt stack in the first implementation.
- Password/secret entry, shell/file-name expansion, environment lookup, filesystem completion, remote completion, or persistence inside reusable cores.
- Replacing domain-specific parsers, validators, item payloads, or application authorization with stringly typed prompt behavior.
- Migrating every fuzzy, select, date, tag, property, spreadsheet, or form input as part of the pilot.
- Copying GNU Emacs implementation code or promising Emacs-compatible keybindings and completion styles.

## Impact

- **Files**: a Ratcore prompt/completion module, action-prompt adapter, `rat-fuzzy`/Subwayrat prompt adapter, Meteorite command-palette adapter, replay fixtures, prompt/invariant/parity documentation, and a new prompt-completion specification.
- **Dependencies**: no Emacs, GPL source, async-provider, filesystem, browser storage, Dioxus, Ratatui, DOM, terminal, clock, channel, or executor dependency enters Ratcore.
- **Coordination**: this change follows the Dioxus command-model command-palette pilot and the headless-component contract. It consumes semantic IDs and typed application effects but does not introduce another application runtime.
- **Testing**: session/catalog validation, stable-ID repair, query/movement/history/acceptance reducers, stale generations, controlled component compatibility, production/replay convergence, adapter capability evidence, dependency direction, focused packages, and Cairn gates.
