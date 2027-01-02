# Parallel Rats workspace verification DAG.
# Replaces sequential xtask verification with 8 parallel fan-out lanes
# converging at a Merge(All) barrier before the final promotion gate.
#
# Validate with:
#   lattice lint --strict workflows/verify-workspace.ncl
#   lattice plan workflows/verify-workspace.ncl
#   lattice sim workflows/verify-workspace.ncl

let Port = { id | Number, label | String, type_tag | String } in
let Node = {
  id | Number,
  label | String,
  x | Number,
  y | Number,
  input_ports | Array Port,
  output_ports | Array Port,
} in
let Edge = { source | Number, target | Number } in
let EnvVar = { key | String, value | String } in
let SecretEnvVar = {
  name | String,
  provider | String,
  key | String,
  field | Array String,
} in
let ConditionBranch = { label | String, predicate | String } in
let NodeConfig = {
  node_id | Number,
  kind | String,
  command | String,
  cwd | Array String,
  env | Array EnvVar,
  secret_env | Array SecretEnvVar,
  http_method | String,
  url | String,
  headers | Array EnvVar,
  body | Array String,
  file_operation | String,
  file_path | String,
  file_content | Array String,
  overwrite | Bool,
  allowed_roots | Array String,
  timeout_secs | Number,
  pipe_stdin | Bool,
  condition_branches | Array ConditionBranch | default = [],
  merge_policy | String | default = "",
  merge_required_inputs | Array String | default = [],
} in
let Meta = {
  name | String,
  description | String,
  created | String,
  modified | String,
} in
let Workflow = {
  meta | Meta,
  nodes | Array Node,
  edges | Array Edge,
  configs | Array NodeConfig,
} in

let root_shell_node = fun nid node_label px py => {
  id = nid,
  label = node_label,
  x = px,
  y = py,
  input_ports = [],
  output_ports = [
    { id = nid * 100 + 1, label = "stdout", type_tag = "string" },
    { id = nid * 100 + 2, label = "stderr", type_tag = "string" },
    { id = nid * 100 + 3, label = "exit", type_tag = "exitcode" },
  ],
} in

let shell_node = fun nid node_label px py => {
  id = nid,
  label = node_label,
  x = px,
  y = py,
  input_ports = [
    { id = nid * 100, label = "stdin", type_tag = "string" },
  ],
  output_ports = [
    { id = nid * 100 + 1, label = "stdout", type_tag = "string" },
    { id = nid * 100 + 2, label = "stderr", type_tag = "string" },
    { id = nid * 100 + 3, label = "exit", type_tag = "exitcode" },
  ],
} in

let merge_node = fun nid node_label px py input_labels =>
  let count = std.array.length input_labels in
  {
    id = nid,
    label = node_label,
    x = px,
    y = py,
    input_ports = std.array.generate
      (fun idx => {
        id = nid * 100 + idx,
        label = std.array.at idx input_labels,
        type_tag = "string",
      })
      count,
    output_ports = [
      { id = nid * 100 + count + 1, label = "merged", type_tag = "string" },
    ],
  }
in

let shell_cfg = fun nid timeout cmd => {
  node_id = nid,
  kind = "shell",
  command = cmd,
  cwd = [],
  env = [],
  secret_env = [],
  http_method = "",
  url = "",
  headers = [],
  body = [],
  file_operation = "",
  file_path = "",
  file_content = [],
  overwrite = false,
  allowed_roots = [],
  timeout_secs = timeout,
  pipe_stdin = false,
  condition_branches = [],
  merge_policy = "",
  merge_required_inputs = [],
} in

let merge_all_cfg = fun nid required_inputs => {
  node_id = nid,
  kind = "merge",
  command = "",
  cwd = [],
  env = [],
  secret_env = [],
  http_method = "",
  url = "",
  headers = [],
  body = [],
  file_operation = "",
  file_path = "",
  file_content = [],
  overwrite = false,
  allowed_roots = [],
  timeout_secs = 0,
  pipe_stdin = false,
  condition_branches = [],
  merge_policy = "all",
  merge_required_inputs = required_inputs,
} in

let lane_labels = [
  "ratcore",
  "rats-verify",
  "splat-core",
  "subwayrat-core",
  "meteorite-core",
  "iced-core",
  "performance-short",
  "rats-telemetry",
] in

(
  {
    meta = {
      name = "verify-workspace",
      description = "Parallel Rats workspace verification DAG with 8 independent crate/benchmark lanes converging at a Merge(All) promotion gate",
      created = "2026-07-20T00:00:00Z",
      modified = "2026-07-20T00:00:00Z",
    },
    nodes = [
      root_shell_node 1 "workspace-preflight" 0 36,
      shell_node 2 "ratcore" 32 0,
      shell_node 3 "rats-verify" 32 10,
      shell_node 4 "splat-core" 32 20,
      shell_node 5 "subwayrat-core" 32 30,
      shell_node 6 "meteorite-core" 32 40,
      shell_node 7 "iced-core" 32 50,
      shell_node 8 "performance-short" 32 60,
      shell_node 9 "rats-telemetry" 32 70,
      merge_node 10 "merge-all-lanes" 64 36 lane_labels,
      shell_node 11 "promotion-gate" 96 36,
    ],
    edges = [
      # Wave 0 -> Wave 1 parallel fan-out
      { source = 101, target = 200 },
      { source = 101, target = 300 },
      { source = 101, target = 400 },
      { source = 101, target = 500 },
      { source = 101, target = 600 },
      { source = 101, target = 700 },
      { source = 101, target = 800 },
      { source = 101, target = 900 },
      # Wave 1 -> Wave 2 Merge(All) barrier
      { source = 201, target = 1000 },
      { source = 301, target = 1001 },
      { source = 401, target = 1002 },
      { source = 501, target = 1003 },
      { source = 601, target = 1004 },
      { source = 701, target = 1005 },
      { source = 801, target = 1006 },
      { source = 901, target = 1007 },
      # Wave 2 -> Wave 3 final promotion gate
      { source = 1009, target = 1100 },
    ],
    configs = [
      shell_cfg 1 120 "cargo metadata --no-deps --format-version 1 >/dev/null && printf 'lane=preflight status=ok\n'",
      shell_cfg 2 600 "cargo fmt --check -p ratcore && cargo test -p ratcore && printf 'lane=ratcore status=ok\n'",
      shell_cfg 3 600 "cargo test -p rats-verify --lib && printf 'lane=rats-verify status=ok\n'",
      shell_cfg 4 600 "cargo test -p splat-core && printf 'lane=splat-core status=ok\n'",
      shell_cfg 5 600 "cargo test -p rat-widgets -p rat-editor -p rat-diff -p rat-spreadsheet -p rat-markdown -p rat-fuzzy -p rat-chrome && printf 'lane=subwayrat-core status=ok\n'",
      shell_cfg 6 600 "cargo test -p met-core -p met-widgets -p met-markdown -p met-splat && printf 'lane=meteorite-core status=ok\n'",
      shell_cfg 7 600 "cargo test -p iced-widgets -p iced-splat && printf 'lane=iced-core status=ok\n'",
      shell_cfg 8 900 "cargo xtask check performance-short && printf 'lane=performance-short status=ok\n'",
      shell_cfg 9 300 "cargo test -p rats-telemetry && printf 'lane=rats-telemetry status=ok\n'",
      merge_all_cfg 10 lane_labels,
      shell_cfg 11 60 "printf 'workspace-verification-promotion: ALL 8 LANES PASSED\n'",
    ],
  }
) | Workflow
