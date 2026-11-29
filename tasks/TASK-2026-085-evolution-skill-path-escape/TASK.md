# TASK Card

## Metadata

- Task ID: `TASK-2026-085`
- Title: Reject evolution skill paths that escape pending
- Status: `done`
- Priority: `P0`
- Owner: `cursor-automation`
- Contributors:
- Created: `2026-11-29`
- Target milestone:

## Problem

Skill synthesis writes an LLM-chosen `name` and `entry_point` under `_evolved/_pending`. `Path::join` replaces the pending directory when `entry_point` is absolute, and a name containing `..` still has `_evolved` as a lexical prefix, so `gatekeeper_l1_path` returns true. Before the fix, that join created `SKILL.md` outside the skills root and wrote an absolute entry script such as `/tmp/skilllite-pwn.py`.

## Scope

- In scope:
  - `generate_skill_inner` path resolution before any directory create or file write
  - A single-segment skill name, a relative entry script with only normal components, and an existing pending directory that is a symlink
- Out of scope:
  - Confirm/reject path joins already proposed in open PR #185
  - Workspace `write_file` symlink containment already proposed in open PR #132
  - `write_output` and preview symlink checks already proposed in open PR #186

## Acceptance Criteria

- [x] A generated name containing `..` does not create a directory outside `_pending`
- [x] An absolute `entry_point` does not create that file
- [x] A relative `entry_point` containing `..` is rejected
- [x] A pending skill directory that is a symlink to another directory is rejected
- [x] A Unicode name `报告` and entry `scripts/报告.py` still resolve inside `_pending`
- [x] `python3 scripts/validate_tasks.py` passes

## Risks

- Risk: Legitimate entry scripts live under `scripts/`.
  - Impact: Rejecting every slash would break the default `scripts/main.py` layout.
  - Mitigation: Allow multiple normal components and reject `..`, absolute paths, and prefixes.
- Risk: An existing real directory inside `_pending` must still be reusable.
  - Impact: Dedup of an already generated skill depends on that directory.
  - Mitigation: Only a symlink, or a canonical path outside `_pending`, is rejected.

## Validation Plan

- Required tests:
  - `cargo test -p skilllite-evolution --lib skill_synth::generate::tests`
- Commands to run:
  - `cargo fmt -p skilllite-evolution -- --check`
  - `cargo clippy -p skilllite-evolution --all-targets -- -D warnings`
  - `cargo test -p skilllite-evolution --lib`
  - `python3 scripts/validate_tasks.py`
- Manual checks:
  - Confirm the pre-fix join wrote `SKILL.md` outside the skills root and wrote `/tmp/skilllite-pwn.py`

## Regression Scope

- Areas likely affected:
  - Success-driven and failure-driven skill generation
- Explicit non-goals:
  - Sandbox nftables, session prefix, artifact temp paths, and pending confirm/reject already covered by open PRs

## Links

- Source TODO section:
- Related PRs/issues: open PRs #132, #185, and #186 cover different path checks
- Related docs:
