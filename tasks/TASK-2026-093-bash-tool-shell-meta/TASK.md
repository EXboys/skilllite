# TASK Card

## Metadata

- Task ID: `TASK-2026-093`
- Title: Reject unquoted shell metacharacters in bash-tool commands
- Status: `done`
- Priority: `P0`
- Owner: `agent`
- Contributors:
- Created: `2026-12-12`
- Target milestone:

## Problem

Bash-tool skills validate an LLM command, then run it with `sh -c`. The validator blocked `&&` but not a single `&`. `sh -c` treats that `&` as a command separator, including inside an unquoted URL query (`tool open https://example.com?q=1&echo INJECTED` runs `echo`). Unquoted `<` and `>` are redirection and can overwrite files.

## Scope

- In scope:
  - Reject unquoted `&`, `<`, and `>` in `validate_bash_command`.
  - Keep quoted `&` (URL query strings) accepted.
  - Reject an unclosed quote so a hidden `&` cannot slip through.
  - Regression tests, including a non-ASCII URL.
- Out of scope:
  - Replacing `sh -c` with a direct exec.
  - `run_command` shell scanning.
  - MCP `execute_code` sandbox level selection.

## Acceptance Criteria

- [x] `agent-browser open https://example.com?q=1&echo INJECTED` is rejected.
- [x] `agent-browser open x.com&echo INJECTED` is rejected.
- [x] Unquoted `>` and `<` are rejected.
- [x] `&` inside single or double quotes is still accepted.
- [x] An unclosed quote is rejected.
- [x] A quoted URL containing CJK text and `&` is accepted, and a fullwidth ampersand is rejected.

## Risks

- Risk: Legitimate unquoted query strings that previously ran will now be rejected.
  - Impact: The model must quote URLs that contain `&`. Those commands were already executed as extra shell commands.
  - Mitigation: Quoted forms stay valid. Docs state the quoting rule.

## Validation Plan

- Required tests: `cargo test -p skilllite-sandbox --lib bash_validator`
- Commands to run: `cargo fmt --all -- --check`, `cargo clippy -p skilllite-sandbox --all-targets -- -D warnings`, `cargo test -p skilllite-sandbox --lib bash_validator`
- Manual checks: `sh -c` reproduces the second command for an unquoted `&` before the fix.

## Regression Scope

- Areas likely affected: bash-tool command validation used by the agent executor and `skilllite bash`.
- Explicit non-goals: sandbox level policy, skill directory names, session path checks.

## Links

- Source TODO section:
- Related PRs/issues:
- Related docs: `docs/en/ARCHITECTURE.md`, `docs/zh/ARCHITECTURE.md`
