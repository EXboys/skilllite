# TASK Card

## Metadata

- Task ID: `TASK-2026-096`
- Title: Stop planner think-tag stripping from growing without bound
- Status: `in_review`
- Priority: `P0`
- Owner: `agent`
- Contributors:
- Created: `2026-12-29`
- Target milestone:

## Problem

`TaskPlanner::parse_task_list` strips `<think>…</think>` blocks before parsing the planner JSON. It finds the first `</think>` in the whole string, even when that closer appears before the matching `<think>`. When a planner response contains `</think>` and a later `<think>`, each loop copies the text between those tags and the string grows. Task planning is enabled by default, so a malformed reasoning response can hang `skilllite chat` until the process runs out of memory.

## Scope

- In scope:
  - Pair each `<think>` with a later `</think>` only.
  - Keep the existing unclosed-`<think>` behavior: drop from the opening tag onward.
  - Add a regression test that returns promptly for a reversed tag order, including non-ASCII text.
- Out of scope:
  - Evolution `strip_think_blocks` / `sanitize_visible_llm_text` (already searches for the closer after the opener).
  - UTF-8 debug preview slicing in `parse_task_list`.
  - Changing the default planning flag.

## Acceptance Criteria

- [x] A planner response with `</think>` before `<think>` returns instead of growing without bound.
- [x] A normal `<think>…</think>` prefix is still stripped and the JSON task array still parses.
- [x] An unclosed `<think>` still drops the trailing reasoning text.
- [x] Non-ASCII text around the tags does not panic.
- [x] `cargo test -p skilllite-agent parse_task_list` passes.

## Risks

- Risk: A reversed closer is left in the cleaned text and JSON extraction fails.
  - Impact: Planning falls back to a single task, which is the existing parse-failure path.
  - Mitigation: Keep fallback behavior; do not invent a second stripping pass in this change.

## Validation Plan

- Required tests:
  - `cargo fmt --all --check`
  - `cargo clippy -p skilllite-agent --all-targets -- -D warnings`
  - `cargo test -p skilllite-agent parse_task_list`
  - `cargo test -p skilllite-agent`
- Commands to run:
  - Same as required tests.
- Manual checks:
  - Confirm the reversed-tag regression test finishes in well under one second.

## Regression Scope

- Areas likely affected:
  - Agent task planning parse path.
- Explicit non-goals:
  - Evolution visible-text sanitizer.
  - Chat transcript rendering.

## Links

- Source TODO section: daily critical bug sweep
- Related PRs/issues:
- Related docs:

## Validation Evidence

- Before the fix, `timeout 5 cargo test -p skilllite-agent parse_task_list_returns_when_think_closer_precedes_opener -- --nocapture` exited 124 after printing `running 1 test` and never finishing.
- After the fix, the same reversed-tag input returns `No valid JSON task array found in LLM response`.
- `cargo fmt --all --check` passed.
- `cargo test -p skilllite-agent` passed: 251 tests.
- `cargo test` passed after symlinking `target/debug/skilllite` into the integration-test lookup directory.
- `cargo clippy --all-targets -- -D warnings` still fails on pre-existing `skilllite-agent` lints in `helpers.rs`, `registry.rs`, and `types/feedback.rs`. This change does not touch those files.
