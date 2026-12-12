# Technical Context

## Current State

- Relevant crates/files: `crates/skilllite-sandbox/src/bash_validator.rs`, called from `crates/skilllite-agent/src/skills/executor.rs` and `crates/skilllite-commands/src/execute.rs`.
- Current behavior: `CHAIN_OPERATORS` includes `&&` but not `&`, `<`, or `>`. The accepted string is passed to `sh -c`.

## Architecture Fit

- Layer boundaries involved: validation stays in `skilllite-sandbox`. Callers already map `BashValidationError` to their crate errors.
- Interfaces to preserve: `validate_bash_command` signature and the existing chain-operator / blocked-prefix errors.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: Unquoted `&` in a URL is now a validation error. The quoted form `agent-browser open "https://example.com?a=1&b=2"` remains valid. This does not change `SKILLLITE_*` settings.

## Design Decisions

- Decision: Scan quotes and reject only unquoted `&`, `<`, and `>`.
  - Rationale: `sh -c` applies those characters even when they sit in a query string with no surrounding spaces. Quoted `&` is the safe way to pass a URL.
  - Alternatives considered: Reject every `&`, including quoted ones.
  - Why rejected: Quoted query strings are a real bash-tool input and are not executed as extra commands.

## Open Questions

- [x] None. The executed string is the same string the validator sees on the CLI path, and the agent rewrites only whitespace-separated output filenames after validation. An unquoted `&` is rejected before that rewrite.
