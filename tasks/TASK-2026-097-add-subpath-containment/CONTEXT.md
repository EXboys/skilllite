# Technical Context

## Current State

- Relevant crates/files:
  - `crates/skilllite-commands/src/skill/add/source.rs` (`parse_source` stores the raw subpath)
  - `crates/skilllite-commands/src/skill/add/discovery.rs` (`discover_skills` joins that subpath)
  - `crates/skilllite-commands/src/skill/add/mod.rs` (`cmd_add`, `update_skill_from_source`)
- Current behavior:
  - `https://github.com/example/repo/tree/main/../outside-skill` sets subpath `../outside-skill`.
  - `repo_dir.join("../outside-skill")` resolves beside the clone temp directory.
  - `Path::join` with subpath `/tmp/.../outside-skill` ignores `repo_dir`.
  - `--list` and install both use that escaped path. Reproduced on 2026-12-30: the outside marker `SECRET_MARKER_OUTSIDE_ADD` was copied into the project skills directory.

## Architecture Fit

- Layer boundaries involved: commands skill-add only.
- Interfaces to preserve: `cmd_add` and `update_skill_from_source` signatures.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: sources that already pointed at in-repo relative paths keep working. Traversal and absolute subpaths now fail instead of installing.

## Design Decisions

- Decision: Enforce containment in `discover_skills`, returning `Result`.
  - Rationale: both add and repair share discovery; zip extraction already fails closed at the equivalent boundary.
  - Alternatives considered: reject only in `parse_source`.
  - Why rejected: discovery also joins search-dir fallbacks and must still canonicalize symlink targets.

## Open Questions

- [x] Should `--list` also fail closed? Yes; listing an outside skill leaks its metadata.
