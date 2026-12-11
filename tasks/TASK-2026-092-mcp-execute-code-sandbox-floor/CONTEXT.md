# Technical Context

## Current State

- Relevant crates/files: `skilllite/src/mcp/scan.rs`, `skilllite/src/mcp/tools.rs`, `crates/skilllite-sandbox/src/runner.rs` (`SandboxLevel::from_env_or_cli`).
- Current behavior: `handle_execute_code` passed the tool integer to `from_env_or_cli`. A `Some(1)` returns `Level1` before the env policy is read. The level-3 confirmation block is then skipped, and `run_in_sandbox_with_limits_and_level` calls `execute_simple_without_sandbox`.

## Architecture Fit

- Layer boundaries involved: the `skilllite` binary MCP module calls `skilllite-sandbox`. No new crate dependency.
- Interfaces to preserve: `execute_code` still accepts `sandbox_level` 1, 2, or 3. Invalid values still error. `run_skill` is unchanged.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: a model request below the process floor is raised. Operators set `SKILLLITE_SANDBOX_LEVEL` to choose a lower floor. `SKILLLITE_NO_SANDBOX=1` remains an operator switch checked by the platform runner.

## Design Decisions

- Decision: clamp in the MCP handler. Leave `from_env_or_cli` as the CLI/SDK override.
  - Rationale: the CLI flag is the operator. The MCP argument is the model.
  - Alternatives considered: delete `sandbox_level` from the tool schema.
  - Why rejected: existing clients send the field. Clamping keeps the field and removes the bypass.

## Open Questions

- [x] Should level 2 also be raised when the policy is 3? Yes. Level 2 skips the MCP confirmation gate, which is a weaker policy than the default.
- [x] Should stdio RPC change? No. The Python SDK caller is the operator.
