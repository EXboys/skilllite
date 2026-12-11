# TASK Card

## Metadata

- Task ID: TASK-2026-092
- Title: Stop MCP execute_code from weakening the sandbox
- Status: `done`
- Priority: `P0`
- Owner: agent
- Contributors:
- Created: 2026-12-11
- Target milestone:

## Problem

`skilllite mcp` exposes `execute_code` to the model. The tool argument `sandbox_level` is passed to `SandboxLevel::from_env_or_cli`, which treats a CLI/tool value as higher priority than `SKILLLITE_SANDBOX_LEVEL`. With the default policy of 3, a tool call can pass `sandbox_level: 1` and run scanner-clean code on the host with no isolation.

## Scope

- In scope: clamp the MCP `execute_code` sandbox level so a request cannot go below the process policy. Document the floor in EN and ZH.
- Out of scope: CLI `--sandbox-level`, the Python SDK, and stdio RPC. Those callers are the operator, not the model. `SKILLLITE_NO_SANDBOX=1` stays an operator opt-in.

## Acceptance Criteria

- [x] A request for level 1 or 2 is raised to level 3 when the process policy is 3.
- [x] A request may still select a stricter level than the process policy.
- [x] Omitting `sandbox_level` keeps the process policy, including level 1 when that is the policy.
- [x] EN and ZH docs state the MCP floor.

## Risks

- Risk: clients that passed `sandbox_level: 2` to skip the MCP confirmation step now follow the process policy.
  - Impact: safe code still runs; high-severity code follows the level-3 confirmation path when the policy is 3.
  - Mitigation: operators who want level 1 or 2 set `SKILLLITE_SANDBOX_LEVEL`. CLI and the Python SDK are unchanged.

## Validation Plan

- Required tests: unit tests for the clamp, plus `cargo test -p skilllite --bin skilllite execute_code_request`.
- Commands to run: `cargo fmt --check`, targeted `cargo test`, `cargo clippy -p skilllite --all-targets -- -D warnings`, `python3 scripts/validate_tasks.py`.
- Manual checks: re-read `handle_execute_code` and confirm it calls `effective_mcp_sandbox_level`.

## Regression Scope

- Areas likely affected: MCP `execute_code` only.
- Explicit non-goals: `run_skill` already uses `from_env_or_cli(None)`. Do not change CLI or SDK level selection.

## Links

- Source TODO section:
- Related PRs/issues:
- Related docs: `docs/en/ENV_REFERENCE.md`, `docs/zh/ENV_REFERENCE.md`, `docs/en/ARCHITECTURE.md`, `docs/zh/ARCHITECTURE.md`
