#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
cd "$ROOT"
MANIFEST="$ROOT/tools/host-portability-terminal-smoke/Cargo.toml"
LOCK="$ROOT/tools/host-portability-terminal-smoke/Cargo.lock"
CHECKED="$ROOT/docs/generated/libghostty-oracle/checked.txt"
MODE="${1:-policy}"
EX_USAGE=64
EX_DATAERR=65

CRATE_SHA256='16c7287a8dc35c3436224b39358af81ab9ea54bafa0f7ea2e068bd2a47bdcb2d'
SYS_CRATE_SHA256='df233d9b287cded4bbebba3463c6df7a8bdb516c0341ed984e870ef5594c2e6f'
GHOSTTY_COMMIT='a887df42c56f6de86c0fe6da9c4eeca37931e083'
ZIG_VERSION='0.15.2'
ZIG_TARBALL_SHA256='02aa270f183da276e5b5920b1dac44a63f1a49e55050ebde3aecc9eb82f93239'
OPTIMIZE='ReleaseFast'
CPU='baseline'
HEADER_SHA256='f7c34703a6fb354dca229cc5749b811b8d87a383c02b47b4584952d6c9501cbe'
SYMBOLS_SHA256='69f54e989fe72414548915d8d84ea12d81104042572a5f045075fc1db1b95b51'
SYMBOLS_COUNT='965'

fail() {
  printf 'ghostty oracle error: %s\n' "$*" >&2
  exit "$EX_DATAERR"
}

usage() {
  printf 'usage: tools/check-ghostty-oracle.sh [policy|runtime]\n' >&2
  exit "$EX_USAGE"
}

[[ "$MODE" == "policy" || "$MODE" == "runtime" ]] || usage

for command_name in awk cargo cmp rg sha256sum; do
  command -v "$command_name" >/dev/null 2>&1 || fail "missing prerequisite: $command_name"
done

lock_checksum() {
  local package="$1"
  awk -v package="$package" '
    $0 == "[[package]]" { in_package = 0 }
    $0 == "name = \"" package "\"" { in_package = 1 }
    in_package && /^checksum = "/ {
      sub(/^checksum = "/, "")
      sub(/"$/, "")
      print
      exit
    }
  ' "$LOCK"
}

check_manifest() {
  rg -Fq 'libghostty-vt = { version = "=0.2.2", features = ["png"], optional = true }' "$MANIFEST" \
    || fail "libghostty-vt is not an exact optional dependency"
  rg -Fq 'rat-typst = { path = "../../subwayrat/crates/rat-typst", features = ["compiler"], optional = true }' "$MANIFEST" \
    || fail "rat-typst is not an optional compiler dependency"
  rg -Fq 'default = []' "$MANIFEST" \
    || fail "the tools manifest does not declare an empty default feature set"
  rg -Fq 'ghostty-vt = ["dep:libghostty-vt", "dep:png"]' "$MANIFEST" \
    || fail "ghostty-vt is not feature-gated"
  rg -Fq 'ghostty-typst-oracle = ["ghostty-vt", "dep:rat-typst"]' "$MANIFEST" \
    || fail "ghostty-typst-oracle is not feature-gated"
  rg -Fq 'required-features = ["ghostty-vt"]' "$MANIFEST" \
    || fail "kitty-ghostty-oracle lacks required-features"
  rg -Fq 'required-features = ["ghostty-typst-oracle"]' "$MANIFEST" \
    || fail "typst-ghostty-oracle lacks required-features"
  if rg -n '^default[[:space:]]*=.*ghostty' "$MANIFEST" >/dev/null; then
    fail "a default feature enables the ghostty oracle"
  fi
}

check_lock() {
  [[ "$(lock_checksum libghostty-vt)" == "$CRATE_SHA256" ]] \
    || fail "Cargo.lock libghostty-vt checksum drifted"
  [[ "$(lock_checksum libghostty-vt-sys)" == "$SYS_CRATE_SHA256" ]] \
    || fail "Cargo.lock libghostty-vt-sys checksum drifted"
  rg -Fq "checksum = \"$CRATE_SHA256\"" "$LOCK" || fail "Cargo.lock lost the vt checksum"
  rg -Fq "checksum = \"$SYS_CRATE_SHA256\"" "$LOCK" || fail "Cargo.lock lost the sys checksum"
}

check_default_exclusion() {
  local metadata
  metadata="$(cargo metadata --locked --offline --no-deps --format-version 1 2>/dev/null)" \
    || fail "cargo metadata failed for the root workspace"
  if rg -q '"name"[[:space:]]*:[[:space:]]*"rats-host-portability-terminal-smoke"' \
    <<<"$metadata"; then
    fail "the ghostty oracle tools package is a member of the default root workspace"
  fi
  if rg -q '"name"[[:space:]]*:[[:space:]]*"libghostty-vt"' <<<"$metadata"; then
    fail "the default root workspace metadata resolves libghostty-vt"
  fi
}

validate_receipt() {
  local file="$1"
  [[ -f "$file" ]] || return 1
  [[ "$(head -n 1 "$file")" == "schema=libghostty-oracle-checked-v1" ]] || return 1
  [[ "$(wc -l <"$file")" -eq 34 ]] || return 1
  local expected
  while IFS= read -r expected; do
    rg -Fqx "$expected" "$file" || return 1
  done <<EOF
source.crate=libghostty-vt 0.2.2
source.crate_sha256=$CRATE_SHA256
source.sys_crate=libghostty-vt-sys 0.2.2
source.sys_crate_sha256=$SYS_CRATE_SHA256
source.ghostty_commit=$GHOSTTY_COMMIT
tool.zig=$ZIG_VERSION
tool.zig_tarball_sha256=$ZIG_TARBALL_SHA256
build.optimize=$OPTIMIZE
build.cpu=$CPU
build.version=0.1.0-dev
build.kitty_graphics=true
artifact.vt.h_sha256=$HEADER_SHA256
artifact.symbols_sha256=$SYMBOLS_SHA256
artifact.symbols_count=$SYMBOLS_COUNT
kitty.cases=13
kitty.pass=13
kitty.fail=0
kitty.pty_capture=pass
kitty.pty_oracle=libghostty-vt-0.2.2
kitty.pty_images=1
kitty.pty_placement=0,0;4x2
kitty.pty_responses=0
kitty.shell_pty=rat-starter
kitty.shell_initial=40x12
kitty.shell_resized=60x20
kitty.shell_stale=yes
kitty.resize_readback=20x4,40x8
kitty.resize_stale=yes
kitty.placeholder_cells=2
kitty.placeholder_fg=42,0,0
typst.pages=2
typst.placement=80x24
typst.result=pass
EOF
  if rg -n '/tmp/|/home/|BEGIN (RSA|OPENSSH)|libghostty-vt\.a_sha256' "$file" >/dev/null; then
    return 1
  fi
  if LC_ALL=C grep -q $'\x1b' "$file"; then
    return 1
  fi
  return 0
}

run_negative_seeds() {
  local seeds="$ROOT/target/ghostty-oracle-seeds"
  mkdir -p "$seeds"
  sed "s/kitty.pass=13/kitty.pass=10/" "$CHECKED" >"$seeds/pass.txt"
  sed '/^typst.result=pass$/d' "$CHECKED" >"$seeds/typst.txt"
  sed '/^kitty.shell_stale=yes$/d' "$CHECKED" >"$seeds/stale.txt"
  {
    cat "$CHECKED"
    printf '/tmp/leak\n'
  } >"$seeds/path.txt"
  sed "s/$CRATE_SHA256/00/" "$CHECKED" >"$seeds/crate.txt"
  local seed
  for seed in pass typst stale path crate; do
    if validate_receipt "$seeds/$seed.txt" >/dev/null 2>&1; then
      fail "malformed receipt seed passed: $seed"
    fi
  done
}

run_policy() {
  check_manifest
  check_lock
  check_default_exclusion
  validate_receipt "$CHECKED" || fail "checked receipt is missing, stale, or malformed: $CHECKED"
  run_negative_seeds
  echo "ghostty-oracle policy: pass (crate=$CRATE_SHA256 sys=$SYS_CRATE_SHA256 zig=$ZIG_VERSION)"
}

run_runtime() {
  local zig_bin
  zig_bin="$(command -v zig || true)"
  [[ -n "$zig_bin" ]] || fail "missing prerequisite: zig $ZIG_VERSION"
  [[ "$(zig version)" == "$ZIG_VERSION" ]] \
    || fail "zig version $(zig version) does not match pinned $ZIG_VERSION"
  for command_name in nm sort; do
    command -v "$command_name" >/dev/null 2>&1 || fail "missing prerequisite: $command_name"
  done

  local target="${CARGO_TARGET_DIR:-$ROOT/target/ghostty-oracle}"
  case "$target" in
    /*) ;;
    *) target="$ROOT/$target" ;;
  esac
  export CARGO_TARGET_DIR="$target"
  export LIBGHOSTTY_VT_SYS_OPTIMIZE="$OPTIMIZE"
  export LIBGHOSTTY_VT_SYS_CPU="$CPU"
  export ZIG_GLOBAL_CACHE_DIR="${ZIG_GLOBAL_CACHE_DIR:-$target/zig-global-cache}"
  mkdir -p "$CARGO_TARGET_DIR" "$ZIG_GLOBAL_CACHE_DIR"

  echo "== ghostty oracle: build the Subwayrat rat-starter terminal shell =="
  cargo build --locked --offline -p rat-starter
  export RAT_STARTER_BIN="$CARGO_TARGET_DIR/debug/rat-starter"
  [[ -x "$RAT_STARTER_BIN" ]] || fail "rat-starter binary not found at $RAT_STARTER_BIN"

  echo "== ghostty oracle: build pinned libghostty-vt and both oracle bins =="
  cargo build --locked --manifest-path "$MANIFEST" \
    --features ghostty-typst-oracle \
    --bin kitty-ghostty-oracle \
    --bin typst-ghostty-oracle

  local header
  header="$(find "$CARGO_TARGET_DIR" -path '*libghostty-vt-sys-*/out/ghostty-install/include/ghostty/vt.h' -print -quit)"
  [[ -n "$header" ]] || fail "built ghostty header not found under $CARGO_TARGET_DIR"
  [[ "$(sha256sum "$header" | awk '{print $1}')" == "$HEADER_SHA256" ]] \
    || fail "built ghostty header hash drifted"

  local archive
  archive="$(find "$CARGO_TARGET_DIR" -path '*libghostty-vt-sys-*/out/ghostty-install/lib/libghostty-vt.a' -print -quit)"
  [[ -n "$archive" ]] || fail "built libghostty-vt.a not found under $CARGO_TARGET_DIR"
  local symbols
  symbols="$(nm -g --defined-only "$archive" | awk '{print $3}' | sort -u)"
  [[ "$(wc -l <<<"$symbols")" == "$SYMBOLS_COUNT" ]] \
    || fail "exported ghostty symbol count drifted"
  [[ "$(sha256sum <<<"$symbols" | awk '{print $1}')" == "$SYMBOLS_SHA256" ]] \
    || fail "exported ghostty symbol identity drifted"

  local scratch="$CARGO_TARGET_DIR/ghostty-oracle"
  rm -rf "$scratch"
  mkdir -p "$scratch"
  echo "== ghostty oracle: 13 Kitty cases =="
  "$CARGO_TARGET_DIR/debug/kitty-ghostty-oracle" | tee "$scratch/kitty.txt"
  echo "== ghostty oracle: typst page-change oracle =="
  "$CARGO_TARGET_DIR/debug/typst-ghostty-oracle" | tee "$scratch/typst.txt"

  [[ "$(rg -c '^case .*: PASS$' "$scratch/kitty.txt" || true)" -eq 13 ]] \
    || fail "Kitty case pass count is not 13"
  rg -Fqx 'ghostty-oracle pass=13 fail=0' "$scratch/kitty.txt" \
    || fail "Kitty oracle did not report pass=13 fail=0"
  rg -q '^ghostty-pins .* lock=verified$' "$scratch/kitty.txt" \
    || fail "Kitty oracle did not verify the dependency pins"
  rg -Fqx '  pty-transmit: oracle=libghostty-vt-0.2.2 images=1 placement=0,0;4x2 responses=0' \
    "$scratch/kitty.txt" \
    || fail "real-PTY Kitty state did not come from libghostty"
  rg -Fqx '  pty-shell: target=rat-starter initial=40x12 resized=60x20 stale=yes cells=yes oracle=libghostty-vt-0.2.2' \
    "$scratch/kitty.txt" \
    || fail "rat-starter PTY resize/read-back fact drifted"
  rg -q '^  resize-readback: oracle=libghostty-vt-0\.2\.2 from=20x4 to=40x8 scrollback=[0-9]+ stale=yes$' \
    "$scratch/kitty.txt" \
    || fail "resize read-back fact drifted"
  rg -q '^  chunked: png=4914 prepared=6601 m1=2$' "$scratch/kitty.txt" \
    || fail "chunked Kitty transmit geometry drifted"
  rg -q '^  malformed: captured_logs=[1-9][0-9]* responses=0$' "$scratch/kitty.txt" \
    || fail "malformed Kitty input was not diagnosed without a response"
  rg -q '^  placeholder first_fg=Some\(Rgb\(42, 0, 0\)\) ' "$scratch/kitty.txt" \
    || fail "Unicode placeholder foreground drifted"
  rg -Fqx 'typst-oracle: PASS pages=2 placement=80x24 changed=1 cleanup=empty responses=0' \
    "$scratch/typst.txt" \
    || fail "typst oracle did not report the expected page-change result"

  local receipt="$scratch/checked.txt"
  {
    printf 'schema=libghostty-oracle-checked-v1\n'
    printf 'source.crate=libghostty-vt 0.2.2\n'
    printf 'source.crate_sha256=%s\n' "$CRATE_SHA256"
    printf 'source.sys_crate=libghostty-vt-sys 0.2.2\n'
    printf 'source.sys_crate_sha256=%s\n' "$SYS_CRATE_SHA256"
    printf 'source.ghostty_commit=%s\n' "$GHOSTTY_COMMIT"
    printf 'tool.zig=%s\n' "$ZIG_VERSION"
    printf 'tool.zig_tarball_sha256=%s\n' "$ZIG_TARBALL_SHA256"
    printf 'build.optimize=%s\n' "$OPTIMIZE"
    printf 'build.cpu=%s\n' "$CPU"
    printf 'build.version=0.1.0-dev\n'
    printf 'build.kitty_graphics=true\n'
    printf 'artifact.vt.h_sha256=%s\n' "$HEADER_SHA256"
    printf 'artifact.symbols_sha256=%s\n' "$SYMBOLS_SHA256"
    printf 'artifact.symbols_count=%s\n' "$SYMBOLS_COUNT"
    printf 'kitty.cases=13\n'
    printf 'kitty.pass=13\n'
    printf 'kitty.fail=0\n'
    printf 'kitty.pty_capture=pass\n'
    printf 'kitty.pty_oracle=libghostty-vt-0.2.2\n'
    printf 'kitty.pty_images=1\n'
    printf 'kitty.pty_placement=0,0;4x2\n'
    printf 'kitty.pty_responses=0\n'
    printf 'kitty.shell_pty=rat-starter\n'
    printf 'kitty.shell_initial=40x12\n'
    printf 'kitty.shell_resized=60x20\n'
    printf 'kitty.shell_stale=yes\n'
    printf 'kitty.resize_readback=20x4,40x8\n'
    printf 'kitty.resize_stale=yes\n'
    printf 'kitty.placeholder_cells=2\n'
    printf 'kitty.placeholder_fg=42,0,0\n'
    printf 'typst.pages=2\n'
    printf 'typst.placement=80x24\n'
    printf 'typst.result=pass\n'
  } >"$receipt"

  validate_receipt "$receipt" || fail "generated receipt is malformed"
  cmp "$CHECKED" "$receipt" \
    || fail "checked receipt is stale: regenerate docs/generated/libghostty-oracle/checked.txt"
  echo "ghostty oracle runtime: pass (kitty=13/13 pty=libghostty resize=pass typst=pass)"
}

if [[ "$MODE" == "policy" ]]; then
  run_policy
else
  run_policy
  run_runtime
fi
