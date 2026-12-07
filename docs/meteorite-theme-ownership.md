# Meteorite theme and stylesheet ownership

Meteorite separates four things an application may own independently:

1. **Theme context** — the accepted `Theme` value published to descendants.
2. **Variable emission** — where `--met-*` custom properties and extra-color
   variant rules are written.
3. **Bundled component CSS** — whether Meteorite's reset and component recipes
   are injected at all.
4. **Appearance** — the `color-scheme` value the document or a scope declares.

`ThemeProvider` keeps the historical document-level behavior by default.
`emit_variables`, `variable_scope`, `emit_stylesheet` and `appearance` are the
supported application-owned controls; `ThemeScope` emits only scoped variables.
No mode inserts a layout wrapper.

## Standard provider

Existing applications keep the current defaults:

```rust
rsx! {
    ThemeProvider { theme: my_theme,
        // application subtree
    }
}
```

- `emit_variables` defaults to `true` and writes `:root`.
- `emit_stylesheet` defaults to `true` and injects the bundled reset and
  component styles.
- `appearance` defaults to `Appearance::FromTheme`: a theme named `light` emits
  `color-scheme: light`, every other name (including custom names) emits
  `color-scheme: dark`.
- Extra-color palette and token entries become `--met-<key>` variables and
  `.met-<key>` variant rules at document scope.

This is the compatibility path. Standard fixtures continue to assert the
`:root` block, `color-scheme`, and bundled stylesheet.

## Context-only provider

An application that already has its own stylesheet, reset, typography and
colors can publish only the context:

```rust
rsx! {
    ThemeProvider {
        theme: my_theme,
        emit_variables: false,
        emit_stylesheet: false,
        appearance: Appearance::Inherit,
        // application subtree
    }
}
```

The provider inserts no style node, no `:root` rule, no `color-scheme`
declaration and no wrapper element. Host root styles, custom properties,
typography, sibling geometry and color scheme remain exactly as the
application wrote them. Components still read the accepted theme through
`use_theme`/`use_theme_signal`; they receive no Meteorite CSS unless the
application opts in.

Applications may still call `meteorite_stylesheet()` and serve the returned
text from an external stylesheet. Setting `emit_stylesheet: false` does not
require inline styles.

## Scoped variables

Two independently themed subtrees need independent variables. `variable_scope`
selects an application-owned selector instead of `:root`:

```rust
rsx! {
    ThemeProvider {
        theme: left_theme,
        variable_scope: Some(".comparison-pane-left".to_string()),
        emit_stylesheet: false,
        appearance: Appearance::Inherit,
        div { class: "comparison-pane-left", /* … */ }
    }
    ThemeProvider {
        theme: right_theme,
        variable_scope: Some(".comparison-pane-right".to_string()),
        emit_stylesheet: false,
        appearance: Appearance::Inherit,
        div { class: "comparison-pane-right", /* … */ }
    }
}
```

- Scoped output never writes `:root`.
- Extra-color variant rules are emitted beneath the scope, so one pane cannot
  overwrite another pane's `.met-<key>` variants.
- `ThemeScope` is the wrapper-free form for an application-owned subtree or a
  portal root:

```rust
rsx! {
    ThemeScope {
        theme: overlay_theme,
        selector: ".overlay-portal".to_string(),
        appearance: Appearance::Inherit,
        // portaled content, mounted under .overlay-portal
    }
}
```

`selector` is application configuration, not untrusted user CSS. It must name
the element that actually owns the portaled subtree; the component emits a
style node and the children, not a wrapper.

## Appearance is independent of the theme name

`Appearance` is explicit:

| Value | Result |
| --- | --- |
| `FromTheme` (default) | `light` name → light; every other name → dark. Legacy behavior. |
| `Light` | `color-scheme: light` even for a custom or dark-named theme. |
| `Dark` | `color-scheme: dark` even for a light-named theme. |
| `Inherit` | no `color-scheme` declaration; the host keeps its native value. |

Renaming a custom theme therefore does not silently change browser controls or
appearance. Built-in `Theme::light()`/`Theme::dark()` output is unchanged under
`FromTheme`.

## Overlays and portals

Meteorite's overlay components can render outside the provider's DOM subtree.
A context-only or scoped application must mount the portal root inside the same
theme scope, or emit `ThemeScope` at the portal root with the same accepted
theme and selector. Two context providers alone do not create independent CSS
scopes: the emitted selector must cover the portal's actual root. Scope
isolation is not claimed until the overlay host is checked against that
selector.

Use the same rule for generated variant rules: `.met-<key>` elements inside a
portal resolve `--met-<key>` from the portal root, not from the page root, when
the portal root carries the scoped variables.

## Application-owned styling path

The supported Kiln-style integration is:

1. `ThemeProvider { emit_variables: false, emit_stylesheet: false, appearance:
   Appearance::Inherit, .. }` around the application subtree.
2. Application CSS, typography, icons and layout stay in the application's own
   stylesheet and root attributes.
3. If scoped variables are required, add `variable_scope` or `ThemeScope` for
   each independently themed root and portal.
4. If some Meteorite component recipes are wanted, serve
   `meteorite_stylesheet()` externally or opt into `emit_stylesheet: true`;
   the reset is part of that bundle, so a host that must not receive the reset
   keeps `emit_stylesheet: false` and supplies only the component rules it
   adopts.

No `!important` layer is required to neutralize the provider, and no mode
changes the host document's selectors, root attributes or `color-scheme`
unless the application explicitly selects that output.

## Ownership and tests

- Context publication follows the controlled-widget default: the accepted theme
  is a prop from the application. The provider republishes it to descendants
  and does not maintain a second independent theme policy or write back to the
  caller.
- `met-core` tests cover context-only emission, scoped selectors, absence of
  `:root`, explicit appearance, legacy custom-name behavior, and wrapper-free
  children. Mounted-browser computed-style and portal-isolation checks remain a
  separate evidence class and are not implied by those unit tests.
- Standard-provider fixtures retain their accepted appearance and behavior.
