# TASK Card

## Metadata

- Task ID: TASK-2026-087
- Title: Keep memory_write inside the memory directory
- Status: `in_review`
- Priority: `P0`
- Owner: agent
- Contributors: agent
- Created: 2026-12-02
- Target milestone: next patch

## Problem

`memory_write` checks a lexical normalization of `rel_path`, then writes the original path. A symlink inside `chat/memory`, or a `memory` directory that is itself a symlink, makes that write follow the link and overwrite a file outside the memory directory. A path such as `sub/../escaped.md` still passes the lexical check when `sub` is a symlink, and the raw path is what gets written.

## Scope

- In scope:
  - Resolve `memory_write` to a regular file under the real memory directory.
  - Reject symlink components and a symlinked memory directory.
  - Collapse `..` lexically before the write so a symlink cannot retarget `..`.
  - Regression tests, including a non-ASCII relative path.
  - EN/ZH architecture note for the refusal.
- Out of scope:
  - `write_file` / `search_replace` workspace symlink containment (open PR #132).
  - `write_output` / preview symlink containment (open PR #186).
  - Skill install, pending-skill, and generated-skill path escapes (open PRs #184–#188).
  - `reindex_memory_markdown_files` reading through a symlink.
  - Unused `write_structured_experience`.

## Acceptance Criteria

- [x] `memory_write` of a symlink file does not change the symlink target.
- [x] `memory_write` of a file under a symlinked subdirectory does not create that file outside memory.
- [x] `sub/../escaped.md` through a symlinked `sub` does not create a file outside memory.
- [x] A symlinked `memory` directory is refused and the target is unchanged.
- [x] `../../escaped.md` is still refused.
- [x] `偏好/主题.md` with content `保留 中文 😀` still writes inside memory.

## Risks

- Risk: callers that used `..` inside an otherwise in-memory path now write the lexically collapsed path.
  - Impact: `notes/../主题.md` stores `主题.md` instead of walking a symlink.
  - Mitigation: the stored key is the collapsed relative path, and the regression covers that case.
- Risk: a memory directory the user intentionally symlinked elsewhere is refused.
  - Impact: that setup stops receiving writes until `memory` is a real directory.
  - Mitigation: the tool error names the escape, and normal nested files still work.

## Validation Plan

- Required tests: `cargo test -p skilllite-agent --lib`
- Commands to run: `cargo fmt -p skilllite-agent -- --check`, `cargo clippy -p skilllite-agent --all-targets -- -D warnings`, `cargo test -p skilllite-agent --lib`, `python3 scripts/validate_tasks.py`
- Manual checks: failing tests were run before the resolver existed.

## Rollback Plan

Revert the `memory_write` resolver and the architecture table rows. No schema or on-disk migration.

## Dependencies

- None. Task numbers 075–086 stay reserved by unmerged PRs #177–#188.
