# Rats Mantle/Kiln/Cairn Zero-Nix Monotonic Ratchet DAG.
#
# Runs 4 parallel platform-hygiene verification arms (`mantle-devshell-zero-nix`
# asserting `nix_invocations == 0`, `mantle-manifest-eval`, `kiln-claim-units`,
# and `cairn-policy-check`), converges at Merge(All), aggregates receipts, and
# gates on `RATS_PLATFORM_VERDICT=PASS/FAIL`.
#
# Includes an enabled 6-hour recurring schedule trigger (`rats-mantle-kiln-ratchet-6h`)
# with `overlap_policy = "forbid"` for non-overlapping continuous ratcheting.
#
# Validate with:
#   nickel typecheck workflows/mantle-kiln-ratchet.ncl
#   nickel export workflows/mantle-kiln-ratchet.ncl >/dev/null
#   lattice lint --strict workflows/mantle-kiln-ratchet.ncl
#   lattice plan workflows/mantle-kiln-ratchet.ncl
#   lattice sim --all-branches workflows/mantle-kiln-ratchet.ncl
let S = import "../lib/workflow_contracts.ncl" in
let Workflow = S.Workflow in
let nu_out =
  "let out_root = (($env.RATS_LATTICE_OUT_ROOT? | default \"target/lattice-receipts\") | path join \"mantle-kiln-ratchet\"); mkdir $out_root;"
in
let lane_labels = [
  "mantle-devshell-zero-nix",
  "mantle-manifest-eval",
  "kiln-claim-units",
  "cairn-policy-check",
] in
let preflight_cmd =
  "nu -c '%{nu_out} for tool in [\"nu\" \"mantle\" \"cairn\"] { if (which $tool | is-empty) { error make { msg: $\"missing required platform tool: ($tool)\" } } }; for f in [\"tools/mantle_shell.nu\" \"mantle.ncl\" \".cairn/claim-units.ncl\"] { if not ($f | path exists) { error make { msg: $\"missing required platform manifest: ($f)\" } } }; { arm: \"preflight\", ok: true } | to json --indent 2 | save -f ($out_root | path join \"preflight.json\"); print \"RATS_PLATFORM_PREFLIGHT=PASS\"'"
in
let devshell_zero_nix_cmd =
  "nu -c '%{nu_out} let res = (^nu tools/mantle_shell.nu --check --json | complete); if $res.exit_code != 0 { print -e $res.stderr; error make { msg: \"mantle_shell.nu --check --json failed\" } }; let doc = ($res.stdout | from json); let ok = ($doc.ok? | default false); let nix_inv = ($doc.nix_invocations? | default (-1)); if (not $ok) or ($nix_inv != 0) { error make { msg: $\"zero-Nix devshell invariant violated: ok=($ok) nix_invocations=($nix_inv)\" } }; { arm: \"mantle-devshell-zero-nix\", ok: true, nix_invocations: $nix_inv, receipt: $doc } | to json --indent 2 | save -f ($out_root | path join \"mantle-devshell-zero-nix.json\"); print \"ARM_MANTLE_DEVSHELL_ZERO_NIX=PASS\"'"
in
let mantle_manifest_cmd =
  "nu -c '%{nu_out} let res = (^mantle eval mantle.ncl | complete); if $res.exit_code != 0 { print -e $res.stderr; error make { msg: \"mantle eval mantle.ncl failed\" } }; { arm: \"mantle-manifest-eval\", ok: true, nix_invocations: 0 } | to json --indent 2 | save -f ($out_root | path join \"mantle-manifest-eval.json\"); print \"ARM_MANTLE_MANIFEST_EVAL=PASS\"'"
in
let kiln_claim_units_cmd =
  "nu -c '%{nu_out} let res = (^mantle eval .cairn/claim-units.ncl | complete); if $res.exit_code != 0 { print -e $res.stderr; error make { msg: \"mantle eval .cairn/claim-units.ncl failed\" } }; { arm: \"kiln-claim-units\", ok: true, nix_invocations: 0 } | to json --indent 2 | save -f ($out_root | path join \"kiln-claim-units.json\"); print \"ARM_KILN_CLAIM_UNITS=PASS\"'"
in
let cairn_policy_cmd =
  "nu -c '%{nu_out} let res = (^cairn check --root . | complete); if $res.exit_code != 0 { print -e $res.stderr; error make { msg: \"cairn check --root . failed\" } }; { arm: \"cairn-policy-check\", ok: true, nix_invocations: 0 } | to json --indent 2 | save -f ($out_root | path join \"cairn-policy-check.json\"); print \"ARM_CAIRN_POLICY_CHECK=PASS\"'"
in
let aggregate_cmd =
  "nu -c '%{nu_out} let files = [\"preflight.json\" \"mantle-devshell-zero-nix.json\" \"mantle-manifest-eval.json\" \"kiln-claim-units.json\" \"cairn-policy-check.json\"]; mut all_ok = true; mut total_nix_invocations = 0; for f in $files { let p = ($out_root | path join $f); if not ($p | path exists) { $all_ok = false } else { let doc = (open $p); let ok = ($doc.ok? | default false); let inv = ($doc.nix_invocations? | default 0); $total_nix_invocations = ($total_nix_invocations + $inv); if (not $ok) or ($inv != 0) { $all_ok = false } } }; let verdict = (if $all_ok and ($total_nix_invocations == 0) { \"PASS\" } else { \"FAIL\" }); let text = $\"RATS_PLATFORM_VERDICT=($verdict)\\narms=4/4\\nnix_invocations=($total_nix_invocations)\\n\"; $text | save -f ($out_root | path join \"RATS_PLATFORM_VERDICT.txt\"); print -n $text'"
in
let pass_sink_cmd =
  "nu -c '%{nu_out} let p = ($out_root | path join \"RATS_PLATFORM_VERDICT.txt\"); if not ($p | path exists) { error make { msg: \"missing RATS_PLATFORM_VERDICT.txt\" } }; print -n (open --raw $p)'"
in
let fail_sink_cmd =
  "nu -c '%{nu_out} print -e \"RATS_PLATFORM_VERDICT=FAIL: one or more Mantle/Kiln/Cairn platform ratchet arms failed or invoked legacy Nix\"; exit 1'"
in
(
  {
    meta = {
      name = "mantle-kiln-ratchet",
      description = "Parallel Rats Mantle zero-Nix devshell, Mantle manifest evaluation, Kiln claim-units evaluation, and Cairn policy ratchet DAG converging at Merge(All) and RATS_PLATFORM_VERDICT gating with a 6-hour non-overlapping schedule trigger.",
      created = "2027-01-02T02:45:00Z",
      modified = "2027-01-02T02:45:00Z",
    },
    nodes = [
      S.shell_node 1 "platform-preflight" 0 120,
      S.shell_node 2 "mantle-devshell-zero-nix" 340 0,
      S.shell_node 3 "mantle-manifest-eval" 340 80,
      S.shell_node 4 "kiln-claim-units" 340 160,
      S.shell_node 5 "cairn-policy-check" 340 240,
      S.merge_node 6 "merge-platform-lanes" 700 120 lane_labels,
      S.shell_node 7 "aggregate-platform-verdict" 1040 120,
      S.verdict_condition_node 8 "gate-platform-verdict" 1380 120,
      S.shell_node 9 "seal-platform-pass" 1720 60,
      S.shell_node 10 "abort-platform-fail" 1720 180,
    ],
    edges = [
      # Wave 1 -> Wave 2 parallel fan-out (4 platform ratchet arms)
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
      S.make_shell_no_pipe 1 preflight_cmd 60,
      S.make_shell_no_pipe 2 devshell_zero_nix_cmd 120,
      S.make_shell_no_pipe 3 mantle_manifest_cmd 120,
      S.make_shell_no_pipe 4 kiln_claim_units_cmd 120,
      S.make_shell_no_pipe 5 cairn_policy_cmd 180,
      S.make_merge 6 lane_labels,
      S.make_shell_no_pipe 7 aggregate_cmd 60,
      S.make_verdict_condition 8 "RATS_PLATFORM_VERDICT",
      S.make_shell_no_pipe 9 pass_sink_cmd 30,
      S.make_shell_no_pipe 10 fail_sink_cmd 30,
    ],
    triggers = [
      S.make_schedule_trigger "rats-mantle-kiln-ratchet-6h" "mantle-kiln-ratchet" 21600 true,
    ],
  }
) | Workflow
