# PRD

## Background

MCP `execute_code` is invoked by the model. Its schema advertises `sandbox_level` 1 as "no sandbox". `SandboxLevel::from_env_or_cli` lets that argument replace the process policy. The default policy is level 3.

A scanner-clean payload such as `pathlib.Path("/etc/passwd").read_text()` does not match the `open(` rule. At level 1 the runner precheck has nothing to block, stdin is not a TTY, and the code runs outside bubblewrap. The same call at level 3 stays inside the sandbox.

## Objective

MCP `execute_code` must not run below `SKILLLITE_SANDBOX_LEVEL` (default 3).

## Functional Requirements

- FR-1: The effective level is the stricter of the process policy and the tool request.
- FR-2: Omitting the argument uses the process policy unchanged.
- FR-3: CLI `--sandbox-level` and the Python SDK keep their current caller-selected level.

## Non-Functional Requirements

- Security: do not silently relax filesystem or process isolation for model-supplied arguments.
- Performance: no extra process or scan on the clamp path.
- Compatibility: a request that is already at or above the policy behaves as before.

## Constraints

- Technical: do not treat the MCP argument as a CLI override inside `from_env_or_cli`.
- Timeline: one minimal change.

## Success Metrics

- Metric: level-1 request under the default policy.
- Baseline: effective level is 1 and the runner takes the unsandboxed path.
- Target: effective level is 3.

## Rollout

- Rollout plan: ship with the MCP tool description and EN/ZH docs.
- Rollback plan: revert the clamp and the docs sentence.
