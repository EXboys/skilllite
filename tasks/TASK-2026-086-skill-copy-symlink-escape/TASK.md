# TASK Card

## Metadata

- Task ID: `TASK-2026-086`
- Title: Refuse skill-install symlinks that escape the skill tree
- Status: `done`
- Priority: `P0`
- Owner: `cursor-automation`
- Contributors:
- Created: `2026-11-30`
- Target milestone:

## Problem

`skilllite add` and OpenClaw skill import copy a skill tree with `copy_dir_filtered`. `Path::is_dir` and `std::fs::copy` follow symlinks. A skill directory that contains a symlink to a file or directory outside that tree is copied as real content into the destination. Before the fix, a symlink named `leak` whose target holds `保留 中文` made `copy_skill` return `Ok(())`. A symlink to a directory copies that outside directory as well. A symlink back to an ancestor recurses without a visited set.

## Scope

- In scope:
  - `copy_skill` / `walk_skill_tree` used by `skilllite add` and OpenClaw skill import
  - Reject a symlink whose canonical target is outside the source skill directory, before the destination is replaced
  - Stop in-tree directory symlink cycles
  - Keep copying ordinary files, including a Unicode script name such as `scripts/报告.py`
- Out of scope:
  - Open PRs #132 and #177–#187
  - Zip extraction (`enclosed_name` already rejects `..`)
  - Agent `write_file` / `write_output` containment
  - Replacing in-tree symlinks with a preserved symlink on Windows

## Acceptance Criteria

- [x] A symlink file that points outside the skill directory does not replace an existing destination and does not change the outside file
- [x] A symlink directory that points outside the skill directory does not copy that directory
- [x] An ordinary Unicode file inside the skill directory still copies
- [x] An in-tree file symlink still copies its target bytes
- [x] An in-tree directory symlink cycle finishes and does not keep growing the destination
- [x] `python3 scripts/validate_tasks.py` passes

## Risks

- Risk: A skill that intentionally links to a file outside its directory no longer installs.
  - Impact: Install fails closed instead of copying host bytes into the skills root.
  - Mitigation: The error names the symlink path. In-tree links still copy.
- Risk: A dangling symlink now fails the copy.
  - Impact: An incomplete skill tree is not installed as a partial success.
  - Mitigation: The check runs before `remove_dir_all` on the destination.

## Validation Plan

- Required tests:
  - `cargo test -p skilllite-commands --lib copy_skill_`
- Commands to run:
  - `cargo fmt -p skilllite-commands -- --check`
  - `cargo clippy -p skilllite-commands --all-targets -- -D warnings`
  - `cargo test -p skilllite-commands --lib`
  - `python3 scripts/validate_tasks.py`
- Manual checks:
  - Confirm the pre-fix test copies outside bytes into the destination

## Regression Scope

- Areas likely affected:
  - `skilllite add` local, git, and zip skill copy
  - `cmd_import_openclaw_skills` via `copy_skill`
- Explicit non-goals:
  - Sandbox, session, artifact, and evolution path fixes already covered by open PRs

## Links

- Source TODO section:
- Related PRs/issues: Do not fold into #132 or #184. Those cover different joins.
- Related docs: `README.md`, `docs/zh/README.md`, `docs/en/GETTING_STARTED.md`, `docs/zh/GETTING_STARTED.md`
