# TASK Card

## Metadata

- Task ID: `TASK-2026-094`
- Title: Redact subscription tokens only at a token boundary
- Status: `done`
- Priority: `P0`
- Owner: `agent`
- Contributors:
- Created: `2026-12-13`
- Target milestone:

## Problem

`redact_line` treats every `sk-` substring as a secret. Agent stdout that contains ordinary hyphenated words such as `task-123`, `ask-user`, or `disk-usage` is rewritten to `[redacted]` before it reaches the caller. Stream-json lines stay syntactically valid while their paths and text are silently wrong.

## Scope

- In scope:
  - Redact `sk-` only when it begins a token.
  - Keep `sk-ant-` and `sk-proj-` redaction, including non-ASCII neighbors.
  - Document the boundary in the EN/ZH architecture and home-node docs.
- Out of scope:
  - Codex `auth.json` writeback.
  - Changing which characters belong to a token body.

## Acceptance Criteria

- [x] `task-123`, `ask-user`, `disk-usage`, and `flask-cors` pass through unchanged.
- [x] A delimited `sk-ant-` or `sk-proj-` key, including one after CJK text, is still replaced with `[redacted]`.
- [x] A key that follows a kept hyphenated word is still redacted.
- [x] EN and ZH docs state that an ASCII letter, digit, or underscore before `sk-` keeps the text.

## Risks

- Risk: A secret glued to a preceding ASCII letter or digit is no longer redacted.
  - Impact: `xxsk-ant-secret` could leave the sandbox.
  - Mitigation: Quotes, spaces, `=`, and `:`, which are how keys appear in stream-json, still start a token. The previous substring rule corrupted normal agent output on the default path.

## Validation Plan

- Required tests: `cargo test -p skilllite-sandbox redact::`, `cargo test -p skilllite-sandbox`, `cargo test -p skilllite --test e2e_minimal`, `cargo fmt --all -- --check`, `cargo clippy -p skilllite-sandbox --all-targets -- -D warnings`
- Commands to run: recorded in STATUS.md after execution
- Manual checks: none

## Regression Scope

- Areas likely affected: `skilllite agent-sandbox` stdout and stderr excerpts
- Explicit non-goals: auth writeback, nftables, bash validation

## Links

- Source TODO section:
- Related PRs/issues: introduced by the Codex runtime change on main (`021d6e4`)
- Related docs: `docs/en/ARCHITECTURE.md`, `docs/zh/ARCHITECTURE.md`, `docs/en/HOME-NODE-CONNECT.md`, `docs/zh/HOME-NODE-CONNECT.md`
