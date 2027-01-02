# Cairn Policy Provenance (`brittonr/rats`)

`contracts.ncl`, `upstream-default.ncl`, `lifecycle-store-contracts.ncl`, and
`nominal-evidence-identities.ncl` are pinned snapshots from upstream Cairn
revision `ea31209158db4774216f438bc876a8aeefb26009`
(source NAR `sha256-oblfZaXqwHF/q8+MPZuz4P0i23r8W6VoCzDNvKXm0vE=`).

`default.ncl` overlays `rats-default` traceability roots across the unified
workspace (`ratcore`, `crates`, `xtask`, `subwayrat/crates`, `meteorite/crates`,
`iced/crates`, `splat/crates`, `workflows`, `kiln`, `themes`, `tools`, and
`docs/kiln-lattice-mantle.md`) while keeping the upstream lifecycle, workflow
(including the required `outcome-machine` workflow profile alongside
`spec-driven`, `assurance`, and `no-spec-delta`), receipt, and validation
policy unmodified.

## Regenerating `cairn-policy/generated/cairn-policy.json`

```console
cairn policy export --source cairn-policy/default.ncl --output cairn-policy/generated/cairn-policy.json
cairn check --root .
```

The snapshot supplies policy structure only. It does not transfer Cairn
correctness, Rats correctness, release authority, or evidence authority.
