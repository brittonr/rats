# Canonical unified Mantle repository manifest (`mantle.repo.v1`) for brittonr/rats.
#
# Replaces legacy `nix develop` devshells with a single zero-Nix, typechecked
# Nickel source of truth unifying:
# - `devShell` (directly importing `mantle.devshell.ncl`)
# - `packages` (`rat-showcase`, `met-showcase`, `iced-showcase`, `rats-xtask`)
# - `checks` (zero-Nix devshell, ratchet, workspace metadata, ratcore, hygiene, and Octet checks)
# - `ratchets` (zero-headroom ceilings across Nix files, TCB suppressions, and devShell latency)
# - `workflows` (Lattice verification and ratchet workflows under `workflows/*.ncl`)
#
# Validate:
#   nickel typecheck lib/repo_manifest.ncl mantle.devshell.ncl mantle.ncl
#   mantle eval mantle.devshell.ncl >/dev/null && mantle eval mantle.ncl >/dev/null

let { MantleRepoManifest, .. } = import "lib/repo_manifest.ncl" in
let devshell = import "mantle.devshell.ncl" in

{
  schema = "mantle.repo.v1",

  repo = {
    org = "brittonr",
    name = "rats",
    edition = "2024",
  },

  devShell = devshell,

  packages = {
    rat-showcase = {
      bin = "rat-showcase",
      crate = "rat-showcase",
      arch = "x86_64-linux",
      store_prefix = "/mantle/store",
      hermetic_sandbox = true,
    },
    met-showcase = {
      bin = "met-showcase",
      crate = "met-showcase",
      arch = "x86_64-linux",
      store_prefix = "/mantle/store",
      hermetic_sandbox = true,
    },
    iced-showcase = {
      bin = "iced-showcase",
      crate = "iced-showcase",
      arch = "x86_64-linux",
      store_prefix = "/mantle/store",
      hermetic_sandbox = true,
    },
    rats-xtask = {
      bin = "rats-xtask",
      crate = "rats-xtask",
      arch = "x86_64-linux",
      store_prefix = "/mantle/store",
      hermetic_sandbox = true,
    },
  },

  checks = {
    devshell_check = {
      command = ["nu", "tools/mantle_shell.nu", "--check", "--json"],
      timeout_secs = 30,
      nix_invocations_cap = 0,
      description = "Zero-Nix Mantle devShell tool and pkg-config verification (< 1000ms)",
    },
    nix_elimination_ratchet = {
      command = ["nu", "tools/nix_elimination_ratchet.nu", "--json"],
      timeout_secs = 60,
      nix_invocations_cap = 0,
      description = "Monotonic zero-Nix Mantle manifest, devShell, and entrypoint ratchet",
    },
    workspace_metadata = {
      command = ["bash", "tools/check-workspace.sh", "metadata"],
      timeout_secs = 60,
      nix_invocations_cap = 0,
      description = "Workspace and legacy sub-workspace cargo metadata verification via Mantle",
    },
    ratcore = {
      command = ["bash", "tools/check-workspace.sh", "ratcore"],
      timeout_secs = 300,
      nix_invocations_cap = 0,
      description = "Shared ratcore pure-logic formatting and unit test gate via Mantle",
    },
    hygiene = {
      command = ["bash", "tools/check-workspace-hygiene.sh", "."],
      timeout_secs = 60,
      nix_invocations_cap = 0,
      description = "Workspace hygiene inventory and manifest invariant checks",
    },
    octet_quality = {
      command = ["bash", "tools/pre-commit-octet.sh"],
      timeout_secs = 600,
      nix_invocations_cap = 0,
      description = "Octet Tiger Style pre-commit quality gate via Mantle",
    },
  },

  ratchets = {
    max_nix_files = 4,
    max_allow_suppressions = 8,
    max_remove_dir_all_sites = 0,
    min_verus_proofs = 0,
    max_devshell_wall_ms = 1000,
  },

  workflows = [
    {
      name = "verify-workspace",
      repo = "brittonr/rats",
      path = "workflows/verify-workspace.ncl",
    },
    {
      name = "performance-suite",
      repo = "brittonr/rats",
      path = "workflows/performance-suite.ncl",
    },
    {
      name = "browser-and-portability",
      repo = "brittonr/rats",
      path = "workflows/browser-and-portability.ncl",
    },
    {
      name = "quality-and-octet",
      repo = "brittonr/rats",
      path = "workflows/quality-and-octet.ncl",
    },
    {
      name = "mantle-kiln-ratchet",
      repo = "brittonr/rats",
      path = "workflows/mantle-kiln-ratchet.ncl",
    },
    {
      name = "rats-master",
      repo = "brittonr/rats",
      path = "workflows/rats-master.ncl",
    },
  ],
} | MantleRepoManifest
