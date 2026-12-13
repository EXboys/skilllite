# Technical Context

## Current State

- Relevant crates/files: `crates/skilllite-sandbox/src/agent_run/redact.rs`. `run_unix` applies `redact_line` to every stdout line and to the stderr excerpt.
- Current behavior: `str::find("sk-")` matches inside `task-`, `ask-`, `disk-`, `mask-`, `flask-`, and `risk-`. The body scanner then consumes the following ASCII run, so `task-123` becomes `ta[redacted]`.

## Architecture Fit

- Layer boundaries involved: `skilllite-sandbox` agent-run output only. Skill `execute()` does not call this function.
- Interfaces to preserve: `pub fn redact_line(line: &str) -> String`.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: Lines that embedded a real key inside an ASCII word change from redacted to visible. Lines that contain a delimited key stay redacted.

## Design Decisions

- Decision: A token starts at the beginning of the line or after a character other than an ASCII letter, digit, or `_`.
  - Rationale: That matches the documented rule, "tokens that start with `sk-`". A failed boundary copies the `sk-` bytes through so the tail cannot be scanned again as its own key (`task-123` must not become a second match on `sk-123`).
  - Alternatives considered: Require `sk-ant-` or `sk-proj-` anywhere in the line, in addition to a boundary `sk-`.
  - Why rejected: `task-proj-` and `task-ant-` contain those longer prefixes and are normal identifiers.

## Open Questions

- [x] None. The body character class stays as it is.
