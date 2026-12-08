#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
cd "$ROOT"
MANIFEST="$ROOT/tools/host-portability-terminal-smoke/Cargo.toml"
CHECKED="$ROOT/docs/generated/terminal-integrity/receipt.txt"
ORACLE="rats-reference-vt-oracle-v1"
GHOSTTY_DEPENDENCY='libghostty-vt = "0.2.2" (crates.io; MSRV 1.90; default build vendors libghostty and requires Zig)'
MODE="${1:-runtime}"
EX_USAGE=64
EX_DATAERR=65

fail() {
  printf 'terminal integrity error: %s\n' "$*" >&2
  exit "$EX_DATAERR"
}

usage() {
  printf 'usage: tools/check-terminal-integrity.sh [policy|runtime]\n' >&2
  exit "$EX_USAGE"
}

[[ "$MODE" == "policy" || "$MODE" == "runtime" ]] || usage

for command_name in cargo cmp awk rg rustfmt sha256sum; do
  command -v "$command_name" >/dev/null 2>&1 || fail "missing prerequisite: $command_name"
done

if [[ -n "${CARGO_TARGET_DIR:-}" ]]; then
  TARGET="$CARGO_TARGET_DIR"
  case "$TARGET" in
    /*) ;;
    *) TARGET="$ROOT/$TARGET" ;;
  esac
else
  TARGET="$ROOT/target/terminal-integrity"
fi
export CARGO_TARGET_DIR="$TARGET"
mkdir -p "$TARGET/terminal-integrity"

check_receipt() {
  local file="$1"
  [[ -f "$file" ]] || return 1
  [[ "$(head -n 1 "$file")" == "schema=terminal-integrity-v1" ]] || return 1
  [[ "$(wc -l <"$file")" -eq 5 ]] || return 1
  [[ "$(grep -c '^kitty-conformance ' "$file")" -eq 1 ]] || return 1
  rg -Fqx "kitty-conformance oracle=$ORACLE cases=11 ghostty_vt=unavailable dependency=$GHOSTTY_DEPENDENCY" "$file" \
    || return 1
  rg -Fqx "starter-pty oracle=$ORACLE cases=initial,resize,input,count,cleanup,no-color,missing-tty" "$file" \
    || return 1
  rg -Fqx "render-pty oracle=$ORACLE checkpoints=80x24,100x30,60x16 cases=wide,combining,emoji,wrap,clip,order,cleanup" "$file" \
    || return 1
  rg -Fqx "retention-pty oracle=$ORACLE checkpoints=12,28,44,52 cases=retained-head,retained-tail,omission-notice,scroll-away,streaming,follow-resume,order,cleanup" "$file" \
    || return 1
  if rg -n 'ghostty_vt=(available|pass)|libghostty[^ ]*-backed|/home/|/tmp/|BEGIN (RSA|OPENSSH)' "$file" >/dev/null; then
    return 1
  fi
  if LC_ALL=C grep -q $'\x1b' "$file"; then
    return 1
  fi
  return 0
}

validate_checked_receipt() {
  check_receipt "$CHECKED" || fail "checked receipt is missing, stale, or malformed: $CHECKED"
}

check_fail_closed_seam() {
  local seam="$ROOT/tools/host-portability-terminal-smoke/src/oracle.rs"
  [[ -f "$seam" ]] || fail "reference oracle source is missing"
  rg -Fq 'pub fn ghostty_vt_oracle() -> Result<Box<dyn TerminalStateOracle>, GhosttyVtUnavailable>' "$seam" \
    || fail "libghostty-vt seam is not fail-closed"
  rg -Fq 'Err(GhosttyVtUnavailable {' "$seam" \
    || fail "libghostty-vt seam no longer returns the unavailable diagnostic"
  rg -Fq 'pub const GHOSTTY_VT_DEPENDENCY: &str = "libghostty-vt = \"0.2.2\"' "$seam" \
    || fail "libghostty-vt dependency identity drifted"
  rg -Fq 'libghostty-vt = { version = "=0.2.2", features = ["png"], optional = true }' "$MANIFEST" \
    || fail "the reviewed optional libghostty-vt dependency is missing"
  rg -Fq 'default = []' "$MANIFEST" \
    || fail "the tools manifest gained a default feature"
  rg -Fq 'ghostty-vt = ["dep:libghostty-vt", "dep:png"]' "$MANIFEST" \
    || fail "the ghostty-vt feature is not opt-in and pinned"
  rg -Fq 'required-features = ["ghostty-vt"]' "$MANIFEST" \
    || fail "the Kitty ghostty oracle is not feature-gated"
  rg -Fq 'required-features = ["ghostty-typst-oracle"]' "$MANIFEST" \
    || fail "the typst ghostty oracle is not feature-gated"
  rg -Fq 'tools/check-ghostty-oracle.sh' "$ROOT/docs/libghostty-vt-oracle-provisioning.md" \
    || fail "the checked ghostty oracle gate is not documented"
  bash "$ROOT/tools/check-ghostty-oracle.sh" policy >/dev/null \
    || fail "the pinned ghostty oracle policy does not pass"
  for doc in \
    "$ROOT/docs/workspace-validation.md" \
    "$ROOT/docs/linux-terminal-starter.md" \
    "$ROOT/docs/terminal-image-content-boundary.md"; do
    rg -Fq 'terminal-integrity' "$doc" || fail "documented gate is missing from $doc"
  done
}

run_negative_seeds() {
  local seeds="$TARGET/terminal-integrity/seeds"
  mkdir -p "$seeds"
  sed 's/ghostty_vt=unavailable/ghostty_vt=available/' "$CHECKED" >"$seeds/available.txt"
  sed "s/oracle=$ORACLE/oracle=libghostty-vt-0.2.2/" "$CHECKED" >"$seeds/ghostty-oracle.txt"
  sed '/^kitty-conformance /d' "$CHECKED" >"$seeds/missing-kitty.txt"
  {
    cat "$CHECKED"
    printf '/home/example\n'
  } >"$seeds/path.txt"
  for seed in available ghostty-oracle missing-kitty path; do
    if check_receipt "$seeds/$seed.txt" >/dev/null 2>&1; then
      fail "malformed receipt seed passed: $seed"
    fi
  done
}

run_policy() {
  validate_checked_receipt
  check_fail_closed_seam
  run_negative_seeds
  echo "== terminal-integrity: reference oracle unit tests and fail-closed seam =="
  cargo test --locked --manifest-path "$MANIFEST"
  echo "== terminal-integrity: harness format =="
  rustfmt --edition 2024 --check \
    "$ROOT/tools/host-portability-terminal-smoke/src/lib.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/main.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/ghostty.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/oracle.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/pty.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/bin/kitty-conformance.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/bin/kitty-ghostty-oracle.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/bin/typst-ghostty-oracle.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/bin/render-integrity-fixture.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/bin/render-pty-integrity.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/bin/render-retention-fixture.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/bin/render-retention-pty.rs" \
    "$ROOT/tools/host-portability-terminal-smoke/src/bin/starter-pty-smoke.rs"
  echo "terminal integrity policy: pass (oracle=$ORACLE; ghostty_vt=unavailable)"
}

run_runtime() {
  local bin="$TARGET/debug"
  local receipts="$TARGET/terminal-integrity"
  echo "== terminal-integrity: starter and fixture binaries =="
  cargo build --locked -p rat-starter --bin rat-starter
  cargo build --locked --manifest-path "$MANIFEST" \
    --bin kitty-conformance \
    --bin starter-pty-smoke \
    --bin render-pty-integrity \
    --bin render-integrity-fixture \
    --bin render-retention-pty \
    --bin render-retention-fixture

  for binary in kitty-conformance starter-pty-smoke render-pty-integrity render-integrity-fixture render-retention-pty render-retention-fixture; do
    [[ -x "$bin/$binary" ]] || fail "missing built harness binary: $bin/$binary"
  done
  [[ -x "$bin/rat-starter" ]] || fail "missing built starter binary: $bin/rat-starter"

  if "$bin/render-integrity-fixture" >/dev/null 2>&1 </dev/null; then
    fail "renderer fixture passed outside a PTY"
  fi

  run_cases() {
    local output="$1"
    local scratch="$2"
    "$bin/kitty-conformance" >"$scratch/kitty.txt"
    "$bin/starter-pty-smoke" "$bin/rat-starter" >"$scratch/starter.txt"
    "$bin/render-pty-integrity" "$bin/render-integrity-fixture" >"$scratch/render.txt"
    "$bin/render-retention-pty" "$bin/render-retention-fixture" >"$scratch/retention.txt"
    {
      printf 'schema=terminal-integrity-v1\n'
      cat "$scratch/kitty.txt" "$scratch/starter.txt" "$scratch/render.txt" "$scratch/retention.txt"
    } >"$output"
  }

  local first="$receipts/receipt-one.txt"
  local second="$receipts/receipt-two.txt"
  local scratch="$receipts/scratch"
  rm -rf "$scratch"
  mkdir -p "$scratch"
  echo "== terminal-integrity: first PTY/Kitty/renderer pass =="
  run_cases "$first" "$scratch"
  echo "== terminal-integrity: second PTY/Kitty/renderer pass =="
  run_cases "$second" "$scratch"
  cmp "$first" "$second" || fail "terminal integrity receipt is not deterministic"
  cmp "$CHECKED" "$first" || fail "checked receipt is stale: regenerate docs/generated/terminal-integrity/receipt.txt"
  echo "terminal integrity runtime: pass (oracle=$ORACLE; ghostty_vt=unavailable)"
}

if [[ "$MODE" == "policy" ]]; then
  run_policy
else
  run_policy
  run_runtime
fi
