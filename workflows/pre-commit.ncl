# Lattice V4 diff-routed concurrent pre-commit verification DAG for brittonr/rats.
#
# Installed via `lattice pre-commit --install` (replaces legacy `.pre-commit-config.yaml`).
# Enforces fail-closed hygiene (secrets, vault policy, host-path leaks, lockfile SSH URLs),
# Nickel contract checks, strict Lattice workflow linting, Cairn policy validation,
# Octet FULL DENY (Tier-0 pure-core + workspace guards + full 76-lint Dylint deny gate +
# seam/domain-boundary bans), and Vein (V4 staged pre-commit guard + semantic/Nickel/Rust-Nickel drift).
#
# Validate:
#   lattice pre-commit prelude --check workflows/pre-commit-prelude.ncl
#   lattice lint --strict workflows/pre-commit.ncl
#   lattice sim --all-branches workflows/pre-commit.ncl
let prelude = import "./pre-commit-prelude.ncl" in

prelude.build_standard_workflow {
  name = "rats-pre-commit",
  description = "Diff-routed concurrent Lattice V4 pre-commit DAG for brittonr/rats with full-deny Octet and Vein gates.",
  created = "2027-01-01T00:00:00Z",
  modified = "2027-01-01T00:00:00Z",
  hygiene_command = prelude.hygiene_cmd {
    ban_lock_ssh = true,
    ban_secrets = true,
    check_vault_policy = true,
    ban_host_paths = true,
    exclude_paths = ["docs/", "tools/", "kiln/", "workflows/", "cairn-policy/", "crates/rats-verify/", "xtask/"],
  },
  gates = [
    {
      id = "nickel",
      label = "nickel-check-staged",
      rule = "*.ncl",
      timeout_secs = 60,
      command = "lattice pre-commit nickel-check --typecheck lib/repo_manifest.ncl --eval mantle.devshell.ncl --eval mantle.ncl --eval .cairn/claim-units.ncl --eval kiln/verification-profile.ncl --eval kiln/mantle-build-profile.ncl --eval workflows/pre-commit.ncl --eval workflows/verify-workspace.ncl --eval workflows/performance-suite.ncl --eval workflows/browser-and-portability.ncl --eval workflows/quality-and-octet.ncl --eval workflows/mantle-kiln-ratchet.ncl --eval workflows/rats-master.ncl",
    },
    {
      id = "lattice_workflows",
      label = "lattice-strict-workflow-lint",
      rule = "workflows/:.ncl",
      timeout_secs = 60,
      command = "nu -c '^lattice pre-commit prelude --check workflows/pre-commit-prelude.ncl; ^lattice lint workflows/pre-commit.ncl --strict; ^lattice lint workflows/verify-workspace.ncl --strict; ^lattice lint workflows/performance-suite.ncl --strict; ^lattice lint workflows/browser-and-portability.ncl --strict; ^lattice lint workflows/quality-and-octet.ncl --strict; ^lattice lint workflows/mantle-kiln-ratchet.ncl --strict; ^lattice lint workflows/rats-master.ncl --strict'",
    },
    {
      id = "cairn",
      label = "cairn-policy-check",
      rule = ".cairn/,cairn-policy/",
      timeout_secs = 60,
      command = "cairn check --root . >/dev/null",
    },
    {
      id = "octet_pure_core",
      label = "octet-pure-core-full-deny",
      rule = "ratcore/src/:.rs,dylint.toml,.cargo/config.toml,tools/vein_octet_precommit.nu",
      timeout_secs = 90,
      command = "# lattice:index-only\nnu tools/vein_octet_precommit.nu octet-guard --mode pure-core --staged",
    },
    {
      id = "octet_workspace",
      label = "octet-workspace-full-deny",
      rule = "crates/:.rs,xtask/src/:.rs,subwayrat/crates/:.rs,meteorite/crates/:.rs,iced/crates/:.rs,splat/crates/:.rs,mobile/folio/:.rs,dylint.toml,.cargo/config.toml,tools/vein_octet_precommit.nu",
      timeout_secs = 90,
      command = "# lattice:index-only\nnu tools/vein_octet_precommit.nu octet-guard --mode workspace --staged",
    },
    {
      id = "octet_full_deny",
      label = "octet-dylint-full-deny",
      rule = "Cargo.toml,Cargo.lock,dylint.toml,.cargo/config.toml,ratcore/:.rs,crates/:.rs,xtask/:.rs,subwayrat/:.rs,meteorite/:.rs,iced/:.rs,splat/:.rs,tools/pre-commit-octet.sh,tools/octet-baseline-stable-ids.txt",
      timeout_secs = 300,
      command = "nu tools/vein_octet_precommit.nu octet-full-deny",
    },
    {
      id = "octet_seams",
      label = "octet-seams-and-domain-bans",
      rule = "ratcore/:.rs,crates/:.rs,subwayrat/:.rs,meteorite/:.rs,iced/:.rs,splat/:.rs,*.ncl,tools/vein_octet_precommit.nu",
      timeout_secs = 90,
      command = "nu tools/vein_octet_precommit.nu octet-seams --staged",
    },
    {
      id = "vein_pre_commit",
      label = "vein-v4-staged-guard",
      rule = "ratcore/:.rs,crates/:.rs,xtask/:.rs,subwayrat/:.rs,meteorite/:.rs,iced/:.rs,splat/:.rs,mobile/folio/:.rs,*.ncl,workflows/:.ncl,tools/vein_octet_precommit.nu",
      timeout_secs = 90,
      command = "# lattice:index-only\nnu tools/vein_octet_precommit.nu vein-precommit",
    },
    {
      id = "vein_drift",
      label = "vein-semantic-and-nickel-drift",
      rule = "ratcore/:.rs,crates/:.rs,subwayrat/:.rs,meteorite/:.rs,iced/:.rs,splat/:.rs,mobile/folio/:.rs,*.ncl,kiln/:.ncl,cairn-policy/:.ncl,tools/vein_octet_precommit.nu",
      timeout_secs = 90,
      command = "nu tools/vein_octet_precommit.nu vein-drift",
    },
  ],
}
