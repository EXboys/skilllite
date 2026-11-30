# Technical Context

## Current State

- Relevant crates/files:
  - `crates/skilllite-commands/src/skill/add/discovery.rs`
  - `crates/skilllite-commands/src/skill/add/mod.rs` (`cmd_add`, `update_skill_from_source`)
  - `crates/skilllite-commands/src/skill/import_openclaw.rs`
- Current behavior: `copy_dir_filtered` uses `Path::is_dir` and `std::fs::copy`, both of which follow symlinks. There is no visited set. `copy_skill` deletes the destination before the copy starts.

## Architecture Fit

- Layer boundaries involved: command-layer skill install only. The sandbox runner is not on this path.
- Interfaces to preserve: `copy_skill(src, dest)` signature, exclude lists, and the `skilllite add` command flags.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: An escaping or dangling symlink now fails the copy before the existing install is removed. In-tree file symlinks are copied as regular files so the installed tree does not depend on the source path. Docs gain one sentence on the `skilllite add` line because install now refuses those links.

## Design Decisions

- Decision: Canonicalize each symlink and require `starts_with` of the skill root before any destination mutation.
  - Rationale: The host copy is unsandboxed. Following a link is what pulls host bytes into the skills root.
  - Alternatives considered: Skip every symlink, including in-tree links.
  - Why rejected: A relative link to `scripts/main.py` is a normal skill layout and should still install.
- Decision: Track canonical directories while walking so an in-tree directory symlink cannot recurse forever.
  - Rationale: `link -> .` is inside the root but still cycles if the walk follows it blindly.
  - Alternatives considered: Reject every directory symlink.
  - Why rejected: A directory link that stays inside the skill tree is not an escape. The cycle guard covers the hang.

## Open Questions

- [x] None for this fix.
