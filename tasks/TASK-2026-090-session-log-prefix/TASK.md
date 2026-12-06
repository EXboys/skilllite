# TASK Card

## Metadata

- Task ID: `TASK-2026-090`
- Title: Keep a shorter session key from taking a longer session's logs
- Status: `done`
- Priority: `P0`
- Owner: `agent`
- Contributors:
- Created: `2026-12-06`
- Target milestone:

## Problem

Transcript and plan files are named `{session_key}-YYYY-MM-DD.jsonl`. Listing and deletion matched any filename that started with the session key. Session `schedule-daily` therefore included and, on clear or delete, archived or removed `schedule-daily-report-2026-12-06.jsonl`.

Scheduled jobs use `schedule-<job id>` when no session key is set. Job ids `daily` and `daily-report` are a normal pair. `clear-session` for the shorter key archives the longer session's transcript. Desktop session delete removes that transcript and the matching plan file.

## Scope

- In scope:
  - Match a log only when the stem is exactly `{session_key}` or `{session_key}-YYYY-MM-DD`.
  - Apply that rule to executor transcript listing, executor plan listing, desktop transcript listing, desktop plan deletion, and the desktop default-session plan fallback.
  - Regression tests, including a non-ASCII session key.
- Out of scope:
  - Renaming existing session keys.
  - Changing schedule job id validation.
  - Compaction ordering (open PR #157) and other session-file bugs already filed.

## Acceptance Criteria

- [x] `list_transcript_files("schedule-daily")` returns `schedule-daily-2026-12-06.jsonl` and not `schedule-daily-report-2026-12-06.jsonl`.
- [x] The longer session's file bytes stay in place, including non-ASCII text.
- [x] A session key `每日` matches `每日.jsonl` and `每日-2026-12-06.jsonl`, and not `每日-报告-2026-12-06.jsonl`.
- [x] `list_plan_files` and the desktop plan-name check use the same boundary.
- [x] Legacy `{session_key}.jsonl` and dated `s1-2026-01-01.jsonl` still belong to that session.

## Risks

- Risk: A file whose stem is `{session_key}-YYYY-MM-DD` with an invalid calendar date still matches.
  - Impact: A hand-built name such as `schedule-daily-2026-13-99.jsonl` is still treated as that session.
  - Mitigation: Real writers use `chrono`'s `%Y-%m-%d`. The check only needs to reject a longer key's extra segment. It does not accept `report-2026-12-06`.
- Risk: Desktop and executor each have a copy of the matcher.
  - Impact: A later edit could update only one copy.
  - Mitigation: Both copies have a regression test for `schedule-daily` versus `schedule-daily-report`. The desktop crate does not depend on `skilllite-executor`.

## Validation Plan

- Required tests: `cargo test -p skilllite-executor --lib`, desktop `list_transcript_paths` tests, `cargo fmt --check`, `cargo clippy -p skilllite-executor --all-targets -- -D warnings`
- Commands to run: recorded in STATUS.md after execution
- Manual checks: none. The failing test was run before the matcher change.

## Regression Scope

- Areas likely affected: `clear-session` archive, chat history load, desktop session delete, plan file listing
- Explicit non-goals: compaction marker ordering, `sessions.json` atomicity, artifact key prefixes

## Links

- Source TODO section:
- Related PRs/issues: schedule session key default is `schedule-<job id>` in `crates/skilllite-core/src/schedule.rs`
- Related docs: none. Command flags and documented clear-session meaning did not change.
