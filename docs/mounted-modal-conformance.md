# Mounted modal-dialog conformance

This profile closes the issue #5 modal focus evidence gap for the Meteorite
dialog. Ratcore still owns accepted dialog policy and focus-return intents.
Meteorite owns DOM modal enforcement, and the browser receipt records what
Chromium actually did. The fixture mounts `met_overlay::dialog::Dialog`, the
production wrapper around `dioxus_primitives::dialog` at revision
`ccdb07f69383de008a0afadda0e5ab7ec14c1a9c`.

## Why the wrapper, not the dependency

The reviewed primitive publishes `role="dialog"`, `aria-modal="true"`, and
`aria-labelledby`/`aria-describedby` references, focuses the first focusable
descendant through its `focus-trap.js` asset, and restores the element that was
active when that trap was created. Three facts are not enforceable from the
primitive alone:

- its Tab listener is attached to the dialog content, so focus that has escaped
  the content is not brought back;
- its Escape listener is one document-level listener per open content, so two
  simultaneously open dialogs both close on one Escape;
- the documented `open: signal()` call shape converts the boolean into a fresh
  signal on every render, which the primitive's control memo never observes.

`met_overlay::dialog::Dialog` therefore owns one shared document capture
listener and one instance stack. It records the invoker synchronously when the
instance opens, cycles Tab and Shift+Tab over every focusable descendant in
both directions, redirects escaped focus back to the first control, stops Tab
and Escape before the primitive listener, closes only the top instance, and
restores the recorded invoker on close. Reopening the same instance replaces
its stack entry. The wrapper mirrors the incoming controlled value into one
stable signal, so a closed dialog actually opens. `DialogDismiss` is an
always-enabled named dismiss control that closes through the same primitive
context.

No source region was copied from another project. The fixed-trap behavior is
implemented in this repository as bounded generated JavaScript, and the
primitive dependency is unchanged.

## Closed scenario

`met_overlay::mounted_modal::BrowserMountedModalFixture` mounts:

- a background action group with its own keydown counter;
- two invokers that control two independent `Dialog` instances;
- a primary dialog containing a text field, a confirm action, a cancel action,
  and a production dismiss control;
- a secondary dialog containing its own two actions and dismiss control.

The `mounted-modal.meteorite.v1` fixture exposes only stable ids and bounded
counters: open flags, close counts, action counts, dismiss count, background
key/click counts, and the field value. It provides no arbitrary DOM query,
selector language, or reusable automation API.

## Direct target receipt

`docs/generated/accessibility/browser-runtime-receipt.json` carries
`body.mounted_modal` with schema `rats.modal-focus.browser.v1` and scenario
`dialog.modal-focus-isolation.v1`. A direct harness run drives CDP keyboard and
pointer events against Chromium `149.0.7827.53` and proves:

- `role="dialog"` and `aria-modal="true"` on the rendered content;
- `aria-labelledby` and `aria-describedby` resolve to the visible title and
  description, and sibling instances reference distinct ids;
- the first focusable field receives initial focus after opening;
- Tab cycles field, confirm, cancel, dismiss, and wraps to the field;
- Shift+Tab wraps backwards from the field to the dismiss control and continues
  to cancel;
- Escape closes the dialog and returns focus to the invoker;
- a background control that is focused programmatically cannot receive the next
  Tab: focus is recaptured and the background keydown counter stays zero;
- the overlay's backdrop click closes and returns focus;
- with both instances open, one Escape closes only the most recently opened
  instance and the sibling remains open;
- the dismiss control is present, enabled, named, and closes its own dialog;
- reopening after close re-registers the instance and replaces its entry.

Two direct runs normalize byte-for-byte. The receipt contains only closed
fixture ids, status strings, and bounded counts; it contains no DOM, text
bodies, paths, timestamps, process ids, or screenshots.

## Non-claims

This profile is browser-automation delivery on Chromium on Linux. It is not
physical keyboard input, screen-reader operation, accessibility-tree
conformance, WCAG conformance, cross-browser behavior, Iced/native modal
behavior, application edit authorization, or whole-product readiness. It does
not claim that the primitive's own trap is sufficient: the receipt proves the
Meteorite wrapper's trap.

The Iced dialog adapter keeps an explicit non-claim adjacent to its view: it
publishes `FocusRequest` and `FocusReturn` intents for the application overlay
layer and executes neither. Its focus-intent test asserts exactly that
published intent and no executed focus.

## Validation

```sh
cargo test --offline -p met-overlay -p met-widgets -p iced-widgets -p ratcore
cargo fmt --check -p met-overlay -p met-widgets -p iced-widgets -p ratcore
cargo test --offline --manifest-path tools/browser-accessibility-harness/Cargo.toml
```

The runtime profile rebuilds the fixture, runs the harness twice, compares the
normalized bytes, and applies the separate `jq` block for `body.mounted_modal`
in `tools/check-browser-accessibility-runtime.sh`. The checked receipt is
regenerated once at integration; this document does not embed its bytes.
