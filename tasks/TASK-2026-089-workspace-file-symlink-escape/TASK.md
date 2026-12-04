# TASK Card

## Metadata

- Task ID: `TASK-2026-089`
- Title: Refuse workspace file tools that follow a symlink outside the workspace
- Status: `done`
- Priority: `P0`
- Owner: `agent`
- Contributors:
- Created: `2026-12-04`
- Target milestone:

## Problem

Agent workspace file tools lexically checked that a path stayed under the workspace, then `std::fs` followed symlinks. A symlink inside the workspace could overwrite or create a file outside it, and a directory symlink could be searched or listed as if its target were part of the workspace.

## Scope

- In scope:
  - `read_file`, `write_file` (including append), `search_replace`, and `insert_lines` path resolution
  - `grep_files` and `list_directory` walks that follow a child symlink out of the directory
- Out of scope:
  - Desktop IDE paths (PR #190), `memory_write` (PR #189), `write_output` / preview (PR #186)
  - Prompt files under `chat/prompts`
  - Explicit `SKILLLITE_OUTPUT_DIR` that the caller set outside the workspace

## Acceptance Criteria

- [x] `write_file` and append do not modify a file outside the workspace through a symlink
- [x] `write_file` does not create a file outside the workspace through a dangling symlink or a symlinked directory
- [x] `read_file` and `search_replace` do not follow that symlink
- [x] `grep_files` and `list_directory` do not follow a directory symlink that leaves the workspace
- [x] A symlink whose target stays inside the workspace can still be written
- [x] A normal Unicode file write still stores the original text
- [x] `..` traversal is still rejected

## Risks

- Risk: in-workspace symlinks that intentionally point at another checkout stop working when the target is outside the workspace
  - Impact: those writes and searches fail closed
  - Mitigation: symlinks whose canonical target stays inside the workspace still work

## Validation Plan

- Required tests: `cargo test -p skilllite-agent --lib extensions::builtin::file_ops::workspace_symlink_tests` and `cargo test -p skilllite-fs --lib`
- Commands to run: `cargo fmt --check` on touched Rust files, `cargo clippy -p skilllite-agent -p skilllite-fs --all-targets -- -D warnings`, `cargo test -p skilllite-agent --lib`
- Manual checks: before the resolver change, the new symlink tests failed because `write_file` returned success and `read_file` returned the outside bytes

## Regression Scope

- Areas likely affected: workspace file tools and directory listing / grep
- Explicit non-goals: do not fold this into PR #186 or PR #190; do not change the pre-existing `is_sensitive_write_path` shape

## Links

- Source TODO section:
- Related PRs/issues: PR #186, PR #189, PR #190
- Related docs: `docs/en/ARCHITECTURE.md`, `docs/zh/ARCHITECTURE.md`, `README.md`, `docs/zh/README.md`
