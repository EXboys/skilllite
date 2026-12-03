# TASK Card

## Metadata

- Task ID: TASK-2026-088
- Title: Refuse desktop IDE paths that follow a symlink outside the workspace
- Status: `done`
- Priority: `P0`
- Owner: agent
- Contributors:
- Created: 2026-12-03
- Target milestone:

## Problem

The desktop IDE resolves a workspace path lexically, then `std::fs` reads and writes follow symlinks. A file or directory named inside the workspace can point at a file outside it. Saving or opening that path overwrites or returns the outside file.

## Scope

- In scope:
  - Workspace text read, write, and path resolve
  - Output and memory reads used by the desktop recent-file views
  - Transcript log reads
  - Workspace, output, memory, and transcript listings
- Out of scope:
  - Agent tool symlink checks already proposed in open PRs
  - Prompt artifact files under `chat/prompts`
  - Replacing an in-workspace symlink with a regular file

## Acceptance Criteria

- [x] Writing `leak` when it is a symlink does not change the target file
- [x] Writing `sub/secret.md` when `sub` is a symlink directory does not change the outside file
- [x] Reading those paths returns an error and does not include the outside bytes
- [x] The file tree does not list the symlink or the names inside a symlinked directory
- [x] Reading an output symlink file, or a file through a symlinked `output` directory, is refused
- [x] `报告.md` still stores `保留 中文 😀`

## Risks

- Risk: A user who intentionally kept a symlink inside the workspace can no longer open it in the IDE
  - Impact: They must open the real file instead
  - Mitigation: The error names the symlink rejection. Regular files are unchanged

## Validation Plan

- Required tests: `cargo test --manifest-path skilllite-assistant/src-tauri/Cargo.toml --lib workspace_path_tests`
- Commands to run: fmt, the workspace path tests, and clippy for the assistant package
- Manual checks: none beyond the unit tests

## Regression Scope

- Areas likely affected:
  - Desktop IDE file tree and editor save
  - Recent output, memory, and transcript reads
- Explicit non-goals:
  - Agent `write_file`, `write_output`, and `memory_write` (separate open PRs)
  - Sandbox network policy

## Links

- Source TODO section: N/A
- Related PRs/issues: Do not fold into #132, #186, or #189
- Related docs: `README.md`, `docs/zh/README.md`, `skilllite-assistant/README.md`
