{
  description = "meteorite -- UI component library for Dioxus";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    crane.url = "github:ipetkov/crane";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
    ratcore = {
      url = "github:brittonr/ratcore";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      rust-overlay,
      flake-utils,
      ratcore,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

        craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

        # Combine meteorite source with ratcore (path dep at ../ratcore)
        rawSrc = pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./rust-toolchain.toml
            ./rustfmt.toml
            (pkgs.lib.fileset.fileFilter (f: f.hasExt "rs" || f.hasExt "toml" || f.hasExt "css") ./crates)
          ];
        };

        src = pkgs.runCommand "meteorite-src" { } ''
          cp -r ${rawSrc} $out
          chmod -R u+w $out
          cp -r ${ratcore} $out/ratcore
          chmod -R u+w $out/ratcore
          # Rewrite path dep from ../ratcore to ./ratcore for sandbox.
          sed -i 's|path = "../ratcore"|path = "ratcore"|' $out/Cargo.toml
          # The ratcore input is a standalone workspace upstream; copied as a
          # path dependency under meteorite it must be package-only to avoid
          # nested Cargo workspace roots.
          awk '
            /^\[workspace(\.|\])/{ skip = 1; next }
            /^\[/{ skip = 0 }
            !skip { print }
          ' $out/ratcore/Cargo.toml > $out/ratcore/Cargo.toml.package
          mv $out/ratcore/Cargo.toml.package $out/ratcore/Cargo.toml
        '';

        nativeBuildInputs = with pkgs; [
          pkg-config
          clang
          mold
        ];

        buildInputs =
          with pkgs;
          [
            openssl
          ]
          ++ pkgs.lib.optionals pkgs.stdenv.isDarwin [
            pkgs.darwin.apple_sdk.frameworks.Security
            pkgs.darwin.apple_sdk.frameworks.SystemConfiguration
          ];

        cargoArtifacts = craneLib.buildDepsOnly {
          inherit src nativeBuildInputs buildInputs;
        };

        meteorite = craneLib.buildPackage {
          inherit
            src
            cargoArtifacts
            nativeBuildInputs
            buildInputs
            ;
        };

        meteoriteFmtPackages = [
          "meteorite"
          "met-core"
          "met-widgets"
          "met-layout"
          "met-hooks"
          "met-table"
          "met-overlay"
          "met-tree"
          "met-command-palette"
          "met-datepicker"
          "met-markdown"
          "met-docking"
          "met-cache"
          "met-leaderkey"
          "met-showcase"
        ];
        meteoriteFmtArgs = builtins.concatStringsSep " " (
          map (package: "-p ${package}") meteoriteFmtPackages
        );
      in
      {
        packages = {
          default = meteorite;
          meteorite = meteorite;
        };

        checks = {
          inherit meteorite;

          nextest = craneLib.cargoNextest {
            inherit
              src
              cargoArtifacts
              nativeBuildInputs
              buildInputs
              ;
            partitions = 1;
            partitionType = "count";
          };

          clippy = craneLib.cargoClippy {
            inherit
              src
              cargoArtifacts
              nativeBuildInputs
              buildInputs
              ;
            cargoClippyExtraArgs = "--all-targets -- -D warnings";
          };

          fmt = craneLib.cargoFmt {
            inherit src;
            cargoExtraArgs = meteoriteFmtArgs;
          };
        };

        devShells.default = craneLib.devShell {
          inherit buildInputs;

          packages =
            with pkgs;
            [
              cargo-nextest
              cargo-watch
              rust-analyzer
              dioxus-cli
              trunk
              wasm-bindgen-cli
            ]
            ++ pkgs.lib.optionals pkgs.stdenv.isLinux [
              pkgs.binaryen
              pkgs.chromium
              pkgs.firefox
              pkgs.geckodriver
            ];

          inputsFrom = [ meteorite ];
        };
      }
    );
}
