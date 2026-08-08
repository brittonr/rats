#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ADAPTER="$ROOT_DIR/subwayrat/crates/rat-ratzilla/src/knowledge.rs"
RATCORE_KIT="$ROOT_DIR/ratcore/src/adapter/core.rs"
CATALOG="$ROOT_DIR/ratcore/src/catalog/web/data.rs"
DOC="$ROOT_DIR/docs/ratzilla-knowledge-workflow.md"

fail() {
  printf 'ratzilla knowledge boundary failed: %s\n' "$1" >&2
  return 1
}

check_adapter() {
  local source="$1"
  rg -q 'pub struct KnowledgeWorkflowAdapter' "$source" || {
    fail 'missing typed adapter'; return 1;
  }
  rg -q 'authorized_effects: 0' "$source" || {
    fail 'missing zero-effect initialization'; return 1;
  }
  rg -q 'rat_outline::OutlineState' "$source" || {
    fail 'missing outline component integration'; return 1;
  }
  rg -q 'rat_tags::format_tags' "$source" || {
    fail 'missing tags component integration'; return 1;
  }
  rg -q 'rat_backlinks::BacklinksState' "$source" || {
    fail 'missing backlinks component integration'; return 1;
  }
  rg -q 'rat_fuzzy::fuzzy_score' "$source" || {
    fail 'missing fuzzy component integration'; return 1;
  }
  if rg -q 'std::fs|std::process|web_sys|(^|[^[:alnum:]_])(window|document)\(|Clipboard|open_uri' "$source"; then
    fail 'renderer adapter acquired an application or host effect'; return 1
  fi
  if rg -q 'authorized_effects: [1-9]|authorized_effects \+=' "$source"; then
    fail 'renderer adapter fabricated effect success'; return 1
  fi
  if rg -q 'self\.input\.documents[^;]*=' "$source"; then
    fail 'renderer adapter mutates application document state'; return 1
  fi
  if rg -q 'ratcore::renderer|SharedScene|SceneIntent' "$source"; then
    fail 'renderer adapter promotes local paint geometry to a shared scene'; return 1
  fi
}

check_ratcore() {
  if rg -q 'ratatui|ratzilla|web_sys|KnowledgeWorkflowAdapter|KnowledgeFocus' "$RATCORE_KIT"; then
    fail 'Ratcore knowledge contract imports renderer-owned state'
  fi
}

check_registry_and_docs() {
  rg -q 'super::FIXTURE_KNOWLEDGE_WORKFLOW' "$CATALOG" || fail 'knowledge fixture is absent from Ratzilla catalog support'
  rg -q 'hardware input.*do not prove|do not prove hardware input' "$DOC" || fail 'hardware-input claim boundary is absent'
  rg -q 'screen-reader' "$DOC" || fail 'accessibility claim boundary is absent'
  rg -q 'effect authority' "$DOC" || fail 'effect-authority boundary is absent'
}

self_test() {
  local temporary
  temporary="$(mktemp -d)"
  trap 'rm -rf "$temporary"' RETURN

  cp "$ADAPTER" "$temporary/host-effect.rs"
  printf '\nfn seeded_host_effect() { let _ = std::fs::read("fixture"); }\n' >> "$temporary/host-effect.rs"
  if check_adapter "$temporary/host-effect.rs" >/dev/null 2>&1; then
    fail 'host-effect negative seed passed'
  fi

  cp "$ADAPTER" "$temporary/mutation.rs"
  printf '\n// self.input.documents[0] = seeded_document;\n' >> "$temporary/mutation.rs"
  if check_adapter "$temporary/mutation.rs" >/dev/null 2>&1; then
    fail 'document-mutation negative seed passed'
  fi

  cp "$ADAPTER" "$temporary/effect.rs"
  printf '\n// authorized_effects: 1\n' >> "$temporary/effect.rs"
  if check_adapter "$temporary/effect.rs" >/dev/null 2>&1; then
    fail 'fabricated-effect negative seed passed'
  fi

  cp "$ADAPTER" "$temporary/scene.rs"
  printf '\n// SharedScene promotion seed\n' >> "$temporary/scene.rs"
  if check_adapter "$temporary/scene.rs" >/dev/null 2>&1; then
    fail 'shared-scene negative seed passed'
  fi
}

check_adapter "$ADAPTER"
check_ratcore
check_registry_and_docs
self_test
printf 'ratzilla knowledge boundary passed\n'
