# Package inventory and graduation

`docs/package-inventory.tsv` is the checked source of truth for every workspace
member. It records the package name, inventory role, maturity, publication
intent, declared target scope, and documentation entrypoint. Ownership is
derived from the package stack: `rat-*`, `subwayrat`, and `splat-core` belong to
`subwayrat-maintainers`; `met-*` and `meteorite` belong to
`meteorite-maintainers`; `iced-*` and `rats-iced` belong to
`iced-maintainers`; the kernel, simulation, verification, workbench, and
automation packages belong to `ratcore-maintainers`.

r[facade_crates.set]

## Roles

| Role | Meaning |
| --- | --- |
| `evidence-fixture` | Tests, harnesses, benchmarks, and evidence capture. Non-publishable. |
| `public-library` | A reusable library with its own API. |
| `facade` | A re-export-only entry point over `public-library` members of one stack. |
| `application` | A shell, showcase, starter, or workbench. Non-publishable. |

## Facade set

The workspace has exactly three `facade` packages: `subwayrat`
(`subwayrat/crates/subwayrat`), `meteorite` (`meteorite/crates/meteorite`), and
`rats-iced` (`iced/crates/rats-iced`). `ratcore` and `rats-sim` are curated
kernel/engine entry points and remain `public-library`; they are listed in the
same inventory.

r[facade_crates.reexport_only]

A facade may contain only `pub use` statements, documentation comments, and
feature declarations. It must not define types, functions, traits, constants,
macros, or modules, and it must not re-export `evidence-fixture`,
`application`, `rats-verify`, or `rats-xtask` packages. Every facade dependency
must be a `public-library` member of that facade's own stack (`rat-*`, `met-*`,
or `iced-*`), and every dependency must be re-exported exactly by its crate
name. `cargo xtask hygiene` rejects a re-export-only package that is missing
from the inventory, a facade item that defines behavior, a member from another
role or stack, and any mismatch between declared dependencies and re-exports.

## Graduation ladders

r[facade_crates.graduation]

Maturity advances only `experimental → preview → maintained`. Publication
advances only `not-approved → approved → published`. Unknown values and
publication above the maturity (for example `preview` plus `published`) fail
the rail.

### `maintained`

A `public-library` or `facade` row claiming `maintained` must have every
criterion below. Missing evidence is reported criterion by criterion, naming
the package and the unmet criterion.

| Criterion | Evidence source |
| --- | --- |
| Named owner | The stack ownership table above and the owning team name. |
| Documented public API | The `documentation` entrypoint exists and names the package. |
| Package-scoped rails | `tools/check-<package>.sh` exists, or the documentation carries a `r[<package_with_underscores>.` marker. |
| Host-portability cells | Every declared target maps to a `supported` cell in the checked host-portability matrix for a profile that contains the package. |
| Two consumers | At least two workspace packages normally depend on it, and at least one consumer is not a `*-showcase` package. |

### `approved`

A package claiming `approved` together with `maintained`, or claiming
`published`, must additionally have:

| Criterion | Evidence source |
| --- | --- |
| Owner decision | A recorded owner decision in the documentation or a package requirement marker. |
| Semver policy | A written semver policy in the documentation or a package requirement marker. |
| MSRV | The package manifest declares `rust-version`. |
| License and notice audit | The manifest declares a license and the repository records the audit. |
| `cargo package` | A recorded passing package receipt. |

An `approved` row that is still `preview` records publication intent. The
kernel readiness checks are implemented by
`cargo xtask check ratcore-publication` and documented in
`docs/ratcore-publication.md`. No package is `published`, and this document
does not authorize publication.

### Publication decision record

`docs/publication-decisions.tsv` records the owner's decision for a package:
`hold` (intent only) or `publish`, with the covered version, named owner, and
decision date. A `published` inventory row requires a `publish` decision at
the package's manifest version; `hold` keeps the row `approved`. The parser
and rule live in `rats_verify::graduation`, and `cargo xtask hygiene` enforces
them. No automated job may run `cargo publish`;
`cargo xtask check ratcore-publication` fails naming any workflow or script
that does.

### Facade minimum

A facade may not exceed the minimum maturity or publication of its members. If
any member is `preview`, the facade is at most `preview`; if any member is
`not-approved`, the facade is at most `not-approved`. A facade with no members,
an unlisted member, or a non-`public-library` member fails the rail.

## Enforcement

`cargo xtask hygiene` reads Cargo metadata, this inventory, package library
roots, documentation text, package manifests, the publication decision
record, and the checked `docs/generated/host-portability-matrix` views. Pure
policy lives in `rats_verify::hygiene` and `rats_verify::graduation`;
filesystem and process access stay in `rats-xtask`. Focused unit tests cover
the facade scanner, facade membership and surface agreement, ladder values,
every maintained and approval criterion, the publication decision rule, and
the facade minimum.

This inventory classifies packages and records intents. It does not claim OS
support, publication, downstream compatibility, or that a promoted package's
documentation, rails, or host cells are fresh unless the corresponding checked
evidence says so.
