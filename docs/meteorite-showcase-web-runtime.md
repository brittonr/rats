# Meteorite showcase browser runtime evidence

## Claim and boundary

`met-showcase` is a production Dioxus application shell that builds for the exact `wasm32-unknown-unknown` target, produces a real Dioxus web bundle, mounts in exact Chromium, and accepts the bounded interactions below without browser-console, page, or runtime failure. This is a separate `meteorite-showcase-web` profile; it does not relabel the reusable `meteorite-web` component slice or compile-only `meteorite-components-wasm` profile.

The application remains the authority for state and effects. Ratcore owns only profile/catalog facts and evidence rules. The harness serves static bundle files and drives a browser; no reusable crate starts a server, launches a browser, reads process state, or persists evidence.

## Maintained command

```bash
./tools/check-workspace.sh meteorite-showcase-web
```

The root profile runs, fail-closed:

1. package formatting and all native `met-showcase` tests;
2. exact `cargo check --target wasm32-unknown-unknown -p met-showcase`;
3. harness formatting, four malformed-input/self-tests, and direct harness compilation;
4. `dx build --platform web` of `meteorite/crates/met-showcase`;
5. static checks for `index.html`, Dioxus JavaScript glue, and `wasm/met-showcase_bg.wasm`;
6. two independent mounted-render runs and two independent interaction runs in exact Chromium;
7. deterministic accepted-state comparison across repetitions;
8. missing-browser and missing-bundle negative cases, including rejection of stale success artifacts; and
9. comparison with the bounded checked receipt at [`generated/meteorite-web-runtime/receipt.json`](generated/meteorite-web-runtime/receipt.json).

The generated bundle and raw run artifacts stay under `target/meteorite-showcase-web/`; they are evidence inputs, not checked repository artifacts.

## Mounted acceptance scenarios

Stable `data-met-*` markers are rendered by the production application in `meteorite/crates/met-showcase/src/main.rs`. They expose bounded state, not copied content or raw event logs. The harness waits for the mounted marker and verifies:

| Scenario | Input | Accepted postcondition |
| --- | --- | --- |
| Initial mount | load production bundle | `data-met-showcase-ready="true"`, dark theme, overview tab, closed dialog, zero pointer/keyboard counts |
| Theme transition | click `#met-runtime-theme` | theme changes from `dark` to `light` |
| Pointer path | click `#met-runtime-pointer` | pointer acceptance count becomes exactly `1` |
| Keyboard path | focus `#met-runtime-keyboard`, synthesize Enter keydown/keyup | keyboard acceptance count becomes exactly `1` |
| Selection | click `#met-runtime-tab-details` | selected tab becomes `details` |
| Overlay lifecycle | click `#met-runtime-dialog-open`, observe open marker, then close | the harness proves an intermediate open state and final closed state |
| Disabled rejection | synthesize a click against disabled `#met-runtime-disabled` | rejection counter remains exactly `0`; event delivery alone is not success |

Unexpected `Runtime.exceptionThrown`, failed network loading, severe browser logs, `console.error`, JavaScript error/rejection text, server failure, timeout, missing marker, or wrong postcondition fails the run. Browser processes use an isolated temporary profile; the process group is terminated and reaped after each pass or failure.

## Receipt and privacy

The checked receipt records schema/profile/package, exact target and runner, exact Chromium version, Git source revision, bounded source/package/command/bundle hashes, pass grades, fixed scenario outcomes, and fixed non-claims. It does not retain raw DOM, console text, browser profile data, environment dumps, credentials, timestamps, random ports, absolute user paths, or stderr. Raw DOM/stderr exist only below ignored `target/` diagnostics.

The broader host-portability matrix has separate compile and browser-runtime requirements for this profile. A cell is supported only by fresh direct receipts matching source, package-set, command, target, grade, and runner policy.

## Limitations

This evidence is intentionally narrow. It is **not**:

- every Meteorite component, route, responsive layout, or edge case;
- another browser engine, browser version, operating system, or architecture;
- accessibility-tree, screen-reader, keyboard-navigation completeness, visual/screenshot, performance, security, release, or downstream-application evidence;
- proof that synthesized DevTools input is identical to physical input; or
- authority to claim browser support for reusable packages outside their own maintained profiles.

Pinned Chromium is a reproducible local/CI evidence mechanism, not a general browser compatibility claim.
