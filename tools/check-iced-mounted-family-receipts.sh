#!/usr/bin/env bash
# Checks or rewrites the mounted Iced offscreen family receipts.
#
# The Rust example only prints receipt blocks with `receipt=<path>` headers so
# it has no filesystem, environment, or argument effects. This script owns the
# reviewed split, comparison, and write path.
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
MODE="${1:-check}"
EXPECTED=6
[[ "$MODE" == check || "$MODE" == write ]] || {
  echo "usage: tools/check-iced-mounted-family-receipts.sh [check|write]" >&2
  exit 64
}
for command_name in cargo awk cmp grep head sort tr wc mktemp rm dirname basename mkdir cp; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "missing prerequisite $command_name" >&2
    exit 65
  }
done

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/receipts"

(
  cd "$ROOT"
  cargo run -q -p iced-widgets --example iced_mounted_family_receipts
) >"$TMP/receipts.txt"

if ! head -n 1 "$TMP/receipts.txt" | grep -q '^receipt='; then
  echo 'mounted Iced receipt output has no receipt header' >&2
  exit 65
fi

awk -v dir="$TMP/receipts" '
  /^receipt=/ {
    if (file != "") close(file)
    path = substr($0, 9)
    if (path == "") {
      bad = 1
      exit 2
    }
    count = split(path, parts, "/")
    file = dir "/" parts[count]
    print path >> (dir "/manifest.txt")
    next
  }
  file != "" { print > file }
  END { if (bad) exit 2 }
' "$TMP/receipts.txt"

count="$(wc -l <"$TMP/receipts/manifest.txt" | tr -d ' ')"
[[ "$count" -eq "$EXPECTED" ]] || {
  echo "expected $EXPECTED mounted Iced receipts, found $count" >&2
  exit 65
}
unique="$(sort -u "$TMP/receipts/manifest.txt" | wc -l | tr -d ' ')"
[[ "$unique" -eq "$EXPECTED" ]] || {
  echo "mounted Iced receipt paths are not unique" >&2
  exit 65
}

issues=0
while IFS= read -r path; do
  case "$path" in
    docs/generated/headless/mounted-*-iced-tiny-skia-receipt.txt) ;;
    *)
      echo "unexpected mounted Iced receipt path: $path" >&2
      issues=$((issues + 1))
      continue
      ;;
  esac
done <"$TMP/receipts/manifest.txt"

if [[ "$issues" -ne 0 ]]; then
  echo 'mounted Iced receipt paths are outside the checked artifact layout' >&2
  exit 65
fi

if [[ "$MODE" == write ]]; then
  while IFS= read -r path; do
    mkdir -p "$ROOT/$(dirname "$path")"
    cp "$TMP/receipts/${path##*/}" "$ROOT/$path"
  done <"$TMP/receipts/manifest.txt"
  echo "wrote $EXPECTED mounted Iced offscreen receipts"
  exit 0
fi

while IFS= read -r path; do
  name="${path##*/}"
  if [[ ! -f "$ROOT/$path" ]]; then
    echo "missing mounted Iced receipt: $path" >&2
    issues=$((issues + 1))
  elif ! cmp -s "$ROOT/$path" "$TMP/receipts/$name"; then
    echo "drifted mounted Iced receipt: $path" >&2
    issues=$((issues + 1))
  fi
done <"$TMP/receipts/manifest.txt"

if [[ "$issues" -ne 0 ]]; then
  echo 'mounted Iced receipts do not match the production scenarios' >&2
  exit 65
fi

echo "mounted Iced offscreen receipts match: $EXPECTED families"
