# Parallel Rats quality, Octet, authority-boundary, and differential proptest DAG.
#
# Fans out across `pre-commit-octet`, `hygiene`, `terminal-glyph-boundary`,
# `terminal-image-boundary`, `downstream-authority`, and `differential-proptests`
# in parallel, converges at Merge(All), aggregates receipts, and gates on
# `RATS_QUALITY_VERDICT=PASS/FAIL`.
#
# Validate with:
#   nickel typecheck workflows/quality-and-octet.ncl
#   nickel export workflows/quality-and-octet.ncl >/dev/null
#   lattice lint --strict workflows/quality-and-octet.ncl
#   lattice plan workflows/quality-and-octet.ncl
#   lattice sim --all-branches workflows/quality-and-octet.ncl
let S = import "../lib/workflow_contracts.ncl" in
let Workflow = S.Workflow in
let out_setup = "OUT=\"${RATS_LATTICE_OUT_ROOT:-target/lattice-receipts}/quality-and-octet\"; mkdir -p \"$OUT\"" in
let lane_labels = [
  "pre-commit-octet",
  "hygiene",
  "terminal-glyph-boundary",
  "terminal-image-boundary",
  "downstream-authority",
  "differential-proptests",
] in
let preflight_cmd =
  "set -euo pipefail; %{out_setup}; rm -f \"$OUT\"/*.status \"$OUT/RATS_QUALITY_VERDICT.txt\"; cargo metadata --no-deps --format-version 1 >/dev/null; printf 'PASS\\n' > \"$OUT/preflight.status\"; printf 'lane=quality-preflight status=PASS\\n'"
in
let lane_cmd = fun name cmd =>
  "set -euo pipefail; %{out_setup}; %{cmd}; printf 'PASS\\n' > \"$OUT/%{name}.status\"; printf 'lane=%{name} status=PASS\\n'"
in
let differential_proptests_body =
  "cargo test -p rat-test-kit --test differential_ratcore && cargo test -p rat-diff --test differential_diff && cargo test -p rat-editor --test differential_editor && cargo test -p rat-spreadsheet --test differential_spreadsheet && cargo test -p rat-markdown --test differential_markdown && cargo test -p rat-fuzzy --test differential_fuzzy && cargo test -p rat-scrolltile --test prop_layout"
in
let aggregate_cmd =
  "set -euo pipefail; %{out_setup}; all_ok=1; for lane in pre-commit-octet hygiene terminal-glyph-boundary terminal-image-boundary downstream-authority differential-proptests; do if [ ! -f \"$OUT/$lane.status\" ] || ! grep -qx 'PASS' \"$OUT/$lane.status\"; then all_ok=0; fi; done; if [ \"$all_ok\" -eq 1 ]; then verdict=PASS; else verdict=FAIL; fi; printf 'RATS_QUALITY_VERDICT=%s\\nlanes=6/6\\n' \"$verdict\" | tee \"$OUT/RATS_QUALITY_VERDICT.txt\""
in
let pass_sink_cmd =
  "set -euo pipefail; %{out_setup}; test -f \"$OUT/RATS_QUALITY_VERDICT.txt\"; cat \"$OUT/RATS_QUALITY_VERDICT.txt\""
in
let fail_sink_cmd =
  "set -euo pipefail; printf 'RATS_QUALITY_VERDICT=FAIL: one or more quality, Octet, boundary, or differential-proptest lanes failed\\n' >&2; exit 1"
in
(
  {
    meta = {
      name = "quality-and-octet",
      description = "Parallel Rats quality, Octet lint baseline, hygiene, terminal-glyph/image boundary, downstream authority, and differential property-test DAG converging at Merge(All) and RATS_QUALITY_VERDICT gating.",
      created = "2027-01-02T02:45:00Z",
      modified = "2027-01-02T02:45:00Z",
    },
    nodes = [
      S.shell_node 1 "quality-preflight" 0 160,
      S.shell_node 2 "pre-commit-octet" 340 0,
      S.shell_node 3 "hygiene" 340 64,
      S.shell_node 4 "terminal-glyph-boundary" 340 128,
      S.shell_node 5 "terminal-image-boundary" 340 192,
      S.shell_node 6 "downstream-authority" 340 256,
      S.shell_node 7 "differential-proptests" 340 320,
      S.merge_node 8 "merge-quality-lanes" 700 160 lane_labels,
      S.shell_node 9 "aggregate-quality-verdict" 1040 160,
      S.verdict_condition_node 10 "gate-quality-verdict" 1380 160,
      S.shell_node 11 "seal-quality-pass" 1720 100,
      S.shell_node 12 "abort-quality-fail" 1720 220,
    ],
    edges = [
      # Wave 1 -> Wave 2 parallel fan-out (6 quality & boundary lanes)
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
      S.make_shell_no_pipe 1 preflight_cmd 120,
      S.make_shell_no_pipe 2 (lane_cmd "pre-commit-octet" "bash tools/pre-commit-octet.sh") 1200,
      S.make_shell_no_pipe 3 (lane_cmd "hygiene" "cargo xtask check hygiene") 300,
      S.make_shell_no_pipe 4 (lane_cmd "terminal-glyph-boundary" "cargo xtask check terminal-glyph-boundary") 600,
      S.make_shell_no_pipe 5 (lane_cmd "terminal-image-boundary" "cargo xtask check terminal-image-boundary") 600,
      S.make_shell_no_pipe 6 (lane_cmd "downstream-authority" "cargo xtask check downstream-authority") 600,
      S.make_shell_no_pipe 7 (lane_cmd "differential-proptests" differential_proptests_body) 900,
      S.make_merge 8 lane_labels,
      S.make_shell_no_pipe 9 aggregate_cmd 60,
      S.make_verdict_condition 10 "RATS_QUALITY_VERDICT",
      S.make_shell_no_pipe 11 pass_sink_cmd 30,
      S.make_shell_no_pipe 12 fail_sink_cmd 30,
    ],
    triggers = [],
  }
) | Workflow
