# Technical Context

## Current State

- Relevant crates/files:
  - `crates/skilllite-evolution/src/skill_synth/generate.rs`
  - `crates/skilllite-evolution/src/gatekeeper.rs`
- Current behavior: `pending_dir.join(name)` and `skill_dir.join(entry_point)` feed `create_dir_all` and `skilllite_fs::write_file`. `gatekeeper_l1_path` uses `Path::starts_with` without removing `..`.

## Architecture Fit

- Layer boundaries involved: evolution skill synthesis only. No new crate dependency.
- Interfaces to preserve: generated skill JSON fields, pending confirm/reject, and the `scripts/main.py` entry layout.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: Names and entry paths that leave `_pending` now fail closed. In-directory scripts, including `scripts/报告.py`, still resolve. Docs and env defaults are unchanged because generated skills were already supposed to stay under `_pending`.

## Design Decisions

- Decision: Require one normal name segment and only normal entry components, then reject an existing symlink directory.
  - Rationale: Absolute `Path::join` drops the base path. A lexical prefix check still matches a path that contains `..`. The symlink check covers a directory that is already planted inside `_pending`.
  - Alternatives considered: Canonicalize every missing path, or change `gatekeeper_l1_path` for every evolution writer.
  - Why rejected: A file that does not exist yet has no canonical path. Other gatekeeper callers join fixed names, not model-controlled skill paths. Confirm/reject stays in open PR #185.
- Decision: Return `Ok(None)` from `generate_skill_inner` when the path is rejected.
  - Rationale: The same function already skips L3 and incomplete-document results without aborting the rest of the evolution run.
  - Alternatives considered: Return `Err` and stop the whole run.
  - Why rejected: One bad model response should not discard the rest of the run. The write still does not happen.

## Open Questions

- [x] None for this fix.
