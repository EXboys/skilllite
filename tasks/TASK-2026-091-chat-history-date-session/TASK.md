# TASK Card

## Metadata

- Task ID: TASK-2026-091
- Title: Reject unsafe chat_history and chat_plan dates and session keys
- Status: `in_review`
- Priority: `P0`
- Owner: agent
- Contributors: agent
- Created: 2026-12-07
- Target milestone: next patch

## Problem

`chat_history` and `chat_plan` take a model-supplied `date` and `session_key`. `normalize_date` treated any 8-byte string as `YYYYMMDD` and sliced it at byte indexes 4 and 6. The Chinese date `1月2日` is 8 bytes, and index 6 falls inside `日`, so the tool panics and kills the agent process. A `session_key` containing `..` is joined onto the transcripts directory. With that directory present, `chat_history` read `/tmp/skilllite-outside-secret.jsonl` and returned `[user] SECRET`.

## Scope

- In scope:
  - Accept only `YYYY-MM-DD` and `YYYYMMDD` dates.
  - Reject an empty session key and any session key containing `/`, `\`, NUL, or `..`.
  - Keep a single-component Unicode session key such as `每日`.
  - Regression tests for the panic, the outside `.jsonl` read, and a valid Unicode session.
- Out of scope:
  - Transcript filename prefix matching (open PR #192).
  - Workspace, memory, and output symlink containment (open PRs #186, #189, #190, #191).
  - CLI `clear-session` when the operator passes a path-like session key.
  - The pre-existing `clippy::needless_bool` in `helpers.rs`.

## Acceptance Criteria

- [x] `chat_history` and `chat_plan` of date `1月2日` return a validation error and do not panic.
- [x] `chat_history` of session key `../../../../../tmp/skilllite-outside-secret` does not return the outside file contents.
- [x] A date containing `..` is rejected.
- [x] `2026-12-07`, `20261207`, and session key `每日` are still accepted.

## Risks

- Risk: a caller that passed a free-form date now gets a tool error.
  - Impact: the model must send `YYYY-MM-DD` or `YYYYMMDD`, which the tool schema already asked for.
  - Mitigation: the error names those two formats.
- Risk: a session key that intentionally contained `..` is rejected.
  - Impact: that key no longer reads or selects a transcript through this tool.
  - Mitigation: normal keys (`default`, `schedule-daily`, `每日`) stay valid.

## Validation Plan

- Required tests: `cargo test -p skilllite-agent --lib`
- Commands to run: `cargo fmt -p skilllite-agent -- --check`, `cargo clippy -p skilllite-agent --all-targets -- -D warnings`, `cargo test -p skilllite-agent --lib`, `python3 scripts/validate_tasks.py`
- Manual checks: the two new tests were run before the validators existed.

## Rollback Plan

Revert the date and session-key checks in `chat_data.rs`. No schema or on-disk migration.

## Dependencies

- None. Task numbers 075–090 stay reserved by unmerged PRs #177–#192.
