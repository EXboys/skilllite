# Technical Context

## Current State

- Relevant crates/files: `skilllite-assistant/src-tauri/src/skilllite_bridge/workspace.rs`
- Current behavior: `resolve_under_workspace` normalizes `.` and `..`, then checks `starts_with` on that lexical path. `read_output_file`, `read_memory_file`, and `read_log_file` join the relative path and use the same style of prefix check. Listings call `Path::is_dir`, which follows a directory symlink. `std::fs::write` and `std::fs::read_to_string` follow a file symlink.

## Architecture Fit

- Layer boundaries involved: Desktop bridge only. No crate dependency change.
- Interfaces to preserve: Relative workspace paths, the Chinese path-escape errors, and the sensitive-path block for `.env`, `.git/config`, `.key`, and `.pem`.

## Dependency and Compatibility

- New dependencies: none
- Backward compatibility notes: A path with a symlink component now fails these desktop operations. A regular file, including `报告.md`, is unchanged.

## Design Decisions

- Decision: Walk from the anchor with `symlink_metadata` and refuse the first symlink. Stop at the first missing component.
  - Rationale: The existing lexical check does not see the symlink target. Refusing the link avoids both the read and the write.
  - Alternatives considered: Canonicalize the final path and compare it with the root.
  - Why rejected: Canonicalize on a missing new file fails, and canonicalize follows the symlink, so the caller would still need a separate no-follow walk to know why it left the root.

## Open Questions

- [x] Prompt files under `chat/prompts` are out of scope for this change.
