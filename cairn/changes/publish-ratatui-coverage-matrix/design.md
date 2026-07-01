## Context

The fetched Ratatui docs expose a broad API surface: `backend`, `buffer`, `init`, `layout`, `style`, `symbols`, `text`, `widgets`, and crate-root lifecycle helpers. Subwayrat exposes domain widgets and app chrome, while Meteorite exposes Dioxus components and Ratcore owns shared pure contracts. The missing piece is a maintained map from Ratatui API families to Rats workspace decisions.

## Decisions

### 1. Start with an inventory before wrappers

**Choice:** Publish a docs-first coverage matrix before creating any new wrapper APIs.

**Rationale:** The matrix separates pass-through APIs from real gaps. This avoids duplicating Ratatui built-ins when showcase evidence or documentation is enough.

### 2. Use stable decision vocabulary

**Choice:** Use explicit statuses such as `pass-through`, `wrapped`, `showcase-only`, `renderer-owned`, `unsupported`, and `needs-evidence`.

**Rationale:** A small vocabulary makes future validation deterministic and keeps unsupported decisions visible instead of leaving them as implicit omissions.

### 3. Require evidence or a next action

**Choice:** Every row must cite checked-in evidence, an unsupported reason, or a concrete next action.

**Rationale:** The matrix should drive implementation, not become another stale checklist. Missing evidence is itself a diagnostic.

### 4. Keep external docs as source evidence, not executable input

**Choice:** Record the Ratatui docs version/date and manually curated API families; do not scrape docs during normal workspace validation.

**Rationale:** Workspace checks must remain deterministic and offline. External docs can seed the inventory, but checked-in rows are the validated source.

## Risks / Trade-offs

- A coverage matrix can become noisy if it lists every type individually. Group related items where ownership and next action are identical.
- Some Ratatui APIs are only useful through direct pass-through. Marking them as gaps would create unnecessary wrapper work.
- The inventory may need updates when Ratatui releases new modules or changes feature gates. Keep the source version visible.
