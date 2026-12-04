# Technical Context

## Current State

- Relevant crates/files: `crates/skilllite-agent/src/extensions/builtin/helpers.rs`, `crates/skilllite-agent/src/extensions/builtin/file_ops/mod.rs`, `crates/skilllite-fs/src/dir.rs`, `crates/skilllite-fs/src/grep.rs`
- Current behavior before the fix: `resolve_within_workspace` normalized `.` and `..`, then used `Path::starts_with`. `skilllite_fs::write_file` calls `std::fs::write`, which follows symlinks. `grep_directory` and `directory_tree` treat a symlink directory as a real directory because `Path::is_dir` follows links.

## Architecture Fit

- Layer boundaries involved: agent builtin tools call `skilllite-fs`. No new crate dependency and no agent-loop tool-name branch.
- Interfaces to preserve: `resolve_within_workspace` still rejects `..` escapes and still tells `write_file` to use `write_output` when the lexical path is the output directory. `resolve_within_workspace_or_output` must not turn a symlink error into an output-directory write.

## Dependency and Compatibility

- New dependencies: none
- Backward compatibility notes: writes through an in-workspace symlink still update the inside target. Symlinks that leave the workspace now fail. An explicit output directory may still live outside the workspace.

## Design Decisions

- Decision: walk each existing component with `symlink_metadata`, allow a symlink only when `canonicalize` stays under the root, and refuse a dangling symlink.
  - Rationale: `canonicalize` of the nearest existing ancestor misses a dangling symlink, and `std::fs::write` creates that target.
  - Alternatives considered: reuse only the nearest-existing-ancestor check from PR #186.
  - Why rejected: that check returns success for a dangling symlink because `Path::exists` follows the link and reports that the target is missing.
- Decision: directory walks skip an entry whose symlink target leaves the walk root.
  - Rationale: `grep_files(".")` and `list_directory` never pass the child path through `resolve_within_workspace`.
  - Alternatives considered: reject every symlink, including ones that stay inside the workspace.
  - Why rejected: an inside symlink is a normal workspace file and the direct write path still allows it.

## Open Questions

- [x] None remaining for this fix.
