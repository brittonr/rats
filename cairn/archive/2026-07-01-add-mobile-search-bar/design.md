## Context

`MobileSearchBar` fills a mobile-specific gap in Meteorite. The current component set has strong desktop and general-purpose primitives, but mobile surfaces need explicit safe-area, touch target, viewport, keyboard, and gesture behavior. This change should keep those decisions out of DOM event handlers by deriving observable UI state from pure inputs first.

## Decisions

### 1. Start with a renderer-neutral projection core

**Choice:** Define pure data types and helpers that derive query text, normalized query, focus state, clear/cancel visibility, suggestion groups, recent-query rows, keyboard avoidance, stale-result diagnostics, and typed submit/select/cancel intents from pure search state.

**Rationale:** The projection can be tested with plain Rust assertions and reused by future renderer adapters. The Dioxus shell remains a thin renderer that maps projection output to DOM nodes and emits typed intents.

### 2. Keep interaction outcomes as typed intents

**Choice:** User input should produce explicit intents such as navigate, select, dismiss, commit, cancel, expand, collapse, refresh, or invoke action before the application mutates domain state.

**Rationale:** Mobile interactions often combine gestures, disabled states, and async application behavior. Intent-first shells make failure modes deterministic and prevent hidden side effects in component rendering.

### 3. Use named configuration for thresholds and layout limits

**Choice:** Touch sizes, gesture thresholds, animation durations, detent names, maximum query lengths, and overflow limits should be named constants, parameters, or theme tokens rather than numeric literals in component logic.

**Rationale:** Mobile tuning changes by device class and theme. Named values keep behavior reviewable, testable, and consistent with the repo rule against magic numbers.

### 4. Treat tiny and invalid mobile viewports as first-class states

**Choice:** Projection helpers should return hidden, truncated, clamped, or diagnostic affordances when the viewport cannot satisfy requested layout.

**Rationale:** Mobile browsers can expose very small visual viewports when keyboards, split screen, or browser chrome are active. Components should degrade safely instead of drawing over content or panicking.

## Risks / Trade-offs

- Gesture and keyboard behavior differs across mobile browsers. Normalize inputs into renderer-neutral state before testing behavior.
- Component shells can become owners of application state if callbacks mutate directly. Keep shells intent-only and document ownership boundaries.
- Mobile-specific CSS can drift from theme tokens. Use `met-core` tokens and CSS custom properties for sizes, colors, motion, spacing, and safe-area variables.
