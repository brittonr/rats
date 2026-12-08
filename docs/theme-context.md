# Theme context and scoped variables

`met-core` separates four concerns that are easy to conflate:

| Concern | Surface |
| --- | --- |
| Accepted theme value | `Theme` (`name`, `palette`, `tokens`) |
| Document styling | `ThemeProvider` with `emit_variables` and `emit_stylesheet` |
| Subtree or portal variables | `ThemeScope { selector, .. }` |
| Reading the current theme | `use_theme()` / `use_theme_signal()` |

The provider and the scope emit no wrapper element. Both render a `style`
element (when asked) followed by their children, so the child DOM position and
layout are the application's own.

## Standard styling

`ThemeProvider` with default props is the document path:

- `emit_variables: true` writes the palette and token custom properties at
  `:root`, including the `color-scheme` implied by `appearance`.
- `emit_stylesheet: true` writes the bundled Meteorite stylesheet.
- `theme` is provided to the subtree through context.

`Appearance` is independent of the display name. `Appearance::FromTheme` keeps
the legacy mapping, `Appearance::Light`/`Dark` pin the scheme, and
`Appearance::Inherit` emits no `color-scheme`, which is the right choice when
the host already sets one. Renaming a custom theme therefore cannot silently
change host form controls.

A changed `theme` prop reaches the provided signal and the emitted variables;
the provider does not consult the current HEAD, storage or the network.

## Context-only use

Applications that preserve their own visual identity set both flags to
`false`:

```rust
rsx! {
    ThemeProvider {
        theme,
        emit_variables: false,
        emit_stylesheet: false,
        appearance: Appearance::Inherit,
        App { }
    }
}
```

This path emits **zero style nodes** and **zero variables**. It provides only
the context value, so `use_theme()` works while every host-authored
`color-scheme`, typography rule, custom property and geometry is untouched. No
`!important` neutralizer is needed because nothing is emitted to fight.

## Externally served stylesheet

When the application serves the bundled CSS itself, call
`met_core::theme::meteorite_stylesheet()` at build time or serve the same asset
from its own pipeline, and mount the provider with
`emit_stylesheet: false`. The provider then emits neither a duplicate
stylesheet nor a second source of truth. Theme updates still arrive through
context and scoped variables; style-node counts stay constant across updates.

## Scoped variables

`ThemeScope` emits the variable block for an application-owned selector and
does not write `:root`:

```rust
rsx! {
    div { class: "pane-a",
        ThemeScope {
            theme: theme_a,
            selector: ".pane-a".to_string(),
            appearance: Appearance::Inherit,
            PaneContents { }
        }
    }
}
```

Two scopes with distinct themes therefore compute distinct `--met-*` values
without overwriting each other or the host root. Extra palette entries also
produce `{selector} .met-{key}` variant rules, so an `accent-a` variant exists
only inside the scope that defines it. A cross-scope variant class resolves to
nothing rather than inheriting another instance's color.

The selector is application configuration, not untrusted user input. Keep it
static per mount site.

## Overlay and portal scope

Portaled content is rendered outside the provider's DOM subtree, so inherited
custom properties do not reach it. Render a `ThemeScope` at the portal root and
point `selector` at the element that owns the portaled content:

```rust
rsx! {
    div { class: "overlay-root",
        ThemeScope {
            theme: dialog_theme,
            selector: ".overlay-root".to_string(),
            appearance: Appearance::Inherit,
            DialogContents { }
        }
    }
}
```

This is a variable-scoping mechanism, not a portal implementation. It does not
move nodes, create a stacking context, manage focus, or guarantee that an
overlay library keeps the class on the root it actually portals into. Those
remain the application's responsibility.

## Lifecycle

The provider owns one context signal and one effect that forwards theme prop
changes. Unmounting it removes the context and its observer; remounting creates
exactly one new signal and effect. Updates do not accumulate style nodes or
duplicate subscriptions. The mounted-browser scenario checks this with an
effect-run counter and a constant style-node count across update, unmount and
remount.

## Mounted-browser evidence

`BrowserMountedThemeScopeFixture` mounts:

- an authored host root and an identical baseline root, both with
  `color-scheme`, `font-family`, `--host-accent` and fixed geometry;
- a context-only provider with an observer;
- two scoped instances with different palettes and different extra variants;
- an application-served stylesheet with a context-only provider and dynamic
  theme delivery;
- a portal root outside the provider subtree;
- the standard provider with default flags.

The Chromium scenario records `mounted_theme_scope` with schema
`rats.theme-scope.browser.v1`. It asserts zero direct style children in the
context-only host, unchanged host geometry and computed values against the
baseline, scope-local variables and variant rules, a portal-scope value, the
standard provider's variables and stylesheet, constant style-node counts across
update/unmount/remount, and no scoped `!important`.

## Non-claims

This contract and its browser scenario do **not** claim:

- cross-browser, Firefox, Safari, native, Iced or AccessKit parity;
- screen-reader usability, focus management or portal stacking;
- shadow-DOM theming or CSS `@layer` interaction;
- that an arbitrary application stylesheet cannot override the emitted custom
  properties;
- GPU paint cost, physical input latency or frame timing;
- that `ThemeScope` itself portals, traps focus or manages overlay lifecycle.
