# Parallel Rats performance and telemetry benchmark DAG.
#
# Fans out across `performance-short`, `splat-bench`, `rats-telemetry-bottlenecks`,
# and `performance-extended` in parallel, converges at Merge(All), aggregates
# structured receipts, and gates promotion on `RATS_PERF_VERDICT=PASS/FAIL`.
#
# Validate with:
#   nickel typecheck workflows/performance-suite.ncl
#   nickel export workflows/performance-suite.ncl >/dev/null
#   lattice lint --strict workflows/performance-suite.ncl
#   lattice plan workflows/performance-suite.ncl
#   lattice sim --all-branches workflows/performance-suite.ncl
let S = import "../lib/workflow_contracts.ncl" in
let Workflow = S.Workflow in
let out_setup = "OUT=\"${RATS_LATTICE_OUT_ROOT:-target/lattice-receipts}/performance-suite\"; mkdir -p \"$OUT\"" in
let lane_labels = [
  "performance-short",
  "splat-bench",
  "rats-telemetry-bottlenecks",
  "performance-extended",
] in
let preflight_cmd =
  "set -euo pipefail; %{out_setup}; rm -f \"$OUT\"/*.status \"$OUT/bottlenecks.json\" \"$OUT/otlp.json\" \"$OUT/RATS_PERF_VERDICT.txt\"; cargo metadata --no-deps --format-version 1 >/dev/null; printf 'PASS\\n' > \"$OUT/preflight.status\"; printf 'lane=perf-preflight status=PASS\\n'"
in
let lane_cmd = fun name cmd =>
  "set -euo pipefail; %{out_setup}; %{cmd}; printf 'PASS\\n' > \"$OUT/%{name}.status\"; printf 'lane=%{name} status=PASS\\n'"
in
let telemetry_cmd =
  "cargo run --release -p rats-telemetry --example e2e_bottlenecks -- \"$OUT/bottlenecks.json\" \"$OUT/otlp.json\" && test -s \"$OUT/bottlenecks.json\" && test -s \"$OUT/otlp.json\""
in
let aggregate_cmd =
  "set -euo pipefail; %{out_setup}; all_ok=1; for lane in performance-short splat-bench rats-telemetry-bottlenecks performance-extended; do if [ ! -f \"$OUT/$lane.status\" ] || ! grep -qx 'PASS' \"$OUT/$lane.status\"; then all_ok=0; fi; done; if [ ! -s \"$OUT/bottlenecks.json\" ] || [ ! -s \"$OUT/otlp.json\" ]; then all_ok=0; fi; if [ \"$all_ok\" -eq 1 ]; then verdict=PASS; else verdict=FAIL; fi; printf 'RATS_PERF_VERDICT=%s\\nlanes=4/4\\nbottlenecks_json=%s/bottlenecks.json\\notlp_json=%s/otlp.json\\n' \"$verdict\" \"$OUT\" \"$OUT\" | tee \"$OUT/RATS_PERF_VERDICT.txt\""
in
let pass_sink_cmd =
  "set -euo pipefail; %{out_setup}; test -f \"$OUT/RATS_PERF_VERDICT.txt\"; cat \"$OUT/RATS_PERF_VERDICT.txt\""
in
let fail_sink_cmd =
  "set -euo pipefail; printf 'RATS_PERF_VERDICT=FAIL: one or more performance or telemetry benchmark lanes failed\\n' >&2; exit 1"
in
(
  {
    meta = {
      name = "performance-suite",
      description = "Parallel Rats performance, splat benchmark, and OpenTelemetry bottleneck capture DAG converging at Merge(All) and RATS_PERF_VERDICT gating.",
      created = "2027-01-02T02:45:00Z",
      modified = "2027-01-02T02:45:00Z",
    },
    nodes = [
      S.shell_node 1 "perf-preflight" 0 120,
      S.shell_node 2 "performance-short" 340 0,
      S.shell_node 3 "splat-bench" 340 80,
      S.shell_node 4 "rats-telemetry-bottlenecks" 340 160,
      S.shell_node 5 "performance-extended" 340 240,
      S.merge_node 6 "merge-perf-lanes" 700 120 lane_labels,
      S.shell_node 7 "aggregate-perf-receipt" 1040 120,
      S.verdict_condition_node 8 "gate-perf-verdict" 1380 120,
      S.shell_node 9 "seal-perf-pass" 1720 60,
      S.shell_node 10 "abort-perf-fail" 1720 180,
    ],
    edges = [
      # Wave 1 -> Wave 2 parallel fan-out (4 performance lanes)
      { source = S.port_out 1, target = S.port_in 2 },
      { source = S.port_out 1, target = S.port_in 3 },
      { source = S.port_out 1, target = S.port_in 4 },
      { source = S.port_out 1, target = S.port_in 5 },
      # Wave 2 -> Wave 3 Merge(All) barrier
      { source = S.port_out 2, target = S.port_merge_in 6 0 },
      { source = S.port_out 3, target = S.port_merge_in 6 1 },
      { source = S.port_out 4, target = S.port_merge_in 6 2 },
      { source = S.port_out 5, target = S.port_merge_in 6 3 },
      # Wave 3 -> Wave 4 -> Wave 5 -> Wave 6 verdict gate & sinks
      { source = S.port_merge_out 6, target = S.port_in 7 },
      { source = S.port_out 7, target = S.port_in 8 },
      { source = S.port_pass 8, target = S.port_in 9 },
      { source = S.port_fail 8, target = S.port_in 10 },
    ],
    configs = [
      S.make_shell_no_pipe 1 preflight_cmd 120,
      S.make_shell_no_pipe 2 (lane_cmd "performance-short" "cargo xtask check performance-short") 900,
      S.make_shell_no_pipe 3 (lane_cmd "splat-bench" "bash tools/check-splat-bench.sh \"${RATS_SPLAT_BENCH_MODE:-policy}\"") 600,
      S.make_shell_no_pipe 4 (lane_cmd "rats-telemetry-bottlenecks" telemetry_cmd) 600,
      S.make_shell_no_pipe 5 (lane_cmd "performance-extended" "cargo xtask check performance-extended") 1800,
      S.make_merge 6 lane_labels,
      S.make_shell_no_pipe 7 aggregate_cmd 60,
      S.make_verdict_condition 8 "RATS_PERF_VERDICT",
      S.make_shell_no_pipe 9 pass_sink_cmd 30,
      S.make_shell_no_pipe 10 fail_sink_cmd 30,
    ],
    triggers = [],
  }
) | Workflow
