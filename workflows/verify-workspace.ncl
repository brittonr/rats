# Parallel Rats workspace verification DAG.
#
# Replaces sequential workspace verification with 9 parallel fan-out lanes
# (`ratcore`, `rats-verify`, `splat-core`, `subwayrat-core`, `meteorite-core`,
# `iced-core`, `mobile-folio`, `rats-telemetry`, `hygiene`) converging at a
# Merge(All) barrier, verdict aggregation, Condition gate
# (`RATS_VERIFY_VERDICT=PASS/FAIL`), and sealed PASS/FAIL sinks.
#
# Validate with:
#   nickel typecheck workflows/verify-workspace.ncl
#   nickel export workflows/verify-workspace.ncl >/dev/null
#   lattice lint --strict workflows/verify-workspace.ncl
#   lattice plan workflows/verify-workspace.ncl
#   lattice sim --all-branches workflows/verify-workspace.ncl
let S = import "../lib/workflow_contracts.ncl" in
let Workflow = S.Workflow in
let out_setup = "OUT=\"${RATS_LATTICE_OUT_ROOT:-target/lattice-receipts}/verify-workspace\"; mkdir -p \"$OUT\"" in
let lane_labels = [
  "ratcore",
  "rats-verify",
  "splat-core",
  "subwayrat-core",
  "meteorite-core",
  "iced-core",
  "mobile-folio",
  "rats-telemetry",
  "hygiene",
] in
let preflight_cmd =
  "set -euo pipefail; %{out_setup}; rm -f \"$OUT\"/*.status \"$OUT/RATS_VERIFY_VERDICT.txt\"; cargo metadata --no-deps --format-version 1 >/dev/null; printf 'PASS\\n' > \"$OUT/preflight.status\"; printf 'lane=preflight status=PASS\\n'"
in
let lane_cmd = fun name cmd =>
  "set -euo pipefail; %{out_setup}; %{cmd}; printf 'PASS\\n' > \"$OUT/%{name}.status\"; printf 'lane=%{name} status=PASS\\n'"
in
let mobile_folio_body =
  "cargo test -p rats-iced && bash -n tools/build-mobile-folio-android.sh && if [ -n \"${ANDROID_HOME:-}\" ] && [ -n \"${ANDROID_NDK_HOME:-}\" ] && [ -n \"${JAVA_HOME:-}\" ]; then cargo xtask check mobile-folio; elif [ \"${RATS_REQUIRE_ANDROID:-0}\" = \"1\" ]; then echo 'mobile-folio requires ANDROID_HOME, ANDROID_NDK_HOME, JAVA_HOME' >&2; exit 65; else printf 'mobile-folio: android sdk absent, verified rats-iced facade and build script syntax\\n'; fi"
in
let aggregate_cmd =
  "set -euo pipefail; %{out_setup}; all_ok=1; for lane in ratcore rats-verify splat-core subwayrat-core meteorite-core iced-core mobile-folio rats-telemetry hygiene; do if [ ! -f \"$OUT/$lane.status\" ] || ! grep -qx 'PASS' \"$OUT/$lane.status\"; then all_ok=0; fi; done; if [ \"$all_ok\" -eq 1 ]; then verdict=PASS; else verdict=FAIL; fi; printf 'RATS_VERIFY_VERDICT=%s\\nlanes=9/9\\n' \"$verdict\" | tee \"$OUT/RATS_VERIFY_VERDICT.txt\""
in
let pass_sink_cmd =
  "set -euo pipefail; %{out_setup}; test -f \"$OUT/RATS_VERIFY_VERDICT.txt\"; cat \"$OUT/RATS_VERIFY_VERDICT.txt\""
in
let fail_sink_cmd =
  "set -euo pipefail; printf 'RATS_VERIFY_VERDICT=FAIL: one or more workspace verification lanes failed\\n' >&2; exit 1"
in
(
  {
    meta = {
      name = "verify-workspace",
      description = "Parallel Rats workspace verification DAG across 9 independent crate and hygiene lanes converging at Merge(All) and RATS_VERIFY_VERDICT PASS/FAIL gating.",
      created = "2026-07-20T00:00:00Z",
      modified = "2027-01-02T02:45:00Z",
    },
    nodes = [
      S.shell_node 1 "workspace-preflight" 0 160,
      S.shell_node 2 "ratcore" 320 0,
      S.shell_node 3 "rats-verify" 320 40,
      S.shell_node 4 "splat-core" 320 80,
      S.shell_node 5 "subwayrat-core" 320 120,
      S.shell_node 6 "meteorite-core" 320 160,
      S.shell_node 7 "iced-core" 320 200,
      S.shell_node 8 "mobile-folio" 320 240,
      S.shell_node 9 "rats-telemetry" 320 280,
      S.shell_node 10 "hygiene" 320 320,
      S.merge_node 11 "merge-all-lanes" 680 160 lane_labels,
      S.shell_node 12 "aggregate-verify-verdict" 1020 160,
      S.verdict_condition_node 13 "gate-verify-verdict" 1360 160,
      S.shell_node 14 "seal-verify-pass" 1700 100,
      S.shell_node 15 "abort-verify-fail" 1700 220,
    ],
    edges = [
      # Wave 1 -> Wave 2 parallel fan-out (9 lanes)
      { source = S.port_out 1, target = S.port_in 2 },
      { source = S.port_out 1, target = S.port_in 3 },
      { source = S.port_out 1, target = S.port_in 4 },
      { source = S.port_out 1, target = S.port_in 5 },
      { source = S.port_out 1, target = S.port_in 6 },
      { source = S.port_out 1, target = S.port_in 7 },
      { source = S.port_out 1, target = S.port_in 8 },
      { source = S.port_out 1, target = S.port_in 9 },
      { source = S.port_out 1, target = S.port_in 10 },
      # Wave 2 -> Wave 3 Merge(All) barrier
      { source = S.port_out 2, target = S.port_merge_in 11 0 },
      { source = S.port_out 3, target = S.port_merge_in 11 1 },
      { source = S.port_out 4, target = S.port_merge_in 11 2 },
      { source = S.port_out 5, target = S.port_merge_in 11 3 },
      { source = S.port_out 6, target = S.port_merge_in 11 4 },
      { source = S.port_out 7, target = S.port_merge_in 11 5 },
      { source = S.port_out 8, target = S.port_merge_in 11 6 },
      { source = S.port_out 9, target = S.port_merge_in 11 7 },
      { source = S.port_out 10, target = S.port_merge_in 11 8 },
      # Wave 3 -> Wave 4 -> Wave 5 -> Wave 6 verdict gate & sinks
      { source = S.port_merge_out 11, target = S.port_in 12 },
      { source = S.port_out 12, target = S.port_in 13 },
      { source = S.port_pass 13, target = S.port_in 14 },
      { source = S.port_fail 13, target = S.port_in 15 },
    ],
    configs = [
      S.make_shell_no_pipe 1 preflight_cmd 120,
      S.make_shell_no_pipe 2 (lane_cmd "ratcore" "cargo fmt --check -p ratcore && cargo test -p ratcore") 600,
      S.make_shell_no_pipe 3 (lane_cmd "rats-verify" "cargo test -p rats-verify --lib") 600,
      S.make_shell_no_pipe 4 (lane_cmd "splat-core" "cargo test -p splat-core") 600,
      S.make_shell_no_pipe 5 (lane_cmd "subwayrat-core" "cargo test -p rat-widgets -p rat-editor -p rat-diff -p rat-spreadsheet -p rat-markdown -p rat-fuzzy -p rat-chrome") 600,
      S.make_shell_no_pipe 6 (lane_cmd "meteorite-core" "cargo test -p met-core -p met-widgets -p met-markdown -p met-splat") 600,
      S.make_shell_no_pipe 7 (lane_cmd "iced-core" "cargo test -p iced-widgets -p iced-splat") 600,
      S.make_shell_no_pipe 8 (lane_cmd "mobile-folio" mobile_folio_body) 900,
      S.make_shell_no_pipe 9 (lane_cmd "rats-telemetry" "cargo test -p rats-telemetry") 300,
      S.make_shell_no_pipe 10 (lane_cmd "hygiene" "cargo xtask check hygiene") 300,
      S.make_merge 11 lane_labels,
      S.make_shell_no_pipe 12 aggregate_cmd 60,
      S.make_verdict_condition 13 "RATS_VERIFY_VERDICT",
      S.make_shell_no_pipe 14 pass_sink_cmd 30,
      S.make_shell_no_pipe 15 fail_sink_cmd 30,
    ],
    triggers = [],
  }
) | Workflow
