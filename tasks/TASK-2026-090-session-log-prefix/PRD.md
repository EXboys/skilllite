# PRD

## Background

Session transcripts and plans are stored as `{session_key}-YYYY-MM-DD.jsonl` (plans also allow `.json`). Readers and the desktop delete path treated the session key as a filename prefix. A shorter key that is a prefix of a longer key, followed by the date hyphen, selects the longer session's files.

The default schedule session key is `schedule-<job id>`. Two jobs named `daily` and `daily-report` produce `schedule-daily` and `schedule-daily-report`. Clearing or deleting the first session removes the second session's transcript and plan. Loading history for the first session mixes the second session's messages into the agent context.

## Objective

A session log belongs to a key only when the filename stem is exactly that key or that key plus one `-YYYY-MM-DD` suffix.

## Functional Requirements

- FR-1: Transcript listing for history, clear-session archive, and desktop delete returns only that session's `.jsonl` files.
- FR-2: Plan listing and desktop plan deletion return only that session's `.json` and `.jsonl` files.
- FR-3: Legacy `{session_key}.jsonl` remains part of the session and sorts before dated files.
- FR-4: A longer key such as `schedule-daily-report` keeps its own files when the shorter key is listed or deleted.

## Non-Functional Requirements

- Security: Deleting one session must not delete another session's transcript or plan. This is data-loss containment, not a new sandbox policy.
- Performance: Matching stays a single directory scan with a fixed string check.
- Compatibility: Files written by the current `{session_key}-YYYY-MM-DD` layout still match. No rename or migration.

## Constraints

- Technical: The desktop crate does not depend on `skilllite-executor`, so the matcher is duplicated there.
- Timeline: Minimal fix only. No session-key format change.

## Success Metrics

- Metric: `list_transcript_files` for `schedule-daily` in a directory that also contains `schedule-daily-report-2026-12-06.jsonl`
- Baseline: Before the fix the test assertion failed with both filenames in the result: `["schedule-daily-2026-12-06.jsonl", "schedule-daily-report-2026-12-06.jsonl"]`
- Target: The result contains only `schedule-daily-2026-12-06.jsonl`, and the other file's bytes are unchanged.

## Rollout

- Rollout plan: Ship with the library change. Existing files do not need rewriting.
- Rollback plan: Revert the matcher. No on-disk migration to undo.
