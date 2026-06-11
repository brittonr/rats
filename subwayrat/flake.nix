{
  description = "subwayrat — TUI widget library for ratatui";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    unit2nix.url = "github:brittonr/unit2nix";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      nixpkgs,
      unit2nix,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};

        ws = unit2nix.lib.${system}.buildFromUnitGraphAuto {
          inherit pkgs;
          src = ./.;
          externalSources = {
            "../ratcore" = ../ratcore;
          };
        };
      in
      {
        packages = {
          default = ws.workspaceMembers."rat-showcase".build;
          rat-showcase = ws.workspaceMembers."rat-showcase".build;
          all = ws.allWorkspaceMembers;
        }
        // builtins.mapAttrs (_: m: m.build) ws.workspaceMembers;

        devShells.default = pkgs.mkShell {
          inputsFrom = [ ws.workspaceMembers."rat-showcase".build ];
          packages = [
            pkgs.cargo
            pkgs.rustc
            pkgs.rust-analyzer
            pkgs.clippy
            pkgs.rustfmt
            unit2nix.packages.${system}.unit2nix
          ];
        };
      }
    );
}
