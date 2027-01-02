# Shared Lattice workflow Nickel contracts and builders for Rats workflows.
#
# Imported by `workflows/*.ncl` to eliminate duplicate contract definitions and
# node/port/config boilerplate while preserving strictly typed Lattice DAGs.
#
# Validate with:
#   nickel typecheck workflows/shared_contracts.ncl
{
  Port = { id | Number, label | String, type_tag | String },
  Node = {
    id | Number,
    label | String,
    x | Number,
    y | Number,
    input_ports | Array Port,
    output_ports | Array Port,
  },
  Edge = { source | Number, target | Number },
  EnvVar = { key | String, value | String },
  SecretEnvVar = {
    name | String,
    provider | String,
    key | String,
    field | Array String,
    value | optional | Dyn,
  },
  ConditionBranch = { label | String, predicate | String },
  SubworkflowInputMapping = { parent_input | String, child_input | String },
  SubworkflowOutputMapping = { child_output | String, parent_output | String },
  ApprovalAuthority = {
    profile | String,
    local_actors | Array String,
    accepted_abilities | Array String,
    prohibit_self_approval | Bool,
    delegated_policy_reference | Dyn,
  },
  ApprovalExpiry = {
    decision_ttl_millis | Number,
    resume_ttl_millis | Number,
    approval_must_be_fresh_at_resume | Bool,
    clock_source | String,
  },
  ApprovalReason = { required | Bool, identity_bound | Bool, max_bytes | Number },
  ApprovalResumeValue = { name | String, type_tag | String },
  ApprovalResume = {
    values | Array ApprovalResumeValue,
    credential_bindings | Array String,
  },
  ApprovalTerminal = { on_rejection | String, on_expiry | String },
  ApprovalNodeConfig = {
    gate_id | String,
    safe_summary | String,
    selected_input_ports | Array String,
    required_artifacts | Array String,
    authority | ApprovalAuthority,
    expiry | ApprovalExpiry,
    reason | ApprovalReason,
    resume | ApprovalResume,
    terminal | ApprovalTerminal,
    required_non_claims | Array String,
  },
  NodeConfig = {
    node_id | Number,
    kind | String,
    runtime_kind | String,
    runtime_key | String,
    effect_policy | String,
    cache_policy | String,
    retry_policy | String,
    artifact_policy | String,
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
    image_path | String,
    image_allowed_roots | Array String,
    image_max_bytes | Number,
    agent_target | String,
    agent_prompt | String,
    agent_prompt_file | Array String,
    agent_output_mode | String,
    agent_model_hint | Array String,
    agent_tool_policy | String,
    agent_context_refs | Array String,
    agent_cwd | Array String,
    agent_session | Array String,
    condition_branches | Array ConditionBranch | default = [],
    merge_policy | String | default = "",
    merge_required_inputs | Array String | default = [],
    subworkflow_name | String | default = "",
    subworkflow_input_mappings | Array SubworkflowInputMapping | default = [],
    subworkflow_output_mappings | Array SubworkflowOutputMapping | default = [],
    approval | Array ApprovalNodeConfig | default = [],
    timeout_secs | Number,
    pipe_stdin | Bool,
  },
  TriggerInputBinding = {
    input_label | String,
    source_kind | String,
    source_name | String,
    type_tag | String,
    required | Bool,
  },
  Trigger = {
    id | String,
    workflow_name | String,
    enabled | Bool,
    kind | String,
    webhook_method | String,
    webhook_path | String,
    webhook_content_types | Array String,
    auth_kind | String,
    auth_provider | String,
    auth_key | String,
    auth_field | Array String,
    auth_header | String,
    schedule_interval_secs | Number,
    schedule_next_run_epoch_ms | Number,
    schedule_missed_run_policy | String,
    input_bindings | Array TriggerInputBinding,
    overlap_policy | String,
    idempotency_policy | String,
    idempotency_json_pointer | String,
  },
  Meta = {
    name | String,
    description | String,
    created | String,
    modified | String,
  },
  Workflow = {
    meta | Meta,
    nodes | Array Node,
    edges | Array Edge,
    configs | Array NodeConfig,
    triggers | Array Trigger,
  },

  # Deterministic port ID helpers (unique per node_id >= 1, up to 49 merge inputs).
  port_in = fun nid => nid * 100,
  port_out = fun nid => nid * 100 + 1,
  port_merge_in = fun nid idx => nid * 100 + idx,
  port_merge_out = fun nid => nid * 100 + 50,
  port_pass = fun nid => nid * 100 + 1,
  port_fail = fun nid => nid * 100 + 2,

  # Node & port builders.
  root_shell_node = fun nid node_label px py => {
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
  },

  shell_node = fun nid node_label px py => {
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
  },

  merge_node = fun nid node_label px py input_labels =>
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
        { id = nid * 100 + 50, label = "merged", type_tag = "string" },
      ],
    },

  condition_node = fun nid node_label px py branch_labels =>
    let count = std.array.length branch_labels in
    {
      id = nid,
      label = node_label,
      x = px,
      y = py,
      input_ports = [
        { id = nid * 100, label = "value", type_tag = "string" },
      ],
      output_ports = std.array.generate
        (fun idx => {
          id = nid * 100 + 1 + idx,
          label = std.array.at idx branch_labels,
          type_tag = "string",
        })
        count,
    },

  verdict_condition_node = fun nid node_label px py =>
    {
      id = nid,
      label = node_label,
      x = px,
      y = py,
      input_ports = [
        { id = nid * 100, label = "value", type_tag = "string" },
      ],
      output_ports = [
        { id = nid * 100 + 1, label = "pass", type_tag = "string" },
        { id = nid * 100 + 2, label = "fail", type_tag = "string" },
      ],
    },

  subworkflow_node = fun nid node_label px py => {
    id = nid,
    label = node_label,
    x = px,
    y = py,
    input_ports = [
      { id = nid * 100, label = "input", type_tag = "string" },
    ],
    output_ports = [
      { id = nid * 100 + 1, label = "result", type_tag = "string" },
    ],
  },

  # NodeConfig defaults and builders.
  base_node_config = {
    effect_policy | default = "",
    cache_policy | default = "",
    retry_policy | default = "",
    artifact_policy | default = "",
    command | default = "",
    cwd | default = [],
    env | default = [],
    secret_env | default = [],
    http_method | default = "",
    url | default = "",
    headers | default = [],
    body | default = [],
    file_operation | default = "",
    file_path | default = "",
    file_content | default = [],
    overwrite | default = false,
    allowed_roots | default = [],
    image_path | default = "",
    image_allowed_roots | default = [],
    image_max_bytes | default = 0,
    agent_target | default = "",
    agent_prompt | default = "",
    agent_prompt_file | default = [],
    agent_output_mode | default = "",
    agent_model_hint | default = [],
    agent_tool_policy | default = "",
    agent_context_refs | default = [],
    agent_cwd | default = [],
    agent_session | default = [],
    condition_branches | default = [],
    merge_policy | default = "",
    merge_required_inputs | default = [],
    subworkflow_name | default = "",
    subworkflow_input_mappings | default = [],
    subworkflow_output_mappings | default = [],
    approval | default = [],
    timeout_secs | default = 0,
    pipe_stdin | default = false,
  },

  make_shell = fun id cmd timeout pipe =>
    base_node_config
    & {
      node_id = id,
      kind = "shell",
      runtime_kind = "shell",
      runtime_key = "default",
      command = cmd,
      timeout_secs = timeout,
      pipe_stdin = pipe,
    },

  make_shell_no_pipe = fun id cmd timeout =>
    make_shell id cmd timeout false,

  make_shell_in_dir = fun id dir cmd timeout pipe =>
    make_shell id cmd timeout pipe
    & { cwd = [dir] },

  make_shell_in_dir_no_pipe = fun id dir cmd timeout =>
    make_shell_in_dir id dir cmd timeout false,

  make_merge_with_policy = fun id policy req_inputs =>
    base_node_config
    & {
      node_id = id,
      kind = "merge",
      runtime_kind = "merge",
      runtime_key = "default",
      merge_policy = policy,
      merge_required_inputs = req_inputs,
    },

  make_merge = fun id req_inputs =>
    make_merge_with_policy id "all" req_inputs,

  make_condition = fun id branches =>
    base_node_config
    & {
      node_id = id,
      kind = "condition",
      runtime_kind = "condition",
      runtime_key = "default",
      condition_branches = branches,
    },

  make_verdict_condition = fun id verdict_key =>
    make_condition id [
      { label = "pass", predicate = "contains:%{verdict_key}=PASS" },
      { label = "fail", predicate = "contains:%{verdict_key}=FAIL" },
    ],

  make_subworkflow_with_output = fun id name child_out =>
    base_node_config
    & {
      node_id = id,
      kind = "subworkflow",
      runtime_kind = "subworkflow",
      runtime_key = "default",
      subworkflow_name = name,
      subworkflow_input_mappings = [
        { parent_input = "input", child_input = "stdin" },
      ],
      subworkflow_output_mappings = [
        { child_output = child_out, parent_output = "result" },
      ],
    },

  make_subworkflow = fun id name =>
    make_subworkflow_with_output id name "stdout",

  make_subworkflow_verdict = fun id name =>
    make_subworkflow_with_output id name "pass",

  make_schedule_trigger = fun trigger_id wf_name interval_secs is_enabled => {
    id = trigger_id,
    workflow_name = wf_name,
    enabled = is_enabled,
    kind = "schedule",
    webhook_method = "",
    webhook_path = "",
    webhook_content_types = [],
    auth_kind = "none",
    auth_provider = "",
    auth_key = "",
    auth_field = [],
    auth_header = "",
    schedule_interval_secs = interval_secs,
    schedule_next_run_epoch_ms = 0,
    schedule_missed_run_policy = "skip",
    input_bindings = [],
    overlap_policy = "forbid",
    idempotency_policy = "none",
    idempotency_json_pointer = "",
  },
}
