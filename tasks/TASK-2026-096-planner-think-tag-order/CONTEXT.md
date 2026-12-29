# Technical Context

## Current State

- Relevant crates/files: `crates/skilllite-agent/src/task_planner.rs` (`parse_task_list`).
- Current behavior: The strip loop uses `cleaned.find("</think>")` from the beginning of the string. Evolution already uses `strip_paired_xml_block`, which searches for the closer only after the opener.

## Architecture Fit

- Layer boundaries involved: `skilllite-agent` planner only.
- Interfaces to preserve: `parse_task_list` remains crate-private and still returns `Result<Vec<Task>>`.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: Normal `<think>reason</think>[{...}]` responses stay valid. Reversed tags may leave a stray closer; JSON extraction or the existing fallback then applies.

## Design Decisions

- Decision: Search for `</think>` in the suffix after the current `<think>`.
  - Rationale: Matches the evolution sanitizer and makes every successful strip shrink or keep the string, so the loop terminates.
  - Alternatives considered: Cap the loop iteration count; strip orphan closers first.
  - Why rejected: An iteration cap still leaves a wrong parse and hides the pairing bug. Orphan-closer stripping is a wider behavior change than this hang fix.

## Open Questions

- [x] Does evolution share this loop? No. `strip_paired_xml_block` already searches after the opener.
