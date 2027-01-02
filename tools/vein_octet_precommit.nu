#!/usr/bin/env nu
# Full Octet (full-deny) + Vein pre-commit and CI gate runner for brittonr/rats.
#
# Zero legacy Python pre-commit glue and zero Nix invocations; runs directly
# against the installed `cargo-octet` and `vein` CLIs (using resident daemon
# sockets and Kamacite/quantity receipts when present).

const PURE_CORE_PREFIXES = [
  "ratcore/src/"
]

const WORKSPACE_PREFIXES = [
  "crates/"
  "xtask/src/"
  "subwayrat/crates/"
  "meteorite/crates/"
  "iced/crates/"
  "splat/crates/"
  "mobile/folio/app/src/"
  "mobile/folio/engine/src/"
]

const BLOCKING_SEAM_RULES = [
  "octet.seams.raw_domain_validator"
  "octet.seams.raw_domain_string_field"
  "vein/semantic-drift"
  "vein/rust-nickel-drift"
  "vein/nickel-drift"
]

def require-tool [tool: string] {
  if (which $tool | is-empty) {
    print -e $"vein-octet-gate [FAIL]: required tool '($tool)' not found in PATH"
    exit 1
  }
}

def kamacite-receipt-args []: nothing -> list<string> {
  mut args = []

  let domain_receipt = ($env.VEIN_KAMACITE_RECEIPT? | default "")
  if (($domain_receipt | is-not-empty) and ($domain_receipt | path exists)) {
    $args = ($args | append ["--kamacite-receipt" $domain_receipt])
  }

  let qty_receipt = ($env.VEIN_QUANTITY_RECEIPT? | default "")
  if (($qty_receipt | is-not-empty) and ($qty_receipt | path exists)) {
    $args = ($args | append ["--quantity-receipt" $qty_receipt])
  }

  $args
}

def octet-daemon-args []: nothing -> list<string> {
  let xdg = ($env.XDG_RUNTIME_DIR? | default "")
  let sock = ($env.OCTET_DAEMON_SOCKET? | default (if ($xdg | is-not-empty) { $"($xdg)/octet-guardd.sock" } else { "" }))
  if (($sock | is-not-empty) and ($sock | path exists)) {
    ["--daemon-socket" $sock]
  } else {
    []
  }
}

def list-target-rs-files [prefixes: list<string>, staged: bool]: nothing -> list<string> {
  let raw_files = if $staged {
    let res = (^git -c core.quotePath=false -c diff.renames=false diff --cached --name-only --no-renames --diff-filter=ACMT -- "*.rs" | complete)
    if $res.exit_code != 0 {
      print -e $"vein-octet-gate [FAIL]: git diff --cached failed: ($res.stderr)"
      exit 1
    }
    ($res.stdout | lines | where {|f| not ($f | str trim | is-empty) })
  } else {
    ($prefixes | each {|p| glob $"($p)**/*.rs" } | flatten | each {|f| $f | path relative-to (pwd) } | sort)
  }

  $raw_files | where {|rel|
    ($rel | str ends-with ".rs") and ($prefixes | any {|prefix| $rel | str starts-with $prefix })
  }
}

# Run Tier-0 full-deny `cargo-octet guard --fail-on-findings` over staged pure-core or workspace Rust files.
def "main octet-guard" [
  --mode: string = "pure-core" # pure-core | workspace
  --staged                     # Read exact staged blobs from the Git index
] {
  require-tool "cargo-octet"

  let is_pure = ($mode == "pure-core")
  let prefixes = if $is_pure {
    $PURE_CORE_PREFIXES
  } else if ($mode == "workspace") {
    $WORKSPACE_PREFIXES
  } else {
    print -e $"vein-octet-gate [FAIL]: unknown --mode '($mode)' (expected pure-core or workspace)"
    exit 1
  }

  let files = (list-target-rs-files $prefixes $staged)
  if ($files | is-empty) {
    print $"octet-guard[($mode)]: PASS \(0 files in scope\)"
    return
  }

  let receipt_args = (kamacite-receipt-args)
  let daemon_args = (octet-daemon-args)
  let pure_args = if $is_pure { ["--pure-core"] } else { [] }

  mut failed = false
  for rel in $files {
    let res = if $staged {
      let blob = (^git show $":($rel)" | complete)
      if $blob.exit_code != 0 {
        print -e $"octet-guard[($mode)] [FAIL]: unable to read staged blob ($rel): ($blob.stderr)"
        $failed = true
        continue
      }
      ($blob.stdout | ^cargo-octet guard $rel --stdin ...$pure_args ...$receipt_args ...$daemon_args --fail-on-findings | complete)
    } else {
      (^cargo-octet guard $rel ...$pure_args ...$receipt_args ...$daemon_args --fail-on-findings | complete)
    }

    if ($res.stdout | str trim | is-not-empty) {
      print -n $res.stdout
    }
    if ($res.stderr | str trim | is-not-empty) {
      print -e -n $res.stderr
    }
    if $res.exit_code != 0 {
      $failed = true
    }
  }

  if $failed {
    print -e $"octet-guard[($mode)] [FAIL]: one or more staged files reported Octet findings under full deny"
    exit 1
  }
  print $"octet-guard[($mode)]: PASS \(($files | length) file\(s\) checked, 0 findings\)"
}

# Run full workspace Octet Dylint full-deny gate via zero-Nix Mantle (`tools/pre-commit-octet.sh`).
def "main octet-full-deny" [] {
  require-tool "cargo-octet"
  let res = (^bash tools/pre-commit-octet.sh | complete)
  if ($res.stdout | str trim | is-not-empty) {
    print -n $res.stdout
  }
  if ($res.stderr | str trim | is-not-empty) {
    print -e -n $res.stderr
  }
  if $res.exit_code != 0 {
    print -e $"octet-full-deny [FAIL]: tools/pre-commit-octet.sh exited ($res.exit_code)"
    exit 1
  }
}

# Run `cargo-octet seams` (Vein + Octet seam/drift/domain-boundary scan).
def "main octet-seams" [
  --staged # Scope seam scan to diff against HEAD when HEAD exists
] {
  require-tool "cargo-octet"

  let domain_receipt = ($env.VEIN_KAMACITE_RECEIPT? | default "")
  mut extra = []
  if (($domain_receipt | is-not-empty) and ($domain_receipt | path exists)) {
    $extra = ($extra | append ["--kamacite-receipt" $domain_receipt "--ban-raw-domain-validators" "--ban-raw-domain-strings"])
  }

  if $staged {
    let head_ok = ((^git rev-parse --verify HEAD | complete).exit_code == 0)
    if $head_ok {
      $extra = ($extra | append ["--diff-base" "HEAD" "--changed-only"])
    }
  }

  let extra_args = $extra
  let res = (
    ^cargo-octet seams .
      --include-same-repo
      --algo-equiv
      --semantic-drift
      --rust-nickel-drift
      --nickel-drift
      ...$extra_args
      --output-format json
    | complete
  )

  if $res.exit_code != 0 {
    print -e $"octet-seams [FAIL]: cargo-octet seams exited ($res.exit_code): ($res.stderr)"
    exit 1
  }

  let parsed = ($res.stdout | from json)
  let diags = ($parsed.diagnostics? | default [])
  let blocking = ($diags | where {|d| ($d.rule_id? | default "") in $BLOCKING_SEAM_RULES })

  if ($blocking | is-not-empty) {
    print -e $"octet-seams [FAIL]: ($blocking | length) blocking seam/drift/domain-boundary diagnostic\(s\):"
    for d in $blocking {
      let path = ($d.path? | default "<unknown>")
      let line = ($d.start_line? | default 0)
      let rule = ($d.rule_id? | default "unknown")
      let msg = ($d.message? | default "")
      print -e $"  [($rule)] ($path):($line) — ($msg)"
    }
    exit 1
  }

  let total = ($diags | length)
  print $"octet-seams: PASS \(0 blocking drift/domain-boundary findings; ($total) advisory structural seam note\(s\)\)"
}

# Run V4 `vein pre-commit` staged-file guard (weaker drift, pure-core effect leaks, fleet duplicates, Mneme guards).
def "main vein-precommit" [] {
  require-tool "vein"
  let res = (
    ^vein pre-commit
      --repo .
      --pure-scope ratcore/src
      --json
    | complete
  )
  if ($res.stdout | str trim | is-not-empty) {
    print -n $res.stdout
  }
  if ($res.stderr | str trim | is-not-empty) {
    print -e -n $res.stderr
  }
  if $res.exit_code != 0 {
    print -e $"vein-precommit [FAIL]: vein pre-commit exited ($res.exit_code)"
    exit 1
  }
}

# Run Vein fail-closed semantic, Nickel-contract, and Rust<->Nickel drift regression gates.
def "main vein-drift" [] {
  require-tool "vein"
  let checks = [
    { name: "semantic-drift", args: ["--include-same-repo", "--find-semantic-drift", "--fail-on-weaker-drift"] }
    { name: "nickel-drift", args: ["--include-same-repo", "--find-nickel-drift", "--fail-on-weaker-drift"] }
    { name: "rust-nickel-drift", args: ["--include-same-repo", "--check-rust-nickel-drift", "--fail-on-weaker-rust-nickel-drift"] }
  ]

  for chk in $checks {
    let res = (^vein . ...$chk.args | complete)
    if ($res.stdout | str trim | is-not-empty) {
      print -n $res.stdout
    }
    if ($res.stderr | str trim | is-not-empty) {
      print -e -n $res.stderr
    }
    if $res.exit_code != 0 {
      print -e $"vein-drift[($chk.name)] [FAIL]: vein exited ($res.exit_code)"
      exit 1
    }
  }
  print "vein-drift: PASS (semantic-drift=0, nickel-drift=0, rust-nickel-drift=0)"
}

def "main all" [] {
  main octet-guard --mode pure-core --staged
  main octet-guard --mode workspace --staged
  main octet-full-deny
  main octet-seams --staged
  main vein-precommit
  main vein-drift
}

def main [] {
  print "Usage: nu tools/vein_octet_precommit.nu <octet-guard|octet-full-deny|octet-seams|vein-precommit|vein-drift|all>"
  exit 1
}
