#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C
MODE="${1:-policy}"
[[ "$MODE" == "policy" || "$MODE" == "gate" ]] || {
  echo "usage: tools/check-host-portability-matrix.sh [policy|gate]" >&2
  exit 64
}

for command_name in cargo git awk sort cmp rg; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "host portability matrix check requires $command_name" >&2
    exit 65
  }
done

GENERATED="docs/generated/host-portability-matrix"
for required in \
  "$GENERATED/profiles.tsv" "$GENERATED/profiles.md" \
  "$GENERATED/requirements.tsv" "$GENERATED/receipts.tsv" \
  "$GENERATED/matrix.tsv" "$GENERATED/matrix.md" "$GENERATED/receipt.txt" \
  .github/workflows/host-portability.yml \
  tools/run-host-portability-profile.sh \
  tools/host-portability-source-hash.sh \
  tools/host-portability-host-semantics.rs \
  tools/host-portability-terminal-smoke/Cargo.toml \
  tools/host-portability-terminal-smoke/Cargo.lock \
  tools/host-portability-terminal-smoke/src/main.rs; do
  [[ -f "$required" ]] || {
    echo "missing host portability matrix artifact: $required" >&2
    exit 1
  }
done

# A pull request that changes any file the source hash covers makes the checked receipts stale,
# so every such file must be able to trigger the exact-host workflow. GitHub path filters match
# `*` within one path segment and `**` across segments.
workflow_paths="$(awk '
  /^  pull_request:/ { in_pull_request = 1; next }
  in_pull_request && /^    paths:/ { in_paths = 1; next }
  in_paths && /^      - / { sub(/^      - "/, ""); sub(/"$/, ""); print; next }
  in_paths { exit }
' .github/workflows/host-portability.yml)"
uncovered="$(awk '
  function regex(glob,    out, i, c) {
    out = ""
    for (i = 1; i <= length(glob); i++) {
      c = substr(glob, i, 1)
      if (c == "*" && substr(glob, i + 1, 1) == "*") { out = out ".*"; i++ }
      else if (c == "*") { out = out "[^/]*" }
      else if (index("[](){}.+^$|?\\", c) > 0) { out = out "\\" c }
      else { out = out c }
    }
    return "^" out "$"
  }
  FNR == NR { compiled[++count] = regex($0); next }
  {
    for (i = 1; i <= count; i++) if ($0 ~ compiled[i]) next
    print
  }
' <(printf '%s\n' "$workflow_paths") <(bash tools/host-portability-source-hash.sh --paths))"
if [[ -n "$uncovered" ]]; then
  echo "host portability workflow paths do not cover these source-hash inputs:" >&2
  printf '%s\n' "$uncovered" >&2
  exit 1
fi

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
REVISION="$(git rev-parse HEAD)"
SOURCE_HASH="$(bash tools/host-portability-source-hash.sh)"
run_matrix() {
  cargo run --quiet -p ratcore --example host_portability_matrix -- "$@"
}
run_matrix profiles-tsv >"$scratch/profiles.tsv"
run_matrix profiles-markdown >"$scratch/profiles.md"
run_matrix requirements-tsv >"$scratch/requirements.tsv"
for generated in profiles.tsv profiles.md requirements.tsv; do
  if ! cmp -s "$GENERATED/$generated" "$scratch/$generated"; then
    echo "stale generated portability policy: $generated" >&2
    diff -u "$GENERATED/$generated" "$scratch/$generated" >&2 || true
    exit 1
  fi
done

run_matrix validate "$GENERATED/receipts.tsv" "$REVISION" "$SOURCE_HASH" >/dev/null
run_matrix matrix-tsv "$GENERATED/receipts.tsv" "$REVISION" "$SOURCE_HASH" >"$scratch/matrix.tsv"
run_matrix matrix-markdown "$GENERATED/receipts.tsv" "$REVISION" "$SOURCE_HASH" >"$scratch/matrix.md"
for generated in matrix.tsv matrix.md; do
  if ! cmp -s "$GENERATED/$generated" "$scratch/$generated"; then
    echo "stale generated portability aggregate: $generated" >&2
    diff -u "$GENERATED/$generated" "$scratch/$generated" >&2 || true
    exit 1
  fi
done

required_grades="$(awk -F '\t' 'NR > 1 {count++} END {print count+0}' "$GENERATED/requirements.tsv")"
required_cells="$(awk -F '\t' 'NR > 1 && $5 != "" {count++} END {print count+0}' "$GENERATED/matrix.tsv")"
supported_cells="$(awk -F '\t' 'NR > 1 && $5 != "" && $4 == "supported" {count++} END {print count+0}' "$GENERATED/matrix.tsv")"
verdict="BLOCKED"
if [[ "$required_cells" -eq "$supported_cells" ]]; then
  verdict="PASS"
fi
{
  printf 'revision=%s\n' "$REVISION"
  printf 'source_hash=%s\n' "$SOURCE_HASH"
  printf 'required_grades=%s\n' "$required_grades"
  printf 'required_cells=%s\n' "$required_cells"
  printf 'supported_cells=%s\n' "$supported_cells"
  printf 'verdict=%s\n' "$verdict"
} >"$scratch/receipt.txt"
if ! cmp -s "$GENERATED/receipt.txt" "$scratch/receipt.txt"; then
  echo "stale portability matrix freshness receipt" >&2
  diff -u "$GENERATED/receipt.txt" "$scratch/receipt.txt" >&2 || true
  exit 1
fi

if rg -n '/home/|/Users/|[A-Za-z]:\\|BEGIN (RSA|OPENSSH)|password=|token=|raw stdout|raw stderr|\x1b' \
  "$GENERATED/receipts.tsv" "$GENERATED/matrix.tsv" "$GENERATED/matrix.md"; then
  echo "checked portability evidence contains path, secret, raw-log, or terminal-byte data" >&2
  exit 1
fi
if ! rg -q 'runs-on: windows' .github/workflows/host-portability.yml \
  || ! rg -q 'runs-on: macos' .github/workflows/host-portability.yml \
  || ! rg -q 'runs-on: ubuntu' .github/workflows/host-portability.yml; then
  echo "direct-host workflow does not select Linux, Windows, and macOS" >&2
  exit 1
fi
if cargo metadata --locked --format-version 1 | rg -q 'rats-host-portability-terminal-smoke|portable-pty'; then
  echo "terminal evidence harness leaked into ordinary workspace metadata" >&2
  exit 1
fi

cargo test -p ratcore host_portability_core::matrix --lib
cargo test --locked --manifest-path tools/host-portability-terminal-smoke/Cargo.toml
rustfmt --edition 2024 --check \
  ratcore/src/host_portability.rs ratcore/src/host_portability/matrix.rs \
  ratcore/src/host_portability/matrix/*.rs \
  ratcore/examples/host_portability_matrix.rs \
  tools/host-portability-host-semantics.rs \
  tools/host-portability-terminal-smoke/src/main.rs
bash tools/check-host-portability.sh

if [[ "$MODE" == "gate" ]]; then
  run_matrix gate "$GENERATED/receipts.tsv" "$REVISION" "$SOURCE_HASH"
fi
printf 'host portability matrix policy, receipts, profiles, malformed seeds, and freshness passed; aggregate=%s supported=%s/%s\n' \
  "$verdict" "$supported_cells" "$required_cells"
