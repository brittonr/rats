#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
INVENTORY="$ROOT/docs/package-inventory.tsv"
README="$ROOT/README.md"
MODE="${1:-policy}"

fail() {
  echo "linux terminal starter check: $*" >&2
  return 1
}

validate_inventory_shape() {
  local inventory="$1"
  awk -F '\t' '
    NR == 1 {
      if ($0 != "package\trole\tmaturity\tpublication\ttarget\tdocumentation") exit 10
      next
    }
    NF != 6 || $1 == "" || $6 == "" { exit 11 }
    !($2 == "public-library" || $2 == "application" || $2 == "example" || $2 == "internal-tool" || $2 == "evidence-fixture" || $2 == "experimental-package") { exit 12 }
    !($3 == "preview" || $3 == "maintained" || $3 == "evidence-only" || $3 == "experimental") { exit 13 }
    !($4 == "approved" || $4 == "not-approved" || $4 == "non-publishable") { exit 14 }
    seen[$1]++ > 0 { exit 15 }
    $2 == "public-library" && $4 == "approved" && $6 == "-" { exit 16 }
    END { if (NR < 2) exit 17 }
  ' "$inventory"
}

validate_inventory() {
  local inventory="$1"
  validate_inventory_shape "$inventory" || return 1
  local metadata expected actual
  metadata="$(cargo metadata --locked --no-deps --format-version 1)"
  expected="$(mktemp)"
  actual="$(mktemp)"
  tail -n +2 "$inventory" | cut -f1 | sort > "$expected"
  jq -r '.workspace_members as $members | .packages[] | select(.id as $id | $members | index($id)) | .name' <<<"$metadata" | sort > "$actual"
  cmp -s "$expected" "$actual" || {
    diff -u "$expected" "$actual" >&2 || true
    return 1
  }

  while IFS=$'\t' read -r package role _maturity publication _target documentation; do
    [[ "$package" == "package" ]] && continue
    [[ -f "$ROOT/${documentation#./}" ]] || return 1
    if [[ "$publication" == "approved" ]]; then
      jq -e --arg package "$package" '
        .packages[] | select(.name == $package) |
        (.repository | length > 0) and
        (.documentation | length > 0) and
        (.readme | length > 0) and
        (.license == "MIT")
      ' <<<"$metadata" >/dev/null || return 1
    fi
    if [[ "$role" =~ ^(application|example|internal-tool|evidence-fixture|experimental-package)$ ]]; then
      jq -e --arg package "$package" '
        .packages[] | select(.name == $package) | .publish == []
      ' <<<"$metadata" >/dev/null || return 1
    fi
  done < "$inventory"
  rm -f "$expected" "$actual"
}

validate_readme() {
  local readme="$1"
  grep -Fq 'The maintained first application path is the `rat-starter` Linux terminal application.' "$readme" \
    && grep -Fq './subwayrat/.cargo-check.sh run -p rat-starter' "$readme" \
    && grep -Fq './tools/check-workspace.sh starter' "$readme" \
    && grep -Fq 'This quickstart does not claim Windows or macOS support.' "$readme" \
    && grep -Fq 'docs/package-inventory.tsv' "$readme"
}

run_negative_seeds() {
  local temporary duplicate missing unknown missing_docs stale_readme
  temporary="$(mktemp -d)"

  duplicate="$temporary/duplicate.tsv"
  cp "$INVENTORY" "$duplicate"
  sed -n '2p' "$INVENTORY" >> "$duplicate"
  ! validate_inventory_shape "$duplicate" >/dev/null 2>&1 || fail "duplicate package seed passed"

  missing="$temporary/missing.tsv"
  awk -F '\t' '$1 != "rat-starter"' OFS='\t' "$INVENTORY" > "$missing"
  ! validate_inventory "$missing" >/dev/null 2>&1 || fail "missing package seed passed"

  unknown="$temporary/unknown.tsv"
  awk -F '\t' 'NR == 2 {$2 = "unknown-role"} {print}' OFS='\t' "$INVENTORY" > "$unknown"
  ! validate_inventory_shape "$unknown" >/dev/null 2>&1 || fail "unknown role seed passed"

  missing_docs="$temporary/missing-docs.tsv"
  awk -F '\t' '$4 == "approved" {$6 = "-"} {print}' OFS='\t' "$INVENTORY" > "$missing_docs"
  ! validate_inventory_shape "$missing_docs" >/dev/null 2>&1 || fail "approved package without docs passed"

  stale_readme="$temporary/README.md"
  sed 's/run -p rat-starter/run -p old-starter/' "$README" > "$stale_readme"
  ! validate_readme "$stale_readme" >/dev/null 2>&1 || fail "stale command seed passed"
  rm -rf "$temporary"
}

run_policy() {
  validate_inventory "$INVENTORY" || fail "package inventory is stale or malformed"
  validate_readme "$README" || fail "quickstart command or support scope is stale"
  [[ -f "$ROOT/LICENSE" ]] || fail "root MIT license is missing"
  grep -Fq 'license = "MIT"' "$ROOT/Cargo.toml" || fail "workspace license disagrees"
  grep -Fq 'MIT License' "$ROOT/LICENSE" || fail "root license text disagrees"
  run_negative_seeds
  echo "starter policy/inventory/docs/failure seeds passed"
}

run_runtime() {
  local binary="${2:-}"
  [[ -n "$binary" && -x "$binary" ]] || fail "runtime mode requires the built rat-starter binary"
  cargo run --quiet --locked --manifest-path "$ROOT/tools/host-portability-terminal-smoke/Cargo.toml" --bin starter-pty-smoke -- "$binary"
}

case "$MODE" in
  policy)
    run_policy
    ;;
  runtime)
    run_runtime "$@"
    ;;
  *)
    fail "usage: check-linux-terminal-starter.sh policy|runtime [binary]"
    ;;
esac
