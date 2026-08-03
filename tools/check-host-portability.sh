#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

for command_name in cargo jq rg awk sort cmp; do
  if ! command -v "$command_name" >/dev/null 2>&1; then
    echo "host portability boundary check requires $command_name" >&2
    exit 65
  fi
done

GENERATED="docs/generated/host-portability"
PACKAGE_TSV="$GENERATED/packages.tsv"
EFFECT_TSV="$GENERATED/effects.tsv"
for required_file in \
  "$PACKAGE_TSV" \
  "$EFFECT_TSV" \
  "$GENERATED/packages.md" \
  "$GENERATED/effects.md" \
  docs/host-portability.md; do
  if [[ ! -f "$required_file" ]]; then
    echo "host portability boundary missing checked file: $required_file" >&2
    exit 1
  fi
done

metadata="$(mktemp)"
expected_packages="$(mktemp)"
actual_packages="$(mktemp)"
expected_scans="$(mktemp)"
actual_scans="$(mktemp)"
expected_dependencies="$(mktemp)"
actual_dependencies="$(mktemp)"
trap 'rm -f "$metadata" "$expected_packages" "$actual_packages" "$expected_scans" "$actual_scans" "$expected_dependencies" "$actual_dependencies"' EXIT

cargo metadata --locked --format-version 1 >"$metadata"

# Every workspace package has exactly one generated base row, with current path
# and sorted Cargo default features.
awk -F '\t' 'NR > 1 && $1 ~ /^package\./ { print $2 "\t" $3 "/Cargo.toml\t" $9 }' \
  "$PACKAGE_TSV" | sort >"$expected_packages"
jq -r --arg root "$ROOT/" '
  .workspace_members as $members
  | .packages[]
  | select(.id as $id | $members | index($id))
  | .manifest_path as $manifest
  | (.features.default // [] | sort | if length == 0 then "-" else join(",") end) as $defaults
  | [.name, ($manifest | sub("^" + $root; "")), $defaults]
  | @tsv
' "$metadata" | sort >"$actual_packages"
if ! cmp -s "$expected_packages" "$actual_packages"; then
  echo "host portability package inventory is incomplete or stale" >&2
  diff -u "$expected_packages" "$actual_packages" >&2 || true
  exit 1
fi

# Direct backend/runtime dependencies and backend features are explicit effect
# rows. This is intentionally narrower than a generic renderer dependency ban.
awk -F '\t' 'NR > 1 && $16 == "dependency" { print $16 "\t" $3 "\t" $17 }' \
  "$EFFECT_TSV" | sort >"$expected_dependencies"
jq -r --arg root "$ROOT/" '
  .workspace_members as $members
  | .packages[]
  | select(.id as $id | $members | index($id))
  | [.dependencies[]
      | select(
          .name == "crossterm"
          or .name == "web-sys"
          or (.name == "ratatui" and (.features | index("crossterm")))
        )] as $host_deps
  | select(($host_deps | length) > 0)
  | ["dependency", (.manifest_path | sub("^" + $root; "")), ($host_deps | length | tostring)]
  | @tsv
' "$metadata" | sort >"$actual_dependencies"
if ! cmp -s "$expected_dependencies" "$actual_dependencies"; then
  echo "host portability runtime dependency inventory changed" >&2
  diff -u "$expected_dependencies" "$actual_dependencies" >&2 || true
  exit 1
fi

scan_class() {
  local class="$1"
  local pattern="$2"
  while read -r count path; do
    if [[ -n "${path:-}" ]]; then
      printf '%s\t%s\t%s\n' "$class" "$path" "$count" >>"$actual_scans"
    fi
  done < <(
    {
      rg -n --no-heading -g '*.rs' -g '!host_portability/**' "$pattern" \
        ratcore/src subwayrat/crates meteorite/crates iced/crates || true
    } \
      | awk -F: '$3 !~ /^[[:space:]]*(\/\/|\*)/ { print $1 }' \
      | sort \
      | uniq -c
  )
}

scan_class filesystem 'std::fs::|(^|[^[:alnum:]_])fs::(read_dir|read_to_string|write|create_dir|create_dir_all|read)\('
scan_class environment 'std::env::(var|var_os|args|args_os|current_dir|current_exe|set_current_dir)\('
scan_class process 'std::process::(Command|Stdio|exit)|Command::new\('
scan_class network '(TcpStream|TcpListener|UdpSocket)::|reqwest::|web_sys::WebSocket'
scan_class clipboard 'copy_to_clipboard\(|Command::new\("wl-copy"|OSC 52'
scan_class terminal-device '/dev/tty|std::io::stdout\(|crossterm::terminal::(size|enable_raw_mode|disable_raw_mode)|crossterm::execute!|crossterm::event::(read|poll)\('
scan_class browser-global 'web_sys::window\('
scan_class clock '(std::time::|web_time::)?(Instant|SystemTime)::now\('
scan_class thread-executor 'std::thread::spawn|thread::spawn|tokio::spawn|spawn_local\(|(^|[^[:alnum:]_])spawn\(async'
scan_class backend-event '(ratatui::)?crossterm::event::'
scan_class path-semantic 'std::path::|(^|[^[:alnum:]_])Path::new\('
scan_class target-branch '#\[cfg\([^]]*target_(arch|os|family)'

awk -F '\t' 'NR > 1 && $16 != "dependency" { print $16 "\t" $3 "\t" $17 }' \
  "$EFFECT_TSV" | sort >"$expected_scans"
sort -o "$actual_scans" "$actual_scans"
if ! cmp -s "$expected_scans" "$actual_scans"; then
  echo "host portability source effects are new, removed, or altered without classification" >&2
  diff -u "$expected_scans" "$actual_scans" >&2 || true
  exit 1
fi

# The pure policy has only plain values and must not acquire host/renderer/runtime
# APIs merely to evaluate classification.
if rg -n -i 'ratatui::|ratzilla::|dioxus::|iced::|web_sys::|crossterm::|tile::|downstream::|std::(fs|env|process)::|(Instant|SystemTime)::now\(|tokio::|async[[:space:]]+fn|executor::|WindowHandle|GraphicsContext|NodeRef' \
  ratcore/src/host_portability.rs ratcore/src/host_portability; then
  echo "Ratcore host portability policy contains renderer, host I/O, clock, or executor coupling" >&2
  exit 1
fi
if ! jq -e '
  .workspace_members as $members
  | [.packages[] | select(.id as $id | $members | index($id))] as $workspace
  | ($workspace[] | select(.name == "ratcore") | .dependencies | map(.name) == ["blake3"])
' "$metadata" >/dev/null; then
  echo "Ratcore host portability policy gained a non-pure dependency" >&2
  exit 1
fi

check_generated() {
  local mode="$1"
  local checked_file="$2"
  local generated
  generated="$(mktemp)"
  cargo run --quiet -p ratcore --example host_portability_inventory -- "$mode" >"$generated"
  if ! cmp -s "$checked_file" "$generated"; then
    echo "stale generated host portability inventory: $checked_file" >&2
    diff -u "$checked_file" "$generated" >&2 || true
    rm -f "$generated"
    exit 1
  fi
  rm -f "$generated"
}
check_generated packages-tsv "$PACKAGE_TSV"
check_generated effects-tsv "$EFFECT_TSV"
check_generated packages-markdown "$GENERATED/packages.md"
check_generated effects-markdown "$GENERATED/effects.md"

for requirement in \
  taxonomy inventory effects roles capabilities claims verification; do
  if ! rg -F --quiet "r[host_portability.$requirement]" docs/host-portability.md; then
    echo "host portability documentation is missing requirement: $requirement" >&2
    exit 1
  fi
done
for scenario in taxonomy inventory effects roles capabilities claims verification; do
  if ! rg -F --quiet "r[host_portability.$scenario.scenario]" docs/host-portability.md; then
    echo "host portability documentation is missing scenario: $scenario" >&2
    exit 1
  fi
done

for overclaim in \
  'whole-workspace OS support: supported' \
  'Windows support: supported' \
  'macOS support: supported' \
  'Linux support: supported'; do
  if rg -F --quiet "$overclaim" docs/host-portability.md; then
    echo "host portability closeout overclaims support: $overclaim" >&2
    exit 1
  fi
done

echo "host portability inventory, source/dependency, purity, evidence, and freshness boundaries passed"
