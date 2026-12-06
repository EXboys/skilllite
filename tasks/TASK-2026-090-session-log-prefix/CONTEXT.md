# Technical Context

## Current State

- Relevant crates/files:
  - `crates/skilllite-executor/src/transcript.rs` (`list_transcript_files`, used by history load and `archive_transcript`)
  - `crates/skilllite-executor/src/plan.rs` (`list_plan_files`)
  - `skilllite-assistant/src-tauri/src/skilllite_bridge/transcript.rs` (`list_transcript_paths`)
  - `skilllite-assistant/src-tauri/src/skilllite_bridge/sessions.rs` (`delete_session` plan removal)
  - `skilllite-assistant/src-tauri/src/skilllite_bridge/workspace.rs` (default-session plan fallback)
  - `crates/skilllite-commands/src/schedule.rs` builds `schedule-<job id>` when `session_key` is empty
- Current behavior: A name that starts with the session key, or with `{session_key}-`, was accepted even when the remainder was another session key plus a date.

## Architecture Fit

- Layer boundaries involved: executor owns the engine listing. The desktop bridge duplicates listing because `skilllite-assistant` is not a workspace member and does not depend on `skilllite-executor`.
- Interfaces to preserve: `list_transcript_files`, `list_plan_files`, and `list_transcript_paths` keep their signatures. Dated files and the legacy `{session_key}.jsonl` file still match.

## Dependency and Compatibility

- New dependencies: none
- Backward compatibility notes: A file matches only when the stem is `{session_key}` or `{session_key}-YYYY-MM-DD` with ASCII digits. `{session_key}-report-YYYY-MM-DD` no longer matches. Writers already use `chrono` `%Y-%m-%d`, so stored logs for a real key still resolve.

## Design Decisions

- Decision: Compare the filename stem to the session key, then require the remainder to be empty or `-` plus a 10-character `YYYY-MM-DD` shape.
  - Rationale: The date suffix is the only extra segment the writers add. A longer session key leaves a non-date remainder such as `report-2026-12-06`.
  - Alternatives considered: Keep the prefix check and forbid hyphens in session keys.
  - Why rejected: Schedule ids and user session keys already contain hyphens (`schedule-daily`, `s-` plus hex). Rejecting hyphens would break those keys. A shared crate helper would add a dependency from the desktop crate into the workspace.

## Open Questions

- [x] None for this fix. Calendar-invalid dates are still accepted because writers do not emit them and they cannot be a longer key's extra segment.
