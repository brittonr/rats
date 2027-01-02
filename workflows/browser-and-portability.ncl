# Parallel Rats browser and host-portability verification DAG.
#
# Typed Lattice orchestration replacing the sequential multi-step loops in
# `.github/workflows/host-portability.yml` (which stays intact for CI-selection
# tests in `rats-verify`): preflight (`matrix check` + `host-portability`) ->
# parallel fan-out (`native-linux-grades`, `wasm-compile-grades`,
# `subwayrat-web`, `meteorite-showcase-web`, `browser-delivery`, `iced-showcase`)
# -> Merge(All) -> aggregate receipt + Condition gate
# (`RATS_PORTABILITY_VERDICT=PASS/FAIL`).
#
# Validate with:
#   nickel typecheck workflows/browser-and-portability.ncl
#   nickel export workflows/browser-and-portability.ncl >/dev/null
#   lattice lint --strict workflows/browser-and-portability.ncl
#   lattice plan workflows/browser-and-portability.ncl
#   lattice sim --all-branches workflows/browser-and-portability.ncl
let S = import "../lib/workflow_contracts.ncl" in
let Workflow = S.Workflow in
let out_setup = "OUT=\"${RATS_LATTICE_OUT_ROOT:-target/lattice-receipts}/browser-and-portability\"; mkdir -p \"$OUT\" target/portability-receipts" in
let lane_labels = [
  "native-linux-grades",
  "wasm-compile-grades",
  "subwayrat-web",
  "meteorite-showcase-web",
  "browser-delivery",
  "iced-showcase",
] in
let preflight_cmd =
  "set -euo pipefail; %{out_setup}; rm -f \"$OUT\"/*.status \"$OUT/RATS_PORTABILITY_VERDICT.txt\"; cargo xtask matrix check && cargo xtask check host-portability; printf 'PASS\\n' > \"$OUT/preflight.status\"; printf 'lane=portability-preflight status=PASS\\n'"
in
let lane_cmd = fun name cmd =>
  "set -euo pipefail; %{out_setup}; %{cmd}; printf 'PASS\\n' > \"$OUT/%{name}.status\"; printf 'lane=%{name} status=PASS\\n'"
in
let native_linux_body =
  "receipt=\"$OUT/linux.tsv\"; rm -f \"$receipt\"; for pg in 'pure-core compile' 'pure-core native-host-test' 'reusable-subwayrat compile' 'reusable-subwayrat native-host-test' 'native-terminal compile' 'native-terminal native-host-test' 'native-terminal native-runtime-smoke' 'native-iced compile' 'native-iced native-host-test' 'native-iced native-runtime-smoke'; do set -- $pg; cargo xtask matrix run --profile \"$1\" --target x86_64-unknown-linux-gnu --grade \"$2\" --output \"$receipt\"; done"
in
let wasm_compile_body =
  "receipt=\"$OUT/wasm-compile.tsv\"; rm -f \"$receipt\"; for profile in pure-core reusable-subwayrat meteorite-components-wasm ratzilla-web meteorite-web meteorite-showcase-web; do cargo xtask matrix run --profile \"$profile\" --target wasm32-unknown-unknown --grade compile --output \"$receipt\"; done"
in
let aggregate_cmd =
  "set -euo pipefail; %{out_setup}; all_ok=1; for lane in native-linux-grades wasm-compile-grades subwayrat-web meteorite-showcase-web browser-delivery iced-showcase; do if [ ! -f \"$OUT/$lane.status\" ] || ! grep -qx 'PASS' \"$OUT/$lane.status\"; then all_ok=0; fi; done; if [ \"$all_ok\" -eq 1 ]; then verdict=PASS; else verdict=FAIL; fi; printf 'RATS_PORTABILITY_VERDICT=%s\\nlanes=6/6\\n' \"$verdict\" | tee \"$OUT/RATS_PORTABILITY_VERDICT.txt\""
in
let pass_sink_cmd =
  "set -euo pipefail; %{out_setup}; test -f \"$OUT/RATS_PORTABILITY_VERDICT.txt\"; cat \"$OUT/RATS_PORTABILITY_VERDICT.txt\""
in
let fail_sink_cmd =
  "set -euo pipefail; printf 'RATS_PORTABILITY_VERDICT=FAIL: one or more browser or host-portability lanes failed\\n' >&2; exit 1"
in
(
  {
    meta = {
      name = "browser-and-portability",
      description = "Typed Lattice DAG orchestrating host-portability policy preflight and 6 parallel native-Linux, WASM, browser, delivery, and Iced showcase lanes converging at Merge(All) and RATS_PORTABILITY_VERDICT gating.",
      created = "2027-01-02T02:45:00Z",
      modified = "2027-01-02T02:45:00Z",
    },
    nodes = [
      S.shell_node 1 "portability-preflight" 0 160,
      S.shell_node 2 "native-linux-grades" 340 0,
      S.shell_node 3 "wasm-compile-grades" 340 64,
      S.shell_node 4 "subwayrat-web" 340 128,
      S.shell_node 5 "meteorite-showcase-web" 340 192,
      S.shell_node 6 "browser-delivery" 340 256,
      S.shell_node 7 "iced-showcase" 340 320,
      S.merge_node 8 "merge-portability-lanes" 700 160 lane_labels,
      S.shell_node 9 "aggregate-portability-verdict" 1040 160,
      S.verdict_condition_node 10 "gate-portability-verdict" 1380 160,
      S.shell_node 11 "seal-portability-pass" 1720 100,
      S.shell_node 12 "abort-portability-fail" 1720 220,
    ],
    edges = [
      # Wave 1 -> Wave 2 parallel fan-out (6 portability & browser lanes)
      { source = S.port_out 1, target = S.port_in 2 },
      { source = S.port_out 1, target = S.port_in 3 },
      { source = S.port_out 1, target = S.port_in 4 },
      { source = S.port_out 1, target = S.port_in 5 },
      { source = S.port_out 1, target = S.port_in 6 },
      { source = S.port_out 1, target = S.port_in 7 },
      # Wave 2 -> Wave 3 Merge(All) barrier
      { source = S.port_out 2, target = S.port_merge_in 8 0 },
      { source = S.port_out 3, target = S.port_merge_in 8 1 },
      { source = S.port_out 4, target = S.port_merge_in 8 2 },
      { source = S.port_out 5, target = S.port_merge_in 8 3 },
      { source = S.port_out 6, target = S.port_merge_in 8 4 },
      { source = S.port_out 7, target = S.port_merge_in 8 5 },
      # Wave 3 -> Wave 4 -> Wave 5 -> Wave 6 verdict gate & sinks
      { source = S.port_merge_out 8, target = S.port_in 9 },
      { source = S.port_out 9, target = S.port_in 10 },
      { source = S.port_pass 10, target = S.port_in 11 },
      { source = S.port_fail 10, target = S.port_in 12 },
    ],
    configs = [
      S.make_shell_no_pipe 1 preflight_cmd 300,
      S.make_shell_no_pipe 2 (lane_cmd "native-linux-grades" native_linux_body) 1800,
      S.make_shell_no_pipe 3 (lane_cmd "wasm-compile-grades" wasm_compile_body) 1200,
      S.make_shell_no_pipe 4 (lane_cmd "subwayrat-web" "cargo xtask check subwayrat-web") 1200,
      S.make_shell_no_pipe 5 (lane_cmd "meteorite-showcase-web" "cargo xtask check meteorite-showcase-web") 1200,
      S.make_shell_no_pipe 6 (lane_cmd "browser-delivery" "cargo xtask check browser-delivery") 1200,
      S.make_shell_no_pipe 7 (lane_cmd "iced-showcase" "cargo xtask check iced-showcase") 1200,
      S.make_merge 8 lane_labels,
      S.make_shell_no_pipe 9 aggregate_cmd 60,
      S.make_verdict_condition 10 "RATS_PORTABILITY_VERDICT",
      S.make_shell_no_pipe 11 pass_sink_cmd 30,
      S.make_shell_no_pipe 12 fail_sink_cmd 30,
    ],
    triggers = [],
  }
) | Workflow
