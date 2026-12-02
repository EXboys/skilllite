# PRD

## Background

`memory_write` is a default agent tool. Its comment says the path must stay inside the memory directory. The check only compared a lexical `..` collapse, then `std::fs::write` followed symlinks.

## Objective

A `memory_write` call either stores a regular file inside the real memory directory or returns `Path escapes memory directory` without changing anything outside that directory.

## Functional Requirements

- FR-1: Reject absolute paths, NUL, and a relative path that lexically leaves the memory directory.
- FR-2: Reject a symlink at the memory directory or at any existing component of the relative path.
- FR-3: Write `..` and `.` only after lexical collapse, and write that collapsed path.
- FR-4: Keep Unicode relative paths and Unicode file contents.

## Non-Functional Requirements

- Security: the write path is the canonical memory root joined with the collapsed relative path.
- Performance: one `symlink_metadata` per existing path component.
- Compatibility: in-directory regular files, including nested directories, still overwrite or append.

## Constraints

- Technical: stay inside `skilllite-agent`. Do not change sandbox policy or crate dependencies.
- Timeline: one patch.

## Success Metrics

- Metric: the four escape tests fail on the old writer and pass after the resolver.
- Baseline: before the fix, symlink file, symlink directory, lexical `..` through a symlink, and a symlinked memory directory all returned `Ok(Successfully wrote 5 chars...)`.

## Rollout

Ship with the agent crate. No flag.
