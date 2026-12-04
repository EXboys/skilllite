# PRD

## Background

Workspace file tools treated a lexical prefix check as proof that a path stayed inside the workspace. `std::fs::write`, `read_to_string`, and directory walks follow symlinks, so a link checked as inside the workspace can name a file outside it.

## Objective

A workspace file tool must not read, write, search, or list a symlink target that leaves the workspace.

## Functional Requirements

- FR-1: `write_file` and append refuse a symlink component whose canonical target is outside the workspace, and leave the outside file unchanged.
- FR-2: `write_file` refuses a dangling symlink instead of creating the missing target.
- FR-3: `read_file` and `search_replace` use the same refusal.
- FR-4: `grep_files` and `list_directory` skip a symlink whose target leaves the directory being walked.
- FR-5: A symlink that resolves inside the workspace, a normal relative path, and a non-ASCII filename still work.

## Non-Functional Requirements

- Security: default behavior is stricter. No new approval bypass.
- Performance: one `symlink_metadata` per existing path component, or per directory entry.
- Compatibility: explicit `SKILLLITE_OUTPUT_DIR` outside the workspace stays a caller-selected output root. Child symlinks that leave that root are still refused.

## Constraints

- Technical: do not depend on the unmerged `reject_symlink_escape` helper in PR #186. Dangling symlinks must be refused, because `Path::exists` is false for them and `std::fs::write` still creates the target.
- Timeline: one fix on current `main`.

## Success Metrics

- Metric: symlink writes and reads that leave the workspace
- Baseline: `write_file` returned `Successfully wrote ...` and the outside file changed; `read_file` returned the outside bytes
- Target: those calls return an error containing `symlink`, and the outside bytes stay unchanged

## Rollout

- Rollout plan: ship with the agent and fs crates
- Rollback plan: revert this change; lexical containment returns
