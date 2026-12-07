#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

for command_name in git sort awk; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "host portability source hash requires $command_name" >&2
    exit 65
  }
done

# Files whose bytes decide receipt freshness.
source_paths() {
  git ls-files --cached --others --exclude-standard -- \
    Cargo.toml Cargo.lock .cargo dylint.toml \
    crates/rats-verify xtask \
    ratcore/Cargo.toml ratcore/src \
    crates/rats-verify/Cargo.toml crates/rats-verify/src \
    xtask/Cargo.toml xtask/src \
    subwayrat/crates subwayrat/Cargo.toml \
    meteorite/crates meteorite/Cargo.toml \
    iced/crates iced/Cargo.toml \
    tools/check-host-portability-matrix.sh \
    tools/check-workspace.sh \
    tools/run-host-portability-profile.sh \
    tools/host-portability-source-hash.sh \
    tools/host-portability-host-semantics.rs \
    tools/host-portability-terminal-smoke \
    tools/check-browser-accessibility-runtime.sh \
    tools/browser-accessibility-harness \
    tools/subwayrat-web-browser-smoke.rs \
    tools/check-meteorite-showcase-web.sh \
    tools/meteorite-showcase-browser-smoke.rs \
    .github/workflows/host-portability.yml | sort -u
}

# `--paths` lists the files instead of hashing them, so the workflow trigger can be checked
# against exactly the inputs that decide freshness.
if [[ "${1:-}" == "--paths" ]]; then
  source_paths
  exit 0
fi

source_paths | while IFS= read -r path; do
  [[ -f "$path" ]] || continue
  printf '%s\t%s\n' "$(git hash-object -- "$path")" "$path"
done | git hash-object --stdin
