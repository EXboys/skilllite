# TASK Card

## Metadata

- Task ID: `TASK-2026-095`
- Title: Keep evolution status reason clipping on UTF-8 boundaries
- Status: `done`
- Priority: `P0`
- Owner: `agent`
- Contributors: Cursor automation
- Created: `2026-12-14`
- Target milestone: Critical bug fix

## Problem

`skilllite evolution status` (the default human report, not `--json`) clips each recent `evolution_log.reason` with `&reason[..47]` when the string is longer than 50 bytes. Evolution failure logs store the raw model text (`format!("{} — raw: {:.200}", error, content)`). A Chinese or emoji reason whose byte 47 falls inside a character panics, so the status command aborts instead of printing the report.

## Scope

- In scope: UTF-8-safe clipping of the human-readable reason preview in `cmd_status_human`.
- Out of scope: JSON status (`--json` already returns the full reason), evolution log schema, planner think-tag parsing, and other display truncations.

## Acceptance Criteria

- [x] A reason longer than 50 bytes that is not a character boundary at byte 47 does not panic.
- [x] The preview still ends with `...` and the kept prefix is a prefix of the original reason.
- [x] ASCII reasons longer than 50 bytes still keep 47 bytes plus `...`.
- [x] Reasons of 50 bytes or fewer are unchanged.

## Risks

- Risk: the kept prefix can be a few bytes shorter than 47 when the cut lands inside a multi-byte character.
  - Impact: low; only the status preview length changes.
  - Mitigation: walk back to the previous character boundary and keep the same `...` suffix.

## Validation Plan

- Required tests: `cargo test -p skilllite-commands clip_status_reason`; falsify by forcing the old byte slice and confirming the test panics.
- Commands to run: `cargo fmt --all -- --check`; `cargo clippy -p skilllite-commands --all-targets -- -D warnings`; `cargo test -p skilllite-commands`; `python3 scripts/validate_tasks.py`.
- Manual checks: re-read the clip helper and the call site; re-read `tasks/board.md` after the status update.

## Validation Evidence

- Falsification: `clip_status_reason` forced back to `&reason[..47]`. `cargo test -p skilllite-commands --features agent clip_status_reason_does_not_panic` exited 101. Panic: `end byte index 47 is not a char boundary; it is inside '中' (bytes 45..48 of string)` at `evolution_status.rs`. The safe boundary walk was restored before the passing run.
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy -p skilllite-commands --features agent --all-targets --no-deps -- -D warnings`: exit 0. `cargo clippy -p skilllite-commands --features agent --all-targets -- -D warnings` still fails only on the pre-existing `clippy::needless_bool` in `crates/skilllite-agent/src/extensions/builtin/helpers.rs:44`. That lint is not part of this change.
- `cargo test -p skilllite-commands --features agent`: exit 0. 43 lib tests passed, including both `clip_status_reason_*` tests. Doc-tests: 0.
- `cargo test --workspace --features agent`: exit 0 after linking `target/debug/skilllite` next to each integration-test harness directory. Every `test result` line was `ok` (no failures). The first attempt exited 101 only because `cli_basic` could not see that binary.
- `python3 scripts/validate_tasks.py`: exit 0, 76 task directories checked.

## Regression Scope

- Areas likely affected: human-readable `skilllite evolution status` event lines.
- Explicit non-goals: `--json` payload shape, desktop snapshot fields, and log write format.

## Links

- Source TODO section: N/A
- Related PRs/issues: TASK-2026-066 fixed a similar `String::truncate` panic on the manual-trigger log path and did not cover this status printer.
- Related docs: `spec/verification-integrity.md`, `spec/rust-conventions.md`, `spec/testing-policy.md`
