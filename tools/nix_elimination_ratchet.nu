#!/usr/bin/env nu
# Monotonic Zero-Nix Verification Ratchet for brittonr/rats.
#
# Verifies with ZERO Nix CLI invocations (`nix_invocations == 0`) that:
#   1. Repository `.nix` file count stays at or below the zero-headroom ceiling (4).
#   2. `mantle.devshell.ncl` typechecks and evaluates cleanly (`mantle.devshell.v1`, `nix_invocations_allowed == 0`).
#   3. `lib/repo_manifest.ncl` + `mantle.ncl` typecheck and evaluate cleanly (`mantle.repo.v1`, all checks zero-Nix).
#   4. `nu tools/mantle_shell.nu --check --json` passes with `ok == true`, `nix_invocations == 0`, wall time < 1000ms.
#   5. Key shell entrypoints and `.envrc` default to Mantle with legacy `nix develop` strictly gated on `RATS_USE_NIX`.
#   6. `tools/*.nu` scripts contain zero `nix develop` / `nix build` / `nix-store` invocations.
#
# Usage:
#   nu tools/nix_elimination_ratchet.nu [repo_root] [--json]

const MAX_NIX_FILES = 4
const MAX_NU_NIX_INVOCATIONS = 0
const MAX_DEVSHELL_WALL_MS = 1000
const NIX_INVOCATIONS = 0

const KEY_ENTRYPOINTS = [
    "tools/check-workspace.sh"
    "tools/pre-commit-octet.sh"
    "tools/check-browser-delivery-evidence.sh"
    "tools/check-relax-evaluation.sh"
]

def resolve-repo-root [repo_root: string]: nothing -> string {
    let expanded = ($repo_root | path expand)
    if ($expanded | path join "mantle.devshell.ncl" | path exists) {
        return $expanded
    }
    let script_repo = ($env.CURRENT_FILE | path dirname | path dirname)
    if ($script_repo | path join "mantle.devshell.ncl" | path exists) {
        return $script_repo
    }
    $expanded
}

def main [
    repo_root: string = "."
    --json
] {
    let t0 = (date now)
    let root = (resolve-repo-root $repo_root)
    let repo_manifest_lib = ($root | path join "lib" "repo_manifest.ncl")
    let devshell_ncl = ($root | path join "mantle.devshell.ncl")
    let mantle_ncl = ($root | path join "mantle.ncl")
    let envrc_path = ($root | path join ".envrc")
    let mantle_shell_nu = ($root | path join "tools" "mantle_shell.nu")
    let self_file = ($root | path join "tools" "nix_elimination_ratchet.nu")

    mut checks = []
    mut all_passed = true

    # 1. Monotonic `.nix` file count ceiling (zero headroom: <= 4).
    let nix_files = (
        glob ($root | path join "**/*.nix") --exclude ["**/.git/**", "**/target/**"]
        | each {|f| $f | path relative-to $root }
        | sort
    )
    let nix_count = ($nix_files | length)
    let c1_ok = ($nix_count <= $MAX_NIX_FILES)
    if not $c1_ok { $all_passed = false }
    $checks = ($checks | append {
        id: "nix_file_count",
        passed: $c1_ok,
        actual: $nix_count,
        ceiling: $MAX_NIX_FILES,
        files: $nix_files,
        detail: $"repo .nix file count: ($nix_count) <= ($MAX_NIX_FILES)",
    })

    # 2. `nu tools/mantle_shell.nu --check --json` passes with nix_invocations == 0 and wall time < 1000ms.
    let shell_t0 = (date now)
    let shell_res = if ($mantle_shell_nu | path exists) {
        ^nu $mantle_shell_nu --repo-root $root --check --json | complete
    } else {
        { exit_code: 1, stdout: "", stderr: $"missing ($mantle_shell_nu)" }
    }
    let shell_t1 = (date now)
    let shell_wall_ms = ((($shell_t1 - $shell_t0) / 1ms) | math round --precision 3)

    let shell_parsed = if $shell_res.exit_code == 0 {
        try { $shell_res.stdout | from json } catch { { ok: false, nix_invocations: -1, elapsed_ms: -1.0, config_source: "parse_error", cache_hit: false } }
    } else {
        { ok: false, nix_invocations: -1, elapsed_ms: -1.0, config_source: "exec_error", cache_hit: false }
    }

    let shell_ok = ($shell_parsed.ok? | default false)
    let shell_nix_invoc = ($shell_parsed.nix_invocations? | default (-1))
    let shell_internal_ms = ($shell_parsed.elapsed_ms? | default (-1.0))
    let shell_config_src = ($shell_parsed.config_source? | default "unknown")
    let shell_cache_hit = ($shell_parsed.cache_hit? | default false)
    let config_src_ok = ($shell_config_src in ["nickel_export" "mantle_eval"])
    let c2_ok = (
        ($shell_res.exit_code == 0)
        and $shell_ok
        and ($shell_nix_invoc == 0)
        and $config_src_ok
        and ($shell_wall_ms < $MAX_DEVSHELL_WALL_MS)
    )
    if not $c2_ok { $all_passed = false }

    let nickel_bin = ($shell_parsed.required_tools?.nickel?.path? | default "" | str trim)
    let mantle_bin = ($shell_parsed.optional_tools?.mantle?.path? | default "" | str trim)

    # 3. `mantle.devshell.ncl` typechecks via `nickel typecheck` and evaluates via `mantle eval`.
    let dev_t0 = (date now)
    let dev_tc = if ($devshell_ncl | path exists) and (not ($nickel_bin | is-empty)) and ($nickel_bin | path exists) {
        ^$nickel_bin typecheck $devshell_ncl | complete
    } else {
        { exit_code: 1, stdout: "", stderr: "missing mantle.devshell.ncl or unresolved nickel binary" }
    }
    let dev_eval = if ($devshell_ncl | path exists) and (not ($mantle_bin | is-empty)) and ($mantle_bin | path exists) {
        ^$mantle_bin eval $devshell_ncl | complete
    } else if ($devshell_ncl | path exists) and (not ($nickel_bin | is-empty)) and ($nickel_bin | path exists) {
        ^$nickel_bin export --format json $devshell_ncl | complete
    } else {
        { exit_code: 1, stdout: "", stderr: "missing mantle/nickel binary to evaluate mantle.devshell.ncl" }
    }
    let dev_t1 = (date now)
    let dev_ms = ((($dev_t1 - $dev_t0) / 1ms) | math round --precision 3)
    let dev_parsed = if $dev_eval.exit_code == 0 {
        try { $dev_eval.stdout | from json } catch { {} }
    } else {
        {}
    }
    let c3_ok = (
        ($dev_tc.exit_code == 0)
        and ($dev_eval.exit_code == 0)
        and (($dev_parsed.schema? | default "") == "mantle.devshell.v1")
        and (($dev_parsed.nix_invocations_allowed? | default (-1)) == 0)
    )
    if not $c3_ok { $all_passed = false }
    $checks = ($checks | append {
        id: "mantle_devshell_eval",
        passed: $c3_ok,
        nickel_bin: $nickel_bin,
        mantle_bin: $mantle_bin,
        schema: ($dev_parsed.schema? | default ""),
        nix_invocations: 0,
        elapsed_ms: $dev_ms,
        stderr: ([$dev_tc.stderr $dev_eval.stderr] | where {|s| not ($s | str trim | is-empty) } | str join " | "),
        detail: $"mantle.devshell.ncl typecheck+eval: ok=($c3_ok) \(($dev_ms)ms, nix_invocations=0\)",
    })

    # 4. `lib/repo_manifest.ncl` + `mantle.ncl` typecheck and evaluate cleanly via `mantle eval`.
    let man_t0 = (date now)
    let man_files_exist = (($repo_manifest_lib | path exists) and ($devshell_ncl | path exists) and ($mantle_ncl | path exists))
    let man_tc = if $man_files_exist and (not ($nickel_bin | is-empty)) and ($nickel_bin | path exists) {
        ^$nickel_bin typecheck $repo_manifest_lib $devshell_ncl $mantle_ncl | complete
    } else {
        { exit_code: 1, stdout: "", stderr: "missing manifest .ncl files or unresolved nickel binary" }
    }
    let man_eval = if $man_files_exist and (not ($mantle_bin | is-empty)) and ($mantle_bin | path exists) {
        ^$mantle_bin eval $mantle_ncl | complete
    } else if $man_files_exist and (not ($nickel_bin | is-empty)) and ($nickel_bin | path exists) {
        ^$nickel_bin export --format json $mantle_ncl | complete
    } else {
        { exit_code: 1, stdout: "", stderr: "missing mantle/nickel binary to evaluate mantle.ncl" }
    }
    let man_t1 = (date now)
    let man_ms = ((($man_t1 - $man_t0) / 1ms) | math round --precision 3)
    let man_parsed = if $man_eval.exit_code == 0 {
        try { $man_eval.stdout | from json } catch { {} }
    } else {
        {}
    }
    let all_checks_zero_nix = if ($man_parsed.checks? | default {} | is-empty) {
        false
    } else {
        ($man_parsed.checks | transpose name cfg | all {|c| ($c.cfg.nix_invocations_cap? | default (-1)) == 0 })
    }
    let c4_ok = (
        ($man_tc.exit_code == 0)
        and ($man_eval.exit_code == 0)
        and (($man_parsed.schema? | default "") == "mantle.repo.v1")
        and (($man_parsed.repo?.org? | default "") == "brittonr")
        and (($man_parsed.repo?.name? | default "") == "rats")
        and $all_checks_zero_nix
    )
    if not $c4_ok { $all_passed = false }
    $checks = ($checks | append {
        id: "mantle_manifest_eval",
        passed: $c4_ok,
        schema: ($man_parsed.schema? | default ""),
        packages_count: ($man_parsed.packages? | default {} | columns | length),
        checks_count: ($man_parsed.checks? | default {} | columns | length),
        workflows_count: ($man_parsed.workflows? | default [] | length),
        all_checks_zero_nix: $all_checks_zero_nix,
        nix_invocations: 0,
        elapsed_ms: $man_ms,
        stderr: ([$man_tc.stderr $man_eval.stderr] | where {|s| not ($s | str trim | is-empty) } | str join " | "),
        detail: $"mantle.ncl typecheck+eval: ok=($c4_ok) schema=($man_parsed.schema? | default '') \(($man_ms)ms, nix_invocations=0\)",
    })

    $checks = ($checks | append {
        id: "mantle_shell_check",
        passed: $c2_ok,
        ok: $shell_ok,
        nix_invocations: $shell_nix_invoc,
        wall_ms: $shell_wall_ms,
        internal_elapsed_ms: $shell_internal_ms,
        max_wall_ms: $MAX_DEVSHELL_WALL_MS,
        config_source: $shell_config_src,
        cache_hit: $shell_cache_hit,
        detail: $"mantle_shell.nu --check --json: ok=($shell_ok) nix_invocations=($shell_nix_invoc) wall=($shell_wall_ms)ms < ($MAX_DEVSHELL_WALL_MS)ms \(internal=($shell_internal_ms)ms, config=($shell_config_src)\)",
    })

    # 5. Key shell entrypoints and `.envrc` default to Mantle (zero Nix unless RATS_USE_NIX=1).
    mut entrypoint_issues = []
    for rel in $KEY_ENTRYPOINTS {
        let f = ($root | path join $rel)
        if not ($f | path exists) {
            $entrypoint_issues = ($entrypoint_issues | append $"missing entrypoint: ($rel)")
            continue
        }
        let body = (open --raw $f)
        if not ($body | str contains "tools/mantle_shell.nu") {
            $entrypoint_issues = ($entrypoint_issues | append $"($rel) does not default to tools/mantle_shell.nu")
        }
        if not ($body | str contains "RATS_USE_NIX") {
            $entrypoint_issues = ($entrypoint_issues | append $"($rel) does not gate Nix fallback on RATS_USE_NIX")
        }
    }
    if not ($envrc_path | path exists) {
        $entrypoint_issues = ($entrypoint_issues | append "missing .envrc")
    } else {
        let envrc_body = (open --raw $envrc_path)
        if not ($envrc_body | str contains "mantle-dual-envrc-v1") {
            $entrypoint_issues = ($entrypoint_issues | append ".envrc missing mantle-dual-envrc-v1 marker")
        }
        if not ($envrc_body | str contains "mantle direnv") {
            $entrypoint_issues = ($entrypoint_issues | append ".envrc missing mantle direnv activation")
        }
    }
    let c5_ok = ($entrypoint_issues | is-empty)
    if not $c5_ok { $all_passed = false }
    $checks = ($checks | append {
        id: "entrypoint_scripts_mantle_default",
        passed: $c5_ok,
        entrypoints_checked: ($KEY_ENTRYPOINTS | length),
        issues: $entrypoint_issues,
        detail: $"key entrypoints + .envrc default to Mantle zero-Nix: ok=($c5_ok) \(issues=($entrypoint_issues | length)\)",
    })

    # 6. Zero `nix develop` / `nix build` / `nix-store` invocations in `tools/**/*.nu`.
    let nu_files = (
        glob ($root | path join "tools/**/*.nu")
        | where {|f| ($f | path expand) != ($self_file | path expand) }
        | sort
    )
    mut nu_offending = []
    for f in $nu_files {
        let rel = ($f | path relative-to $root)
        let lines = (open --raw $f | lines | enumerate)
        for row in $lines {
            let trimmed = ($row.item | str trim)
            if ($trimmed | is-empty) or ($trimmed | str starts-with "#") {
                continue
            }
            if ($trimmed =~ '(?i)(^|[^a-zA-Z0-9_-])(\^?nix\s+(develop|build)|\^?nix-store)(\s|$|")') {
                $nu_offending = ($nu_offending | append $"($rel):($row.index + 1): ($trimmed)")
            }
        }
    }
    let nu_invoc_count = ($nu_offending | length)
    let c6_ok = ($nu_invoc_count <= $MAX_NU_NIX_INVOCATIONS)
    if not $c6_ok { $all_passed = false }
    $checks = ($checks | append {
        id: "nu_scripts_zero_nix",
        passed: $c6_ok,
        actual: $nu_invoc_count,
        ceiling: $MAX_NU_NIX_INVOCATIONS,
        files_scanned: ($nu_files | length),
        offending_sites: $nu_offending,
        detail: $"nix develop / nix build / nix-store invocations in tools/*.nu: ($nu_invoc_count) == ($MAX_NU_NIX_INVOCATIONS)",
    })

    let t1 = (date now)
    let total_ms = ((($t1 - $t0) / 1ms) | math round --precision 3)
    let checks_total = ($checks | length)
    let checks_passed = ($checks | where passed | length)

    let report = {
        schema: "mantle.nix-elimination-ratchet.v1",
        repo: "brittonr/rats",
        verdict: (if $all_passed { "PASS" } else { "FAIL" }),
        ok: $all_passed,
        nix_invocations: $NIX_INVOCATIONS,
        total_nix_invocations: $NIX_INVOCATIONS,
        checks_passed: $checks_passed,
        checks_total: $checks_total,
        elapsed_ms: $total_ms,
        ceilings: {
            max_nix_files: $MAX_NIX_FILES,
            max_nu_nix_invocations: $MAX_NU_NIX_INVOCATIONS,
            max_devshell_wall_ms: $MAX_DEVSHELL_WALL_MS,
        },
        checks: $checks,
    }

    if $json {
        print ($report | to json --indent 2)
    } else {
        for c in $checks {
            let tag = if $c.passed { "PASS" } else { "FAIL" }
            print $"  [($tag)] ($c.detail)"
        }
        if $all_passed {
            print $"[nix-elimination-ratchet] ALL ($checks_passed)/($checks_total) MONOTONIC RATCHETS PASSED \(($total_ms)ms, nix_invocations=0\)."
        } else {
            print $"[nix-elimination-ratchet] FAILED \(($checks_passed)/($checks_total) passed\)."
        }
    }

    if not $all_passed {
        exit 1
    }
}
