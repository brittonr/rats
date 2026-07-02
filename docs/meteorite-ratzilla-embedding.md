# Meteorite Ratzilla embedding evidence

This document records the supported interop shape for hosting Subwayrat content inside Meteorite.

## Boundary

Meteorite may host Subwayrat content as an embedded Ratzilla terminal surface. Meteorite owns the page, labels, theming shell, and host element. Ratzilla owns the Ratatui terminal surface, render loop, backend, event handlers, and terminal-cell input inside that host. This is not native Dioxus component reuse and does not mark Meteorite native DOM parity complete.

## Mount contract

`ratcore::subwayrat_web_renderer` defines a data-first `EmbeddedRatzillaMountDescriptor` with:

- stable Meteorite host element ID;
- selected shared fixture/widget ID;
- backend label (`dom` for this slice);
- initial size;
- resize, focus, input, and lifecycle policy labels.

`evaluate_embedded_ratzilla_mount` validates descriptors against shared browser fixture facts and active mount keys. The pure validator rejects missing host IDs, missing fixture IDs, unsupported backends, zero-sized hosts, duplicate host mount keys, unsupported fixtures, and unsupported lifecycle operations.

`rat-ratzilla` exposes a thin shell API that builds descriptors from the shared browser catalog. `met-showcase` consumes the same pure descriptor and displays the mount status, fixture facts, input policy, and boundary label.

## Shared catalog and input boundary

Embedded content is selected from `ratcore::showcase_fixtures` browser catalog rows, so fixture IDs, labels, renderer labels, support status, evidence text, and launch context stay aligned with the Ratzilla web showcase.

Keyboard and mouse input stay renderer-owned inside the Ratzilla terminal surface. Meteorite may focus and frame the host, but it does not reinterpret terminal-cell hit testing or mutate Subwayrat widget state through unrelated Dioxus handlers.

## Parity validation

`ratcore::renderer_parity::validate_embedded_ratzilla_surface_rows` validates rows with separate columns for:

- Subwayrat terminal;
- Subwayrat Ratzilla;
- Meteorite embedded Ratzilla;
- Meteorite native DOM.

The validator rejects rows that mark Meteorite native DOM parity complete using only embedded Ratzilla evidence. This keeps embedded interop evidence useful without hiding native DOM projection gaps.

## Validation

Focused checks run for this slice:

```bash
./tools/check-workspace.sh ratcore
nix develop ./ratcore -c cargo test -p rat-ratzilla
./tools/check-workspace.sh met-showcase
```

Positive tests cover accepted mount descriptors, shared catalog projection, `met-showcase` boundary labels, and a native Ratzilla render smoke that includes embedded mount status. Negative tests cover missing host, duplicate mount, zero-sized host, unsupported backend, unsupported fixture, unsupported lifecycle, and invalid native-DOM parity claims based only on embedded evidence.
