#!/usr/bin/env bash
# Provision the exact pinned Chrome for Testing build into a scratch directory.
#
# The browser identity is pinned by version and by the archive digest published
# with the Chrome for Testing download. The wrapper written next to the binary
# lets callers put a `chromium` command on PATH without exporting the NixOS
# shared-library path in the parent environment.
set -euo pipefail

VERSION="149.0.7827.53"
ARCHIVE_SHA256="0207382ebc846a97ea9bf0a81663c9ff60b1c267dc9648b8c9be89463338c6e0"
BINARY_SHA256="aece0caaa8d7eae9efd2e916d348c662ecc5f7dacf4ea45fde05438ebdfdce5e"
BASE_URL="https://storage.googleapis.com/chrome-for-testing-public/${VERSION}/linux64"

DEST="${1:-/tmp/rats-chrome-for-testing-${VERSION}}"
ARCHIVE="${DEST}/chrome-linux64.zip"
BIN="${DEST}/chrome-linux64/chrome"

mkdir -p "$DEST"
if [[ ! -f "$ARCHIVE" ]]; then
  curl -fL --retry 3 -o "$ARCHIVE" "${BASE_URL}/chrome-linux64.zip"
fi
printf '%s  %s\n' "$ARCHIVE_SHA256" "$ARCHIVE" | sha256sum -c -
unzip -qo "$ARCHIVE" -d "$DEST"
printf '%s  %s\n' "$BINARY_SHA256" "$BIN" | sha256sum -c -

if [[ -n "${CHROME_FOR_TESTING_LIBRARY_PATH:-}" ]]; then
  cat >"${DEST}/chromium" <<EOF
#!/usr/bin/env bash
set -euo pipefail
export NIX_LD_LIBRARY_PATH="\${NIX_LD_LIBRARY_PATH:+${CHROME_FOR_TESTING_LIBRARY_PATH}:}\${NIX_LD_LIBRARY_PATH:-}"
exec "${BIN}" "\$@"
EOF
  chmod +x "${DEST}/chromium"
  printf 'chromium wrapper: %s\n' "${DEST}/chromium"
  "${DEST}/chromium" --version
else
  "${BIN}" --version || {
    printf 'provisioned %s; set CHROME_FOR_TESTING_LIBRARY_PATH to a shared-library path to run it on this host\n' "$BIN" >&2
    exit 1
  }
fi
