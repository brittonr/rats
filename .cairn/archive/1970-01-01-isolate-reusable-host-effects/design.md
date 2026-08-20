## Context

The host-portability inventory identifies six mixed concerns in reusable Subwayrat code:

1. selection state plus ambient clipboard execution;
2. finite terminal-image preparation plus environment and controlling-terminal acquisition;
3. completion filtering plus directory reads and host path construction;
4. text diff projection plus file reads;
5. history navigation plus default-enabled JSON filesystem persistence;
6. notification state plus ambient monotonic clock conveniences.

The typed application-runtime contract already permits declarative effects and later outcome messages. The terminal-image contract already separates bounded preparation from an explicit writer but deliberately retained `/dev/tty` as an optional convenience edge. The persistence pilot explicitly defers command-history adoption. This change narrows reusable defaults without weakening those contracts or selecting new canonical application services.

## Decisions

### 1. Use feature-specific data contracts, not service traits

**Choice:** Define narrow request/snapshot/outcome types near each feature. Requests are bounded data and carry no callbacks. Adapters execute outside component state and return later typed outcomes or fresh snapshots. Do not add one `Host`, `Platform`, filesystem, clipboard, or runtime trait to Ratcore.

**Rationale:** A feature-specific contract is testable in memory and keeps authority with the application. A broad trait would couple unrelated effects, create hidden lifetime/executor policy, and become a quasi-application protocol.

### 2. Make clipboard copying an intent

**Choice:** Keep selection geometry and text extraction in `rat-selection`. Replace canonical direct copying with a `ClipboardRequest`/outcome boundary. The request validates non-empty bounded content and source/cause as needed but does not choose a mechanism. Move `wl-copy`, OSC 52, process stdout, native clipboard libraries, and terminal writer behavior to `rat-showcase` or a separately named adapter only when a maintained consumer justifies it.

A legacy direct-copy function may exist temporarily only behind an explicit native/terminal compatibility surface with deprecation, typed diagnostic limitations, and no activation in portable defaults.

**Rationale:** Wayland detection is not clipboard authorization, OSC 52 is a terminal capability rather than an OS fallback, and silent write/process errors cannot report truthful completion.

### 3. Preserve image preparation and extract only ambient acquisition

**Choice:** Keep `prepare_terminal_image` and finite protocol bytes in `rat-image`. Keep explicit supplied-writer execution as a named effect adapter with typed partial-write outcomes. Move `ProtocolEnvironment::from_process`, `/dev/tty` opening, and implicit writer selection out of the default reusable profile, either into the app shell or a target-scoped adapter module/crate. Detection from a caller-supplied environment/capability snapshot remains pure.

Compatibility `render_image_to_terminal` cannot remain an unconditional portable default. Its migration may be a target-scoped feature or app-shell wrapper, but it must continue to delegate to finite preparation and never restore an unbounded path.

**Rationale:** The existing hardened content boundary is valuable. The portability defect is ambient resource acquisition, not the pure protocol encoder or an explicitly supplied writer.

### 4. Make completion operate on an application-parsed snapshot

**Choice:** The application parses user input under its host or virtual-resource policy and supplies a structured completion context plus bounded entries. Each entry carries opaque identity/token if needed, display text, insertion text, directory/container status, and eligibility. Reusable filtering applies explicit matching/case policy and deterministic ordering; it does not concatenate separators or parse `Path` strings.

**Rationale:** `MAIN_SEPARATOR` would still mishandle pasted foreign syntax, virtual filesystems, non-Unicode names, remote resources, and application authorization. Supplied insertion text avoids fabricating canonical paths.

### 5. Make diff construction content-only

**Choice:** Expose supplied-content construction as canonical, with explicit states for original/current content presence and bounded display labels. Move `read_to_string` and encoding/error decisions to the application adapter. A native file convenience may remain only in an app-shell module.

**Rationale:** A diff renderer does not own file identity, encoding, freshness, permission, or deletion authority. Treating every read failure as deletion currently collapses important outcomes.

### 6. Separate history codec from persistence

**Choice:** Keep bounded history state and, if useful, pure versioned encoding/decoding. Disable persistence in default features and remove reusable `load_json`/`save_json` filesystem ownership. A future named application adapter decides location, retention, privacy, malformed-data policy, export/delete, atomic writes, and diagnostics. This change does not promote command history into the existing persistence pilot schema.

**Rationale:** Silently converting malformed or denied storage into empty history can destroy accepted state and hides sensitive retention policy.

### 7. Make explicit observed time canonical

**Choice:** Reusable notification transitions receive an explicit observed timeline or elapsed duration. Existing `*_at` behavior becomes canonical. Ambient convenience constructors move to the shell/adapter or an explicitly non-authoritative compatibility surface. Timer scheduling, suspension, clock source, and browser/native conversion stay outside reusable state.

**Rationale:** `Instant` as a supplied local value is not itself an effect; calling `Instant::now` inside reusable logic is. Explicit observations preserve deterministic simulation and browser/native parity.

### 8. Fail explicitly and preserve accepted state

**Choice:** Unsupported, denied, malformed, missing, stale, I/O-failed, writer-partial, and capacity-pressure outcomes remain typed and content-free. Rejected requests preserve current state and perform no fallback effect. Empty selection may be an explicit no-request transition rather than false success.

**Rationale:** Current clipboard/history paths ignore failures. Portability requires truthful capability outcomes, not merely compiling fallback code.

### 9. Keep compatibility target-scoped and temporary

**Choice:** Record every changed public convenience API, current consumer, migration, feature/default status, and removal/deprecation decision. Target-specific compatibility cannot be transitively enabled by browser or reusable consumers. Cargo feature checks verify default and adapter profiles independently.

**Rationale:** Abrupt removal is unnecessary, but an unconditional compatibility wrapper would keep the original ownership defect.

## Validation strategy

- Freeze pure selection, image preparation, completion, diff, history, and notification behavior before migration.
- Test request bounds, snapshot generations, deterministic ordering, unsupported/denied/error outcomes, and previous-state preservation.
- Seed Wayland variables, missing commands, failing writers, denied directories, malformed/non-Unicode entry facts, missing/deleted/read-failed diff inputs, corrupt history payloads, and explicit time boundaries without leaking content.
- Verify reusable defaults contain no `std::fs`, process launch, environment discovery, `/dev/tty`, direct stdout, browser global, or ambient clock read in the owned production slices.
- Check dependency trees for default and adapter features and ensure web-consumed profiles link for WASM.
- Run affected package formatting/tests/lints, `rat-showcase`, `subwayrat-web`, host-portability boundary checks, metadata, and Cairn gates.

## Risks / Trade-offs

- Callers must do more explicit adaptation. The benefit is that behavior becomes testable, authorizable, and usable with native, terminal, browser, virtual, or remote resources.
- Clipboard and path APIs may need source-breaking migration. Compatibility remains possible only at named adapter edges.
- Structured completion snapshots can become overdesigned. Admit only fields required for filtering, display, insertion, eligibility, and opaque lookup; canonical resource models stay downstream.
- Disabling default persistence changes behavior for callers that relied on it implicitly. Migration notes and explicit opt-in/adapters are required, but silent retention is not preserved as a portability guarantee.
