# Master Rats Verification & Ratchet Orchestration DAG.
#
# Composes all 5 Rats Lattice verification suites in parallel via native Lattice
# `subworkflow` nodes (`verify-workspace`, `performance-suite`,
# `browser-and-portability`, `quality-and-octet`, `mantle-kiln-ratchet`),
# converges at Merge(All), verifies every child suite's sealed PASS receipt, and
# gates final promotion on `RATS_MASTER_VERDICT=PASS/FAIL`.
#
# Validate with:
#   nickel typecheck workflows/rats-master.ncl
#   nickel export workflows/rats-master.ncl >/dev/null
#   lattice lint --strict workflows/rats-master.ncl
#   lattice plan workflows/rats-master.ncl
#   lattice sim --all-branches workflows/rats-master.ncl
let S = import "../lib/workflow_contracts.ncl" in
let Workflow = S.Workflow in
let out_base = "BASE=\"${RATS_LATTICE_OUT_ROOT:-target/lattice-receipts}\"; OUT=\"$BASE/rats-master\"; mkdir -p \"$OUT\"" in
let suite_labels = [
  "verify-workspace",
  "performance-suite",
  "browser-and-portability",
  "quality-and-octet",
  "mantle-kiln-ratchet",
] in
let preflight_cmd =
  "set -euo pipefail; %{out_base}; rm -f \"$OUT/RATS_MASTER_VERDICT.txt\"; cargo metadata --no-deps --format-version 1 >/dev/null; printf 'RATS_MASTER_PREFLIGHT=PASS\\n'"
in
let aggregate_cmd =
  "set -euo pipefail; %{out_base}; all_ok=1; check_verdict() { local file=\"$1\"; local marker=\"$2\"; if [ ! -f \"$file\" ] || ! grep -Fq \"$marker\" \"$file\"; then all_ok=0; fi; }; check_verdict \"$BASE/verify-workspace/RATS_VERIFY_VERDICT.txt\" 'RATS_VERIFY_VERDICT=PASS'; check_verdict \"$BASE/performance-suite/RATS_PERF_VERDICT.txt\" 'RATS_PERF_VERDICT=PASS'; check_verdict \"$BASE/browser-and-portability/RATS_PORTABILITY_VERDICT.txt\" 'RATS_PORTABILITY_VERDICT=PASS'; check_verdict \"$BASE/quality-and-octet/RATS_QUALITY_VERDICT.txt\" 'RATS_QUALITY_VERDICT=PASS'; check_verdict \"$BASE/mantle-kiln-ratchet/RATS_PLATFORM_VERDICT.txt\" 'RATS_PLATFORM_VERDICT=PASS'; if [ \"$all_ok\" -eq 1 ]; then verdict=PASS; else verdict=FAIL; fi; printf 'RATS_MASTER_VERDICT=%s\\nsuites=5/5\\n' \"$verdict\" | tee \"$OUT/RATS_MASTER_VERDICT.txt\""
in
let pass_sink_cmd =
  "set -euo pipefail; %{out_base}; test -f \"$OUT/RATS_MASTER_VERDICT.txt\"; cat \"$OUT/RATS_MASTER_VERDICT.txt\""
in
let fail_sink_cmd =
  "set -euo pipefail; printf 'RATS_MASTER_VERDICT=FAIL: one or more Rats verification subworkflows failed\\n' >&2; exit 1"
in
(
  {
    meta = {
      name = "rats-master",
      description = "Master Lattice orchestration DAG composing verify-workspace, performance-suite, browser-and-portability, quality-and-octet, and mantle-kiln-ratchet via parallel subworkflows converging at Merge(All) and RATS_MASTER_VERDICT gating.",
      created = "2027-01-02T02:45:00Z",
      modified = "2027-01-02T02:45:00Z",
    },
    nodes = [
      S.shell_node 1 "master-preflight" 0 160,
      S.subworkflow_node 2 "suite-verify-workspace" 340 0,
      S.subworkflow_node 3 "suite-performance-suite" 340 80,
      S.subworkflow_node 4 "suite-browser-and-portability" 340 160,
      S.subworkflow_node 5 "suite-quality-and-octet" 340 240,
      S.subworkflow_node 6 "suite-mantle-kiln-ratchet" 340 320,
      S.merge_node 7 "merge-all-suites" 700 160 suite_labels,
      S.shell_node 8 "aggregate-master-verdict" 1040 160,
      S.verdict_condition_node 9 "gate-master-verdict" 1380 160,
      S.shell_node 10 "seal-master-pass" 1720 100,
      S.shell_node 11 "abort-master-fail" 1720 220,
    ],
    edges = [
      # Wave 1 -> Wave 2 parallel fan-out across 5 subworkflows
      { source = S.port_out 1, target = S.port_in 2 },
      { source = S.port_out 1, target = S.port_in 3 },
      { source = S.port_out 1, target = S.port_in 4 },
      { source = S.port_out 1, target = S.port_in 5 },
      { source = S.port_out 1, target = S.port_in 6 },
      # Wave 2 -> Wave 3 Merge(All) barrier
      { source = S.port_out 2, target = S.port_merge_in 7 0 },
      { source = S.port_out 3, target = S.port_merge_in 7 1 },
      { source = S.port_out 4, target = S.port_merge_in 7 2 },
      { source = S.port_out 5, target = S.port_merge_in 7 3 },
      { source = S.port_out 6, target = S.port_merge_in 7 4 },
      # Wave 3 -> Wave 4 -> Wave 5 -> Wave 6 master verdict gate & sinks
      { source = S.port_merge_out 7, target = S.port_in 8 },
      { source = S.port_out 8, target = S.port_in 9 },
      { source = S.port_pass 9, target = S.port_in 10 },
      { source = S.port_fail 9, target = S.port_in 11 },
    ],
    configs = [
      S.make_shell_no_pipe 1 preflight_cmd 120,
      S.make_subworkflow 2 "verify-workspace",
      S.make_subworkflow 3 "performance-suite",
      S.make_subworkflow 4 "browser-and-portability",
      S.make_subworkflow 5 "quality-and-octet",
      S.make_subworkflow 6 "mantle-kiln-ratchet",
      S.make_merge 7 suite_labels,
      S.make_shell_no_pipe 8 aggregate_cmd 60,
      S.make_verdict_condition 9 "RATS_MASTER_VERDICT",
      S.make_shell_no_pipe 10 pass_sink_cmd 30,
      S.make_shell_no_pipe 11 fail_sink_cmd 30,
    ],
    triggers = [],
  }
) | Workflow
