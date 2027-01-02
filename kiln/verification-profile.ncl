# Typed Kiln verification profile for brittonr/rats (`kiln.verification-profile.v1`).
# Declares operator-owned verification commands, output/time budgets, protected
# governance paths, Cairn policy bindings, and Lattice workflow DAG mappings.
#
# Validate with:
#   nickel typecheck kiln/verification-profile.ncl
#   mantle eval kiln/verification-profile.ncl >/dev/null
#   kiln-fleet render-verification-profile --repository brittonr/rats
let Exact = fun expected =>
  std.contract.from_predicate (fun value => value == expected)
in
let PositiveInt =
  std.contract.from_predicate (fun value =>
    std.is_number value && value > 0 && std.number.floor value == value
  )
in
let NonEmptyString =
  std.contract.from_predicate (fun value =>
    std.is_string value && std.string.length (std.string.trim value) > 0
  )
in
let Blake3 =
  std.contract.from_predicate (fun value =>
    std.is_string value && std.string.is_match "^[0-9a-f]{64}$" value
  )
in
let SafeRelativePath =
  std.contract.from_predicate (fun value =>
    std.is_string value
    && std.string.length value > 0
    && !(std.string.is_match "^/" value)
    && !(std.string.is_match "\\\\" value)
    && !(std.string.is_match "(^|/)\\.\\.(/|$)" value)
    && !(std.string.is_match "//" value)
  )
in
let CheckKind =
  std.contract.from_predicate (fun value =>
    value == "metadata"
    || value == "policy"
    || value == "unit_test"
    || value == "hygiene"
    || value == "quality_gate"
    || value == "portability"
    || value == "performance"
  )
in
let VerificationLane =
  std.contract.from_predicate (fun value =>
    value == "preflight"
    || value == "workspace"
    || value == "quality"
    || value == "portability"
    || value == "performance"
    || value == "platform"
    || value == "master"
  )
in
let TriggerKind =
  std.contract.from_predicate (fun value =>
    value == "on_push"
    || value == "on_pull_request"
    || value == "scheduled_6h"
    || value == "manual"
  )
in
let UniqueStrings = fun xs =>
  let count = std.array.length xs in
  let deduped =
    std.array.fold_left
      (fun acc item =>
        if std.array.elem item acc then acc else acc @ [item]
      )
      []
      xs
  in
  std.array.length deduped == count
in
let VerificationCheck = {
  id | NonEmptyString,
  kind | CheckKind,
  lane | VerificationLane,
  command | NonEmptyString,
  arguments | Array String,
  prerequisites | Array NonEmptyString,
  acceptance | Array NonEmptyString,
  artifacts | Array SafeRelativePath,
  timeout_ms | PositiveInt,
  allow_network | Bool,
}
in
let LatticeWorkflowMapping = {
  id | NonEmptyString,
  path | SafeRelativePath,
  lane | VerificationLane,
  verdict_env | NonEmptyString,
  timeout_secs | PositiveInt,
  triggers | Array TriggerKind,
}
in
let Budgets = {
  max_checks | PositiveInt,
  max_in_flight | PositiveInt,
  max_stdout_bytes | PositiveInt,
  max_stderr_bytes | PositiveInt,
  max_artifact_bytes | PositiveInt,
  max_file_bytes | PositiveInt,
  default_timeout_ms | PositiveInt,
  max_timeout_ms | PositiveInt,
  teardown_timeout_ms | PositiveInt,
  max_total_wall_clock_ms | PositiveInt,
}
in
let CairnBinding = {
  policy_name | Exact "rats-default",
  policy_source_path | Exact "cairn-policy/default.ncl",
  policy_path | Exact "cairn-policy/generated/cairn-policy.json",
  policy_blake3 | Blake3,
  claim_units_path | Exact ".cairn/claim-units.ncl",
  required_profiles | Exact ["spec-driven", "assurance", "no-spec-delta", "outcome-machine"],
}
in
let ProfileFields = {
  schema | Exact "kiln.verification-profile.v1",
  repository | Exact "brittonr/rats",
  default_branch | Exact "main",
  devshell_runner | Exact "tools/mantle_shell.nu",
  zero_nix_required | Exact true,
  allow_already_satisfied | Exact false,
  reproducer | Exact null,
  environment | { _ : String },
  budgets | Budgets,
  checks | Array VerificationCheck,
  protected_paths | Array SafeRelativePath,
  cairn | CairnBinding,
  lattice_workflows | Array LatticeWorkflowMapping,
  required_non_claims
    | Exact [
      "a declarative verification profile defines allowed checks and bounds; it does not prove that checks executed on any commit",
      "passing workspace checks do not prove semantic completeness, browser visual parity, or release eligibility",
      "declared protected paths are checked by the trusted controller and never authorize worker self-approval",
      "zero-Nix devshell configuration proves local Nix-free resolution only when corroborated by a fresh ratchet receipt",
    ],
}
in
let ProfileInvariants =
  std.contract.from_predicate (fun p =>
    let check_ids = std.array.map (fun c => c.id) p.checks in
    let wf_ids = std.array.map (fun w => w.id) p.lattice_workflows in
    let all_timeouts_bounded =
      std.array.all (fun c => c.timeout_ms <= p.budgets.max_timeout_ms) p.checks
    in
    let all_prereqs_valid =
      std.array.all
        (fun c =>
          std.array.all (fun pre => std.array.elem pre check_ids) c.prerequisites
        )
        p.checks
    in
    std.array.length p.checks > 0
    && std.array.length p.checks <= p.budgets.max_checks
    && UniqueStrings check_ids
    && UniqueStrings wf_ids
    && UniqueStrings p.protected_paths
    && std.array.length p.protected_paths > 0
    && all_timeouts_bounded
    && all_prereqs_valid
    && p.budgets.default_timeout_ms <= p.budgets.max_timeout_ms
    && p.budgets.max_timeout_ms <= p.budgets.max_total_wall_clock_ms
  )
in
let mantle_cargo_check = fun check_id check_kind check_lane check_prereqs check_accept check_timeout check_args => {
  id = check_id,
  kind = check_kind,
  lane = check_lane,
  command = "nu",
  arguments = ["tools/mantle_shell.nu", "--exec", "cargo"] @ check_args,
  prerequisites = check_prereqs,
  acceptance = check_accept,
  artifacts = [],
  timeout_ms = check_timeout,
  allow_network = false,
}
in
({
  schema = "kiln.verification-profile.v1",
  repository = "brittonr/rats",
  default_branch = "main",
  devshell_runner = "tools/mantle_shell.nu",
  zero_nix_required = true,
  allow_already_satisfied = false,
  reproducer = null,
  environment = {
    CARGO_TERM_COLOR = "never",
    RUST_BACKTRACE = "1",
    RATS_USE_NIX = "0",
  },
  budgets = {
    max_checks = 64,
    max_in_flight = 8,
    max_stdout_bytes = 16777216,
    max_stderr_bytes = 4194304,
    max_artifact_bytes = 16777216,
    max_file_bytes = 134217728,
    default_timeout_ms = 600000,
    max_timeout_ms = 3600000,
    teardown_timeout_ms = 5000,
    max_total_wall_clock_ms = 3600000,
  },
  checks = [
    {
      id = "mantle-devshell-zero-nix",
      kind = "policy",
      lane = "platform",
      command = "nu",
      arguments = ["tools/mantle_shell.nu", "--check", "--json"],
      prerequisites = [],
      acceptance = ["mantle.devshell.zero_nix"],
      artifacts = [],
      timeout_ms = 30000,
      allow_network = false,
    },
    {
      id = "mantle-manifest-eval",
      kind = "policy",
      lane = "platform",
      command = "mantle",
      arguments = ["eval", "mantle.ncl"],
      prerequisites = ["mantle-devshell-zero-nix"],
      acceptance = ["mantle.repo.manifest_eval"],
      artifacts = [],
      timeout_ms = 60000,
      allow_network = false,
    },
    {
      id = "kiln-claim-units-eval",
      kind = "policy",
      lane = "platform",
      command = "mantle",
      arguments = ["eval", ".cairn/claim-units.ncl"],
      prerequisites = [],
      acceptance = ["kiln.claim_units.schema_v1"],
      artifacts = [],
      timeout_ms = 30000,
      allow_network = false,
    },
    {
      id = "cairn-policy-check",
      kind = "policy",
      lane = "platform",
      command = "cairn",
      arguments = ["check", "--root", "."],
      prerequisites = ["kiln-claim-units-eval"],
      acceptance = ["cairn.policy.rats_default"],
      artifacts = [],
      timeout_ms = 60000,
      allow_network = false,
    },
    mantle_cargo_check
      "metadata"
      "metadata"
      "preflight"
      ["mantle-devshell-zero-nix"]
      ["workspace.cargo_metadata"]
      120000
      ["metadata", "--no-deps", "--format-version", "1"],
    mantle_cargo_check
      "ratcore"
      "unit_test"
      "workspace"
      ["metadata"]
      ["crate.ratcore.tests"]
      600000
      ["test", "-p", "ratcore"],
    mantle_cargo_check
      "rats-verify"
      "unit_test"
      "workspace"
      ["metadata"]
      ["crate.rats_verify.tests"]
      600000
      ["test", "-p", "rats-verify", "--lib"],
    mantle_cargo_check
      "splat-core"
      "unit_test"
      "workspace"
      ["metadata"]
      ["crate.splat_core.tests"]
      600000
      ["test", "-p", "splat-core"],
    mantle_cargo_check
      "subwayrat-core"
      "unit_test"
      "workspace"
      ["metadata"]
      ["crate.subwayrat.tests"]
      600000
      ["test", "-p", "subwayrat"],
    mantle_cargo_check
      "meteorite-core"
      "unit_test"
      "workspace"
      ["metadata"]
      ["crate.meteorite.tests"]
      600000
      ["test", "-p", "meteorite"],
    mantle_cargo_check
      "iced-core"
      "unit_test"
      "workspace"
      ["metadata"]
      ["crate.rats_iced.tests"]
      600000
      ["test", "-p", "rats-iced"],
    mantle_cargo_check
      "rats-telemetry"
      "unit_test"
      "workspace"
      ["metadata"]
      ["crate.rats_telemetry.tests"]
      600000
      ["test", "-p", "rats-telemetry"],
    {
      id = "hygiene",
      kind = "hygiene",
      lane = "quality",
      command = "tools/check-workspace-hygiene.sh",
      arguments = [],
      prerequisites = ["metadata"],
      acceptance = ["workspace.hygiene"],
      artifacts = [],
      timeout_ms = 300000,
      allow_network = false,
    },
    {
      id = "quality-octet",
      kind = "quality_gate",
      lane = "quality",
      command = "tools/pre-commit-octet.sh",
      arguments = [],
      prerequisites = ["metadata"],
      acceptance = ["workspace.octet_tigerstyle"],
      artifacts = [],
      timeout_ms = 900000,
      allow_network = false,
    },
    {
      id = "host-portability-matrix-policy",
      kind = "portability",
      lane = "portability",
      command = "tools/check-workspace.sh",
      arguments = ["host-portability-matrix-policy"],
      prerequisites = ["metadata"],
      acceptance = ["workspace.host_portability_policy"],
      artifacts = [],
      timeout_ms = 600000,
      allow_network = false,
    },
    {
      id = "performance-short",
      kind = "performance",
      lane = "performance",
      command = "tools/check-workspace.sh",
      arguments = ["performance-short"],
      prerequisites = ["metadata"],
      acceptance = ["workspace.performance_short"],
      artifacts = [],
      timeout_ms = 1200000,
      allow_network = false,
    },
  ],
  protected_paths = [
    "Cargo.toml",
    "dylint.toml",
    "mantle.ncl",
    "mantle.devshell.ncl",
    ".cairn/claim-units.ncl",
    "cairn-policy/default.ncl",
    "cairn-policy/contracts.ncl",
    "cairn-policy/upstream-default.ncl",
    "cairn-policy/generated/cairn-policy.json",
    "kiln/verification-profile.ncl",
    "kiln/mantle-build-profile.ncl",
  ],
  cairn = {
    policy_name = "rats-default",
    policy_source_path = "cairn-policy/default.ncl",
    policy_path = "cairn-policy/generated/cairn-policy.json",
    policy_blake3 = "1a4cf234f5a143c750ed57871678a1ffe91ad84eacea86ddede8a0d56d696c46",
    claim_units_path = ".cairn/claim-units.ncl",
    required_profiles = ["spec-driven", "assurance", "no-spec-delta", "outcome-machine"],
  },
  lattice_workflows = [
    {
      id = "verify-workspace",
      path = "workflows/verify-workspace.ncl",
      lane = "workspace",
      verdict_env = "RATS_VERIFY_VERDICT",
      timeout_secs = 1800,
      triggers = ["on_push", "on_pull_request"],
    },
    {
      id = "performance-suite",
      path = "workflows/performance-suite.ncl",
      lane = "performance",
      verdict_env = "RATS_PERF_VERDICT",
      timeout_secs = 2400,
      triggers = ["on_push", "manual"],
    },
    {
      id = "browser-and-portability",
      path = "workflows/browser-and-portability.ncl",
      lane = "portability",
      verdict_env = "RATS_PORTABILITY_VERDICT",
      timeout_secs = 2400,
      triggers = ["on_push", "on_pull_request"],
    },
    {
      id = "quality-and-octet",
      path = "workflows/quality-and-octet.ncl",
      lane = "quality",
      verdict_env = "RATS_QUALITY_VERDICT",
      timeout_secs = 1800,
      triggers = ["on_push", "on_pull_request"],
    },
    {
      id = "mantle-kiln-ratchet",
      path = "workflows/mantle-kiln-ratchet.ncl",
      lane = "platform",
      verdict_env = "RATS_PLATFORM_VERDICT",
      timeout_secs = 600,
      triggers = ["on_push", "on_pull_request", "scheduled_6h"],
    },
    {
      id = "rats-master",
      path = "workflows/rats-master.ncl",
      lane = "master",
      verdict_env = "RATS_MASTER_VERDICT",
      timeout_secs = 3600,
      triggers = ["on_push", "manual"],
    },
  ],
  required_non_claims = [
    "a declarative verification profile defines allowed checks and bounds; it does not prove that checks executed on any commit",
    "passing workspace checks do not prove semantic completeness, browser visual parity, or release eligibility",
    "declared protected paths are checked by the trusted controller and never authorize worker self-approval",
    "zero-Nix devshell configuration proves local Nix-free resolution only when corroborated by a fresh ratchet receipt",
  ],
}) | ProfileFields | ProfileInvariants
