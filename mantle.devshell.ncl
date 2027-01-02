# Declarative zero-Nix developer shell for brittonr/rats.
#
# Validated directly via `nickel typecheck` / `mantle eval mantle.devshell.ncl`
# (zero `nix` binary invoked) and consumed by `tools/mantle_shell.nu`.
let NonEmptyString =
  std.contract.from_predicate (fun s => std.is_string s && std.string.length s > 0)
in

let ToolSpec = {
  bin | NonEmptyString,
  description | NonEmptyString,
  store_name_prefixes | Array NonEmptyString,
  exclude_patterns | Array NonEmptyString | default = [".drv", "-musl-", "-aarch64-", "-doc", "-man", "-nls", "-dev"],
  version_args | Array NonEmptyString | default = ["--version"],
}
in

let PkgConfigSpec = {
  package | NonEmptyString,
  pc_file | NonEmptyString,
  description | NonEmptyString,
  store_name_prefixes | Array NonEmptyString,
  required_suffix | String | default = "",
  exclude_patterns | Array NonEmptyString | default = [".drv", "-musl-", "-aarch64-"],
  subdir | NonEmptyString | default = "lib/pkgconfig",
}
in

let DevShell = {
  schema | std.contract.Equal "mantle.devshell.v1",
  repo | NonEmptyString,
  nix_invocations_allowed | std.contract.Equal 0,
  store_roots | Array NonEmptyString,
  required_tools | { _ : ToolSpec },
  optional_tools | { _ : ToolSpec },
  pkgconfig_deps | { _ : PkgConfigSpec },
  env_policy | {
    RUSTC_WRAPPER | String,
    RUSTC_WRAPPER_OPT_IN | NonEmptyString,
    CARGO_INCREMENTAL | std.contract.Equal "0",
    TMPDIR | NonEmptyString,
    OPENSSL_PKG_CONFIG_AUTO | Bool,
  },
  linker_policy | {
    linker | NonEmptyString,
    mold_flag | NonEmptyString,
  },
}
in

{
  schema = "mantle.devshell.v1",
  repo = "brittonr/rats",
  nix_invocations_allowed = 0,
  store_roots = [
    "/mantle/store",
    "/nix/store",
  ],
  required_tools = {
    rustc = {
      bin = "rustc",
      description = "Rust compiler for ratcore, subwayrat, meteorite, iced, and splat crates",
      store_name_prefixes = ["rust-default-", "rustc-"],
    },
    cargo = {
      bin = "cargo",
      description = "Cargo unified workspace build and test driver",
      store_name_prefixes = ["rust-default-", "cargo-"],
    },
    clang = {
      bin = "clang",
      description = "Clang C/C++ compiler and linker driver (preferred wrapper for crt/glibc sysroot)",
      store_name_prefixes = ["clang-wrapper-", "clang-"],
    },
    mold = {
      bin = "mold",
      description = "Fast ELF linker used via -C link-arg=-fuse-ld=mold",
      store_name_prefixes = ["mold-unwrapped-wrapper-", "mold-"],
    },
    pkg-config = {
      bin = "pkg-config",
      description = "Native library discovery for openssl-sys, zlib, and system crates",
      store_name_prefixes = ["pkg-config-wrapper-", "pkg-config-"],
    },
    ar = {
      bin = "ar",
      description = "Static archive tool for Rust/C native dependencies",
      store_name_prefixes = ["binutils-wrapper-", "llvm-binutils-wrapper-", "binutils-"],
    },
    git = {
      bin = "git",
      description = "Git CLI for workspace cargo dependencies and provenance checks",
      store_name_prefixes = ["git-2.", "git-"],
    },
    nu = {
      bin = "nu",
      description = "Nushell interpreter for pure-Nushell devshell and zero-Nix ratchets",
      store_name_prefixes = ["nushell-"],
    },
    nickel = {
      bin = "nickel",
      description = "Nickel configuration evaluator and contract verifier",
      store_name_prefixes = ["nickel-1.", "nickel-lang-1."],
    },
    jq = {
      bin = "jq",
      description = "JSON processor for verification receipts and browser-delivery manifests",
      store_name_prefixes = ["jq-"],
    },
    b3sum = {
      bin = "b3sum",
      description = "BLAKE3 content-addressing digest utility",
      store_name_prefixes = ["b3sum-"],
    },
  },
  optional_tools = {
    cargo-octet = {
      bin = "cargo-octet",
      description = "Octet Tiger Style lint and quality gate runner",
      store_name_prefixes = ["cargo-octet-"],
    },
    rustfmt = {
      bin = "rustfmt",
      description = "Rust 2024 source formatter",
      store_name_prefixes = ["rust-default-", "rustfmt-"],
    },
    clippy = {
      bin = "cargo-clippy",
      description = "Rust Clippy linter driver",
      store_name_prefixes = ["rust-default-", "clippy-"],
    },
    dx = {
      bin = "dx",
      description = "Dioxus CLI for building and serving the Meteorite browser showcase",
      store_name_prefixes = ["dioxus-cli-0.7.", "dioxus-cli-"],
      exclude_patterns = [".drv", "-musl-", "-aarch64-", "-doc", "-man", "-nls", "-dev", ".tar.gz", ".tar.xz"],
    },
    trunk = {
      bin = "trunk",
      description = "Trunk WASM bundler for the Subwayrat Ratzilla browser showcase",
      store_name_prefixes = ["trunk-"],
    },
    wasm-bindgen = {
      bin = "wasm-bindgen",
      description = "WebAssembly JS/DOM bindings generator for browser targets",
      store_name_prefixes = ["wasm-bindgen-cli-0.2.121", "wasm-bindgen-cli-"],
      exclude_patterns = [".drv", "-musl-", "-aarch64-", "-doc", "-man", "-nls", "-dev", ".tar.gz", "-vendor"],
    },
    wasm-opt = {
      bin = "wasm-opt",
      description = "Binaryen WebAssembly optimizer for browser delivery builds",
      store_name_prefixes = ["binaryen-"],
    },
    chromium = {
      bin = "chromium",
      description = "Headless Chromium browser for DOM/WASM smoke and accessibility receipts",
      store_name_prefixes = ["chromium-149.0.7827.53", "chromium-"],
      exclude_patterns = [".drv", "-musl-", "-aarch64-", "-doc", "-man", "-nls", "-dev", "-sandbox", ".patch"],
    },
    firefox = {
      bin = "firefox",
      description = "Firefox browser for multi-engine browser delivery verification",
      store_name_prefixes = ["firefox-"],
      exclude_patterns = [".drv", "-musl-", "-aarch64-", "-doc", "-man", "-nls", "-dev", ".tar.gz", ".tar.xz", ".source", "-unwrapped"],
    },
    geckodriver = {
      bin = "geckodriver",
      description = "WebDriver bridge for Firefox browser delivery verification",
      store_name_prefixes = ["geckodriver-"],
    },
    rg = {
      bin = "rg",
      description = "Ripgrep fast source scanner for policy and hygiene checks",
      store_name_prefixes = ["ripgrep-"],
      exclude_patterns = [".drv", "-musl-", "-aarch64-", "-doc", "-man", "-nls", "-dev", "completions"],
    },
    cairn = {
      bin = "cairn",
      description = "Cairn change-policy and verification CLI",
      store_name_prefixes = ["cairn-"],
    },
    lattice = {
      bin = "lattice",
      description = "Lattice typed DAG workflow linter, planner, and simulator",
      store_name_prefixes = ["lattice-"],
    },
    kiln-fleet = {
      bin = "kiln-fleet",
      description = "Kiln multi-agent claim and coordination CLI",
      store_name_prefixes = ["kiln-fleet-", "kiln-"],
    },
    mantle = {
      bin = "mantle",
      description = "Mantle zero-Nix evaluator, builder, and direnv accelerator",
      store_name_prefixes = ["mantle-"],
    },
    zig = {
      bin = "zig",
      description = "Zig compiler for optional libghostty-vt terminal oracle builds",
      store_name_prefixes = ["zig-"],
    },
  },
  pkgconfig_deps = {
    openssl-dev = {
      package = "openssl",
      pc_file = "openssl.pc",
      description = "OpenSSL development headers and pkg-config metadata for openssl-sys",
      store_name_prefixes = ["openssl-3.", "openssl-"],
      required_suffix = "-dev",
      subdir = "lib/pkgconfig",
    },
    zlib-dev = {
      package = "zlib",
      pc_file = "zlib.pc",
      description = "zlib development headers and pkg-config metadata for workspace crates",
      store_name_prefixes = ["zlib-1.", "zlib-"],
      required_suffix = "-dev",
      subdir = "lib/pkgconfig",
    },
  },
  env_policy = {
    RUSTC_WRAPPER = "",
    RUSTC_WRAPPER_OPT_IN = "mantle rust-cache cargo-accel",
    CARGO_INCREMENTAL = "0",
    TMPDIR = "/tmp",
    OPENSSL_PKG_CONFIG_AUTO = true,
  },
  linker_policy = {
    linker = "clang",
    mold_flag = "-fuse-ld=mold",
  },
} | DevShell
