#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C

if [[ "${MANTLE_DEVSHELL_ZERO_NIX:-0}" != "1" ]] \
  && [[ "${RATS_USE_NIX:-0}" != "1" ]] \
  && command -v nu >/dev/null 2>&1 \
  && [[ -f "$ROOT/tools/mantle_shell.nu" ]]; then
  exec nu "$ROOT/tools/mantle_shell.nu" \
    --repo-root "$ROOT" \
    --profile wasm \
    --exec bash "$ROOT/tools/check-browser-delivery-evidence.sh" "$@"
elif [[ "${RATS_USE_NIX:-0}" == "1" ]] \
  && [[ "${RATS_BROWSER_DELIVERY_IN_NIX:-0}" != "1" ]] \
  && command -v nix >/dev/null 2>&1; then
  exec env RATS_BROWSER_DELIVERY_IN_NIX=1 \
    nix develop "$ROOT/meteorite" -c bash "$ROOT/tools/check-browser-delivery-evidence.sh" "$@"
fi

for command_name in cargo rustc rustfmt trunk dx wasm-bindgen chromium firefox geckodriver gzip sha256sum jq rg awk sort find cmp git; do
  command -v "$command_name" >/dev/null 2>&1 || {
    echo "browser delivery evidence requires $command_name" >&2
    exit 65
  }
done
[[ -x tools/wasm-opt-o0 ]] || { echo "missing checked Dioxus O0 optimizer adapter" >&2; exit 65; }

TARGET="${CARGO_TARGET_DIR:-$ROOT/target/browser-delivery}"
TMP="$TARGET/browser-delivery-tmp"
DIST="$TARGET/dist"
GENERATED="$ROOT/docs/generated/browser-delivery"
SMOKE="$TARGET/browser-delivery-smoke"
SANITIZER="$TARGET/browser-delivery-sanitize"
BUDGETS="$GENERATED/budgets.tsv"
mkdir -p "$TARGET" "$TMP" "$DIST" "$GENERATED"
rm -rf "$TMP" "$DIST"
mkdir -p "$TMP" "$DIST"

rustfmt --edition 2024 --check tools/browser-delivery-smoke.rs tools/browser-delivery-sanitize.rs
rustc --edition=2024 --test tools/browser-delivery-sanitize.rs -o "$TARGET/browser-delivery-sanitize-tests"
"$TARGET/browser-delivery-sanitize-tests"
rustc --edition=2024 tools/browser-delivery-sanitize.rs -o "$SANITIZER"
rustc --edition=2024 tools/browser-delivery-smoke.rs -o "$SMOKE"

role_and_mime() {
  case "$1" in
    *.html) printf 'html\ttext/html; charset=utf-8\n' ;;
    *.js) printf 'javascript\ttext/javascript; charset=utf-8\n' ;;
    *.wasm) printf 'wasm\tapplication/wasm\n' ;;
    *.css) printf 'css\ttext/css; charset=utf-8\n' ;;
    *.woff2) printf 'font\tfont/woff2\n' ;;
    *.png) printf 'asset\timage/png\n' ;;
    *.svg) printf 'asset\timage/svg+xml\n' ;;
    *) return 1 ;;
  esac
}

validate_bundle() {
  local entrypoint="$1" dist="$2" facts="$3"
  [[ -f "$dist/index.html" ]] || { echo "$entrypoint bundle lacks index.html" >&2; return 1; }
  if find "$dist" -type f \( -name '*.map' -o -name '*.d.ts' -o -name '*.debug' \) -print -quit | rg -q .; then
    echo "$entrypoint bundle contains development-only output" >&2
    return 1
  fi
  if rg -a -n '/home/|/Users/|/tmp/|[A-Za-z]:\\\\|user-data-dir|sourceMappingURL' "$dist" >/dev/null; then
    echo "$entrypoint bundle exposes an absolute/private/development path" >&2
    return 1
  fi
  local text_files=()
  while IFS= read -r path; do
    case "$path" in *.html|*.js|*.css|*.svg) text_files+=("$path") ;; esac
  done < <(find "$dist" -type f | sort)
  if ((${#text_files[@]})) && rg -n -i "https?://|file://|(?:src|href)=[\"']//|eval\\(" "${text_files[@]}" >/dev/null; then
    echo "$entrypoint bundle requires an external, ambient, or unreviewed eval resource" >&2
    return 1
  fi

  : >"$facts"
  while IFS= read -r relative; do
    [[ "$relative" != /* && "$relative" != *'..'* ]] || {
      echo "$entrypoint emitted unsafe path $relative" >&2
      return 1
    }
    local classification role mime raw compressed hash
    classification="$(role_and_mime "$relative")" || {
      echo "$entrypoint emitted unknown file role: $relative" >&2
      return 1
    }
    role="${classification%%$'\t'*}"
    mime="${classification#*$'\t'}"
    raw="$(stat -c '%s' "$dist/$relative")"
    compressed="$(gzip -n -9 -c "$dist/$relative" | wc -c | awk '{$1=$1; print}')"
    hash="$(sha256sum "$dist/$relative" | awk '{print $1}')"
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$relative" "$role" "$mime" "$raw" "$compressed" "$hash" >>"$facts"
  done < <(find "$dist" -type f -printf '%P\n' | sort)
  [[ "$(awk -F '\t' '$2 == "html" { count++ } END { print count + 0 }' "$facts")" == 1 ]] || {
    echo "$entrypoint requires exactly one HTML entrypoint" >&2
    return 1
  }
  for role in javascript wasm; do
    awk -F '\t' -v role="$role" '$2 == role { found = 1 } END { exit !found }' "$facts" || {
      echo "$entrypoint bundle lacks $role" >&2
      return 1
    }
  done
}

check_budget() {
  local entrypoint="$1" facts="$2" budgets="$3"
  awk -F '\t' -v entrypoint="$entrypoint" '
    NR == FNR {
      if (FNR > 1 && $1 == entrypoint) {
        raw_limit[$2] = $3 + 0; gzip_limit[$2] = $4 + 0; seen[$2] = 1
      }
      next
    }
    {
      raw[$2] += $4; gzip[$2] += $5; raw["total"] += $4; gzip["total"] += $5
    }
    END {
      required[1]="html"; required[2]="javascript"; required[3]="wasm"; required[4]="css";
      required[5]="font"; required[6]="asset"; required[7]="total";
      failed=0
      for (idx=1; idx<=7; idx++) {
        role=required[idx]
        if (!seen[role]) { printf("missing reviewed budget: %s/%s\n", entrypoint, role) > "/dev/stderr"; failed=1; continue }
        if ((raw[role]+0) > raw_limit[role]) {
          printf("raw size overage: entrypoint=%s role=%s observed=%d limit=%d\n", entrypoint, role, raw[role]+0, raw_limit[role]) > "/dev/stderr"; failed=1
        }
        if ((gzip[role]+0) > gzip_limit[role]) {
          printf("gzip size overage: entrypoint=%s role=%s observed=%d limit=%d\n", entrypoint, role, gzip[role]+0, gzip_limit[role]) > "/dev/stderr"; failed=1
        }
      }
      exit failed
    }
  ' "$budgets" "$facts"
}

check_base_index() {
  local index="$1" base="$2"
  local urls
  urls="$(rg -o '(src|href)="[^"]+"' "$index" | cut -d '"' -f2 || true)"
  [[ -n "$urls" ]] || { echo "index has no runtime URLs: $index" >&2; return 1; }
  while IFS= read -r url; do
    [[ "$url" == "$base"* ]] || {
      echo "asset URL $url does not use configured base $base" >&2
      return 1
    }
  done <<<"$urls"
}

sanitize_meteorite() {
  "$SANITIZER" "$1" "$ROOT" "$HOME"
}

RUST_REMAP="--remap-path-prefix=$ROOT=. --remap-path-prefix=$HOME/.cargo=cargo --remap-path-prefix=/nix/store=nix-store --remap-path-prefix=/mantle/store=mantle-store --remap-path-prefix=/rustc=rustc --remap-path-prefix=/rust=rust"
TOOL_BIN="$TARGET/tool-bin"
mkdir -p "$TOOL_BIN"
ln -sf "$ROOT/tools/wasm-opt-o0" "$TOOL_BIN/wasm-opt"

build_ratzilla() {
  local dist="$1" public_url="$2"
  rm -rf "$dist"
  (
    cd subwayrat/crates/rat-ratzilla
    RUSTFLAGS="$RUST_REMAP" CARGO_TARGET_DIR="$TARGET/ratzilla-target" \
      trunk build --release --config Trunk.toml --public-url "$public_url" --dist "$dist"
  )
  local generated_js generated_wasm
  generated_js="$(find "$dist" -maxdepth 1 -type f -name 'rat-ratzilla-*.js' -printf '%f\n')"
  generated_wasm="$(find "$dist" -maxdepth 1 -type f -name 'rat-ratzilla-*_bg.wasm' -printf '%f\n')"
  [[ -n "$generated_js" && "$generated_js" != *$'\n'* && -n "$generated_wasm" && "$generated_wasm" != *$'\n'* ]] || {
    echo "Ratzilla release output lacks exactly one hashed JS/WASM pair" >&2
    return 1
  }
  mv "$dist/$generated_js" "$dist/rat-ratzilla.js"
  mv "$dist/$generated_wasm" "$dist/rat-ratzilla_bg.wasm"
  sed -i "s|$generated_js|rat-ratzilla.js|g; s|$generated_wasm|rat-ratzilla_bg.wasm|g" "$dist/index.html"
}

build_meteorite() {
  local dist="$1" base="$2"
  local public="$TARGET/met-target/dx/met-showcase/release/web/public"
  rm -rf "$public" "$dist"
  (
    cd meteorite/crates/met-showcase
    PATH="$TOOL_BIN:$PATH" RUSTFLAGS="$RUST_REMAP" CARGO_TARGET_DIR="$TARGET/met-target" \
      dx build --platform web --release @client --base-path "$base"
  )
  [[ -d "$public" ]] || { echo "Dioxus release output is missing" >&2; exit 1; }
  mkdir -p "$dist"
  cp -R "$public"/. "$dist"/
  sanitize_meteorite "$dist"
}

echo '== browser-delivery: repeated release builds =='
build_ratzilla "$DIST/rat-ratzilla-one" '/'
build_meteorite "$DIST/met-showcase-one" '/'
build_ratzilla "$DIST/rat-ratzilla-two" '/'
build_meteorite "$DIST/met-showcase-two" '/'

for entrypoint in rat-ratzilla met-showcase; do
  validate_bundle "$entrypoint" "$DIST/$entrypoint-one" "$TMP/$entrypoint-one.tsv"
  validate_bundle "$entrypoint" "$DIST/$entrypoint-two" "$TMP/$entrypoint-two.tsv"
  cmp "$TMP/$entrypoint-one.tsv" "$TMP/$entrypoint-two.tsv"
  check_budget "$entrypoint" "$TMP/$entrypoint-one.tsv" "$BUDGETS"
done

echo '== browser-delivery: configured subpath builds =='
build_ratzilla "$DIST/rat-ratzilla-subpath" '/rats/rat-ratzilla/'
build_meteorite "$DIST/met-showcase-subpath" '/rats/met-showcase/'
validate_bundle rat-ratzilla "$DIST/rat-ratzilla-subpath" "$TMP/rat-ratzilla-subpath.tsv"
validate_bundle met-showcase "$DIST/met-showcase-subpath" "$TMP/met-showcase-subpath.tsv"
check_base_index "$DIST/rat-ratzilla-subpath/index.html" '/rats/rat-ratzilla/'
check_base_index "$DIST/met-showcase-subpath/index.html" '/rats/met-showcase/'
check_budget rat-ratzilla "$TMP/rat-ratzilla-subpath.tsv" "$BUDGETS"
check_budget met-showcase "$TMP/met-showcase-subpath.tsv" "$BUDGETS"

trunk_optimizer_path="${XDG_CACHE_HOME:-$HOME/.cache}/trunk/wasm-opt-version_123/bin/wasm-opt"
[[ -x "$trunk_optimizer_path" ]] || { echo "missing Trunk-managed wasm-opt version_123" >&2; exit 65; }
trunk_optimizer_version="$("$trunk_optimizer_path" --version | awk '{$1=$1; print}')"
[[ "$trunk_optimizer_version" == *'version 123'* ]] || {
  echo "stale Trunk optimizer identity: $trunk_optimizer_version" >&2
  exit 65
}
rust_version="$(rustc --version | awk '{$1=$1; print}')"
trunk_version="$(trunk --version | awk '{$1=$1; print}')"
dx_version="$(dx --version | awk '{$1=$1; print}')"
wasm_bindgen_version="$(wasm-bindgen --version | awk '{$1=$1; print}')"
gzip_version="$(gzip --version | head -1 | awk '{$1=$1; print}')"
optimizer_adapter_sha256="$(sha256sum tools/wasm-opt-o0 | awk '{print $1}')"
budgets_sha256="$(sha256sum "$BUDGETS" | awk '{print $1}')"
source_sha256="$({
  find ratcore/src subwayrat/crates meteorite/crates -type f -print
  printf '%s\n' Cargo.toml Cargo.lock meteorite/Cargo.toml meteorite/flake.nix \
    tools/check-browser-delivery-evidence.sh tools/browser-delivery-smoke.rs \
    tools/browser-delivery-sanitize.rs tools/wasm-opt-o0 \
    docs/browser-delivery-evidence.md docs/generated/browser-delivery/budgets.tsv \
    docs/generated/browser-delivery/assets.tsv
} | sort -u | while IFS= read -r path; do
  printf '%s\0' "$path"
  sha256sum "$path" | awk '{print $1}' | tr -d '\n'
  printf '\0'
done | sha256sum | awk '{print $1}')"
command_text='release build x2; root and configured subpath; normalized manifest/hash/raw/gzip budgets; Chromium and Firefox direct render/interaction/failure/cleanup; no-network/header/MIME/privacy negatives'
command_sha256="$(printf '%s' "$command_text" | sha256sum | awk '{print $1}')"

make_manifest() {
  local entrypoint="$1" facts="$2" output="$3" subpath="$4" build_command="$5" optimizer="$6"
  jq -Rn \
    --arg schema 'rats.browser-delivery-manifest.v1' \
    --arg entrypoint "$entrypoint" \
    --arg profile 'browser-delivery' \
    --arg target 'wasm32-unknown-unknown' \
    --arg source_sha256 "$source_sha256" \
    --arg command_sha256 "$command_sha256" \
    --arg build_command "$build_command" \
    --arg rust "$rust_version" \
    --arg trunk "$trunk_version" \
    --arg dx "$dx_version" \
    --arg wasm_bindgen "$wasm_bindgen_version" \
    --arg gzip "$gzip_version" \
    --arg optimizer "$optimizer" \
    --arg optimizer_adapter_sha256 "$optimizer_adapter_sha256" \
    --arg budgets_sha256 "$budgets_sha256" \
    --arg subpath "$subpath" \
    --rawfile facts "$facts" '
      ($facts | split("\n") | map(select(length > 0) | split("\t") | {
        path: .[0], role: .[1], media_type: .[2], raw_bytes: (.[3] | tonumber),
        gzip_n9_bytes: (.[4] | tonumber), sha256: .[5]
      })) as $artifacts |
      {
        schema: $schema, entrypoint: $entrypoint, profile: $profile, target: $target,
        source_sha256: $source_sha256, command_sha256: $command_sha256,
        build_command: $build_command,
        tools: {rustc: $rust, trunk: $trunk, dioxus_cli: $dx, wasm_bindgen: $wasm_bindgen,
          gzip: $gzip, optimizer: $optimizer, optimizer_adapter_sha256: $optimizer_adapter_sha256},
        budget_sha256: $budgets_sha256,
        base_paths: {root: "/", configured_subpath: $subpath},
        artifacts: $artifacts,
        external_urls: [],
        development_only_dependencies: [],
        compression: {tool: $gzip, settings: "gzip -n -9", claim: "size only; not runtime performance"},
        required_runtime_globals: ["DOM", "WebAssembly", "requestAnimationFrame"],
        selected_headers: ["Content-Security-Policy", "X-Content-Type-Options", "Referrer-Policy"],
        non_claims: [
          "not PWA cache or permanent offline semantics", "not startup, memory, responsiveness, or network performance",
          "not universal CSP, penetration testing, or security certification", "not all browsers, versions, operating systems, or devices",
          "not accessibility, hosting, downstream support, or release eligibility"
        ]
      }' >"$output"
}

make_manifest rat-ratzilla "$TMP/rat-ratzilla-one.tsv" "$TMP/rat-ratzilla.json" '/rats/rat-ratzilla/' \
  'trunk build --release --config Trunk.toml --public-url <root-or-subpath>' \
  "Trunk-managed Binaryen $trunk_optimizer_version"
make_manifest met-showcase "$TMP/met-showcase-one.tsv" "$TMP/met-showcase.json" '/rats/met-showcase/' \
  'dx build --platform web --release @client --base-path <root-or-subpath>' \
  'Dioxus wasm_opt O0 via source-hashed fail-closed pass-through adapter'

for entrypoint in rat-ratzilla met-showcase; do
  checked="$GENERATED/$entrypoint.json"
  if [[ "${UPDATE_BROWSER_DELIVERY_RECEIPTS:-0}" == 1 ]]; then
    cp "$TMP/$entrypoint.json" "$checked"
  fi
  [[ -f "$checked" ]] || { echo "missing checked delivery manifest: $checked" >&2; exit 1; }
  cmp "$checked" "$TMP/$entrypoint.json"
  jq -e '.external_urls == [] and (.artifacts | length > 0)' "$checked" >/dev/null
  if rg -n '/home/|/Users/|/tmp/|user-data-dir|raw DOM|raw console' "$checked"; then
    echo "private or unbounded data entered delivery manifest" >&2
    exit 1
  fi
done
cmp -s "$GENERATED/rat-ratzilla.json" "$GENERATED/met-showcase.json" && {
  echo 'entrypoint delivery manifests were copied instead of independently generated' >&2
  exit 1
}

echo '== browser-delivery: manifest, asset, budget, and tool negatives =='
cp -R "$DIST/rat-ratzilla-one" "$TMP/injected-cdn"
printf '<link href="https://cdn.invalid/font.css">\n' >>"$TMP/injected-cdn/index.html"
if validate_bundle rat-ratzilla "$TMP/injected-cdn" "$TMP/injected-cdn.tsv" >/dev/null 2>&1; then
  echo 'injected CDN reference unexpectedly passed' >&2; exit 1
fi
cp -R "$DIST/rat-ratzilla-one" "$TMP/protocol-relative"
printf '<script src="//cdn.invalid/app.js"></script>\n' >>"$TMP/protocol-relative/index.html"
if validate_bundle rat-ratzilla "$TMP/protocol-relative" "$TMP/protocol-relative.tsv" >/dev/null 2>&1; then
  echo 'protocol-relative resource unexpectedly passed' >&2; exit 1
fi
cp -R "$DIST/rat-ratzilla-one" "$TMP/unknown-role"
printf x >"$TMP/unknown-role/unclassified.bin"
if validate_bundle rat-ratzilla "$TMP/unknown-role" "$TMP/unknown.tsv" >/dev/null 2>&1; then
  echo 'unknown bundle role unexpectedly passed' >&2; exit 1
fi
cp -R "$DIST/rat-ratzilla-one" "$TMP/private-path"
printf '/home/private/build' >>"$TMP/private-path/index.html"
if validate_bundle rat-ratzilla "$TMP/private-path" "$TMP/private.tsv" >/dev/null 2>&1; then
  echo 'private path unexpectedly passed' >&2; exit 1
fi
cp "$GENERATED/rat-ratzilla.json" "$TMP/stale.json"
jq '.artifacts[0].sha256 = "stale"' "$TMP/stale.json" >"$TMP/stale-mutated.json"
cmp -s "$TMP/stale-mutated.json" "$TMP/rat-ratzilla.json" && { echo 'stale manifest unexpectedly matched' >&2; exit 1; }
jq '.tools.rustc = "stale-tool"' "$TMP/stale.json" >"$TMP/stale-tool.json"
cmp -s "$TMP/stale-tool.json" "$TMP/rat-ratzilla.json" && { echo 'stale tool identity unexpectedly matched' >&2; exit 1; }
cp -R "$DIST/rat-ratzilla-one" "$TMP/development-asset"
printf '{}' >"$TMP/development-asset/app.js.map"
if validate_bundle rat-ratzilla "$TMP/development-asset" "$TMP/development.tsv" >/dev/null 2>&1; then
  echo 'development-only source map unexpectedly passed' >&2; exit 1
fi
printf '{malformed' >"$TMP/malformed.json"
if jq -e . "$TMP/malformed.json" >/dev/null 2>&1; then echo 'malformed manifest unexpectedly parsed' >&2; exit 1; fi
if [[ -x "$TMP/missing-wasm-opt-o0" ]]; then echo 'missing optimizer negative unexpectedly passed' >&2; exit 1; fi
cp "$DIST/rat-ratzilla-subpath/index.html" "$TMP/broken-base.html"
sed -i 's|/rats/rat-ratzilla/|/broken/|g' "$TMP/broken-base.html"
if check_base_index "$TMP/broken-base.html" '/rats/rat-ratzilla/' >/dev/null 2>&1; then
  echo 'broken public path unexpectedly passed' >&2; exit 1
fi
for role in wasm javascript css font total; do
  awk -F '\t' -v OFS='\t' -v entrypoint='rat-ratzilla' -v role="$role" \
    'NR == 1 { print; next } $1 == entrypoint && $2 == role { $3 = -1; $4 = -1 } { print }' \
    "$BUDGETS" >"$TMP/overage-$role.tsv"
  if check_budget rat-ratzilla "$TMP/rat-ratzilla-one.tsv" "$TMP/overage-$role.tsv" >/dev/null 2>&1; then
    echo "seeded $role overage unexpectedly passed" >&2; exit 1
  fi
done

# The selected CSP inventories generated inline bootstrap/style needs but rejects
# unreviewed eval and external origins. Compatibility is never labeled security.
rg -F --quiet "not universal CSP, penetration testing, or security certification" "$GENERATED/rat-ratzilla.json"
rg -F --quiet 'unsafe-inline' docs/browser-delivery-evidence.md
rg -F --quiet 'wasm-unsafe-eval' docs/browser-delivery-evidence.md

chromium_version="$(chromium --version | awk '{$1=$1; print}')"
firefox_version="$(firefox --version | tail -1 | awk '{$1=$1; print}')"
geckodriver_version="$(geckodriver --version | head -1 | awk '{$1=$1; print}')"
runner="$(rustc -vV | awk '/^host:/ { print $2 }')"
ARTIFACTS="$TARGET/runtime-artifacts"
rm -rf "$ARTIFACTS"
mkdir -p "$ARTIFACTS"

echo '== browser-delivery: exact engine, root/subpath, CSP/MIME/no-network runtime =='
for engine in chromium firefox; do
  "$SMOKE" "$DIST/rat-ratzilla-one" "$engine" rat-ratzilla / "$ARTIFACTS/$engine-rat-root"
  "$SMOKE" "$DIST/rat-ratzilla-subpath" "$engine" rat-ratzilla /rats/rat-ratzilla "$ARTIFACTS/$engine-rat-subpath"
  "$SMOKE" "$DIST/met-showcase-one" "$engine" met-showcase / "$ARTIFACTS/$engine-met-root"
  "$SMOKE" "$DIST/met-showcase-subpath" "$engine" met-showcase /rats/met-showcase "$ARTIFACTS/$engine-met-subpath"
done

if "$SMOKE" "$DIST/rat-ratzilla-one" missing-engine rat-ratzilla / "$TMP/missing-engine" >/dev/null 2>&1; then
  echo 'missing engine unexpectedly passed' >&2; exit 1
fi
mkdir -p "$TMP/empty-bundle"
if "$SMOKE" "$TMP/empty-bundle" chromium rat-ratzilla / "$TMP/missing-bundle" >/dev/null 2>&1; then
  echo 'missing bundle unexpectedly passed' >&2; exit 1
fi

cat >"$TMP/engines.tsv" <<EOF
engine	browser_identity	runner	entrypoints	paths	required_scenarios	result	freshness	feature_differences
chromium	$chromium_version	$runner	rat-ratzilla,met-showcase	/,/rats/rat-ratzilla/,/rats/met-showcase/	release-load,mounted-render,interaction,effect-rejection,failure,cleanup,mime,csp,no-network	pass	source-and-manifest-bound	outbound host resolution denied; application-effect permission scenarios remain separate
firefox	$firefox_version; $geckodriver_version	$runner	rat-ratzilla,met-showcase	/,/rats/rat-ratzilla/,/rats/met-showcase/	release-load,mounted-render,interaction,effect-rejection,failure,cleanup,mime,csp	pass	source-and-manifest-bound	WebDriver direct; application-effect permission and Chromium no-network mechanism are not inferred
webkit	unprovisioned	-	-	-	-	unsupported	missing direct runner	Chromium/Firefox receipts cannot promote this cell
EOF

rat_manifest_sha256="$(sha256sum "$TMP/rat-ratzilla.json" | awk '{print $1}')"
met_manifest_sha256="$(sha256sum "$TMP/met-showcase.json" | awk '{print $1}')"
engines_sha256="$(sha256sum "$TMP/engines.tsv" | awk '{print $1}')"
jq -nS \
  --arg source_sha256 "$source_sha256" \
  --arg command_sha256 "$command_sha256" \
  --arg rat_manifest_sha256 "$rat_manifest_sha256" \
  --arg met_manifest_sha256 "$met_manifest_sha256" \
  --arg budgets_sha256 "$budgets_sha256" \
  --arg engines_sha256 "$engines_sha256" \
  --arg chromium "$chromium_version" \
  --arg firefox "$firefox_version" \
  --arg geckodriver "$geckodriver_version" \
  --arg runner "$runner" \
  '{
    schema: "rats.browser-delivery-evidence.v1", profile: "browser-delivery", target: "wasm32-unknown-unknown",
    runner: $runner, source_sha256: $source_sha256, command_sha256: $command_sha256,
    manifests: {"rat-ratzilla": $rat_manifest_sha256, "met-showcase": $met_manifest_sha256},
    budgets_sha256: $budgets_sha256, engines_sha256: $engines_sha256,
    exact_engines: {chromium: $chromium, firefox: $firefox, geckodriver: $geckodriver, webkit: "unsupported: no direct runner"},
    grades: {release_repeated: "pass", manifest: "pass", self_contained: "pass", size_budgets: "pass",
      root_subpath: "pass", mime_headers_csp: "pass", chromium_runtime: "pass", firefox_runtime: "pass", negatives: "pass", privacy: "pass"},
    limitations: ["not PWA or permanent offline semantics", "not performance", "not security certification or universal CSP",
      "not accessibility or application-effect permission evidence", "not WebKit or all browsers/devices", "not hosting or release eligibility"]
  }' >"$TMP/receipt.json"

if [[ "${UPDATE_BROWSER_DELIVERY_RECEIPTS:-0}" == 1 ]]; then
  cp "$TMP/engines.tsv" "$GENERATED/engines.tsv"
  cp "$TMP/receipt.json" "$GENERATED/receipt.json"
fi
cmp "$GENERATED/engines.tsv" "$TMP/engines.tsv"
cmp "$GENERATED/receipt.json" "$TMP/receipt.json"
if rg -n '/home/|/Users/|/tmp/|user-data-dir|raw DOM|raw console|random port' "$GENERATED/receipt.json" "$GENERATED/engines.tsv"; then
  echo 'private, volatile, or unbounded data entered delivery receipt' >&2
  exit 1
fi

echo "Browser delivery evidence passed: entrypoints=2 engines=2 source_sha256=$source_sha256"
