# PRD

## Background

Subscription sandbox stdout is redacted before the line callback. The Codex runtime widened the marker from `sk-ant-` to `sk-` so OpenAI keys (`sk-proj-…` and `sk-…`) are covered. The matcher searches for that substring anywhere in the line.

## Objective

Secret tokens that start with `sk-` are still replaced with `[redacted]`. Ordinary words that merely contain those three characters are copied through unchanged.

## Functional Requirements

- FR-1: Replace a token that begins with `sk-` with `[redacted]`, including `sk-ant-` and `sk-proj-`.
- FR-2: If the character immediately before `sk-` is an ASCII letter, digit, or `_`, copy that occurrence through and keep scanning.
- FR-3: Non-ASCII text around a real key stays on character boundaries.

## Non-Functional Requirements

- Security: Delimited subscription keys remain redacted. A key concatenated onto an ASCII word is not treated as a token.
- Performance: One forward scan, no extra allocation beyond the output string.
- Compatibility: Callers of `redact_line` keep the same signature.

## Constraints

- Technical: Token body stays ASCII alphanumeric, `_`, and `-`, matching the existing scanner.
- Timeline: Minimal fix on the current main line.

## Success Metrics

- Metric: Hyphenated words that contain `sk-` survive redaction.
- Baseline: `redact_line("task-123")` returns `ta[redacted]`.
- Target: `redact_line("task-123")` returns `task-123`, and `sk-proj-abc_1` is still redacted.

## Rollout

- Rollout plan: Ship with the sandbox crate. No env flag.
- Rollback plan: Revert the matcher to the substring search.
