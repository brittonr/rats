{
  description = "Rats showcase launchers";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      nixpkgs,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};

        workspaceGuard = ''
          workspace_root="$PWD"
          while [[ "$workspace_root" != "/" ]]; do
            if [[ -f "$workspace_root/Cargo.toml" \
              && -f "$workspace_root/ratcore/flake.nix" \
              && -f "$workspace_root/subwayrat/flake.nix" \
              && -f "$workspace_root/meteorite/flake.nix" ]]; then
              break
            fi
            workspace_root="$(dirname "$workspace_root")"
          done

          if [[ "$workspace_root" == "/" ]]; then
            echo "showcase: run this app from the Rats workspace or one of its subdirectories" >&2
            exit 1
          fi
        '';

        ratShowcaseLauncher = pkgs.writeShellApplication {
          name = "rat-showcase";
          runtimeInputs = [ pkgs.nix ];
          text = ''
            ${workspaceGuard}
            cd "$workspace_root"
            exec nix develop "$workspace_root/ratcore" -c env \
              CARGO_TARGET_DIR="$workspace_root/target/subwayrat-cargo-check" \
              RUSTC_WRAPPER= \
              RUSTC_WORKSPACE_WRAPPER= \
              cargo run --manifest-path "$workspace_root/Cargo.toml" -p rat-showcase -- "$@"
          '';
        };

        metShowcaseLauncher = pkgs.writeShellApplication {
          name = "met-showcase";
          runtimeInputs = [ pkgs.nix ];
          text = ''
            ${workspaceGuard}
            cd "$workspace_root/meteorite/crates/met-showcase"
            exec nix develop "$workspace_root/meteorite" -c dx serve "$@"
          '';
        };

        ratRatzillaLauncher = pkgs.writeShellApplication {
          name = "rat-ratzilla";
          runtimeInputs = [ pkgs.nix ];
          text = ''
            ${workspaceGuard}
            cd "$workspace_root/subwayrat/crates/rat-ratzilla"
            exec nix develop "$workspace_root/meteorite" -c \
              trunk serve --config Trunk.toml "$@"
          '';
        };

        ratShowcaseApp = {
          type = "app";
          program = "${ratShowcaseLauncher}/bin/rat-showcase";
          meta.description = "Run the native Subwayrat terminal showcase";
        };

        metShowcaseApp = {
          type = "app";
          program = "${metShowcaseLauncher}/bin/met-showcase";
          meta.description = "Serve the Meteorite browser showcase";
        };

        ratRatzillaApp = {
          type = "app";
          program = "${ratRatzillaLauncher}/bin/rat-ratzilla";
          meta.description = "Serve the Subwayrat Ratzilla browser showcase";
        };
      in
      {
        apps = {
          default = ratShowcaseApp;
          rat-showcase = ratShowcaseApp;
          met-showcase = metShowcaseApp;
          rat-ratzilla = ratRatzillaApp;
        };

        # Dev-only environment for the pinned libghostty-vt 0.2.2 oracle.
        # It is intentionally separate from the application devshells: the
        # default workspace must never compile Zig or libghostty.
        devShells.ghostty-oracle = pkgs.mkShell {
          name = "rats-ghostty-oracle";
          packages = [
            pkgs.cacert
            pkgs.git
            pkgs.zig_0_15
          ];
        };
      }
    );
}
