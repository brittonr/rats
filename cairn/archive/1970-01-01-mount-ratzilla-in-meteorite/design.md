## Context

Ratcore validates `EmbeddedRatzillaMountDescriptor` and returns a plan. `met-showcase` projects that plan as text. Ratzilla 0.3.1 exposes `DomBackend::new_by_id`, so the imperative shell can append a terminal grid to a Dioxus-owned host without giving either renderer authority over the other.

## Decisions

### 1. Pure preflight and imperative mount are distinct outcomes

Ratcore continues to evaluate plain descriptor/catalog facts. `rat-ratzilla` receives only an accepted current plan plus shell-owned runtime inputs. It then checks host existence/attachment, nonzero measured size, active mount registry, backend availability, and fixture implementation before constructing the terminal.

Runtime status distinguishes preflight accepted, mounting, mounted, rejected, failed, unmounting, and unmounted. A pure accepted plan is not evidence of DOM mount success.

### 2. The mount handle owns all Ratzilla resources

A WASM-only `mount_by_id`-style function returns a shell-owned handle or typed error. The handle owns the terminal/backend, render state, input registrations, measurement observer, redraw scheduling, and active mount key. It supports bounded redraw/resize/fixture-selection messages and idempotent unmount. It does not cross into Ratcore or become durable application state.

### 3. Dioxus owns host lifecycle and surrounding UI

The Meteorite component renders a stable, namespaced host ID and invokes mount from an effect after DOM commit. Effect cleanup unmounts the exact generation it mounted. A changed fixture requests a validated shell transition or replaces the mount according to explicit policy; render reruns cannot create duplicate terminals.

Meteorite may focus/frame the host and render status controls. Keyboard/pointer events inside the grid remain Ratzilla-owned. Page-level controls send typed mount/selection intents and cannot perform terminal-cell hit testing.

### 4. Combined runtime evidence is separate

The Meteorite showcase profile builds a combined bundle containing the target-gated Ratzilla dependency. Browser evidence observes the Dioxus host, a nested Ratzilla grid, implementation-specific fixture content, one terminal input transition, resize, remount/unmount, and no post-unmount callbacks. It remains embedded-Ratzilla evidence, not native DOM parity, accessibility, or downstream support.

## Validation Strategy

- Preserve all pure descriptor/catalog/parity positive and negative tests.
- Unit-test runtime status and mount generation transitions without browser handles where possible.
- Build/link the combined WASM application and inspect dependency direction/target gating.
- Browser-test valid mount, fixture render, host focus, Ratzilla input, resize, fixture change, Dioxus remount, and idempotent cleanup.
- Test missing/detached/zero-sized/duplicate host, unsupported fixture/backend, backend initialization failure, stale generation, partial mount cleanup, and post-unmount callback rejection.
- Verify no embedding receipt changes native Meteorite DOM parity or broad browser support cells.
