# PRD

## Background

Opening a workspace in the desktop IDE is a normal action. A cloned tree can contain a symlink. The IDE treated the symlink path as inside the workspace and then followed it.

## Objective

Refuse list, read, and write when any existing component of a desktop content path is a symlink.

## Functional Requirements

- FR-1: `write_workspace_text_file` and `read_workspace_text_file` refuse a symlink component.
- FR-2: Output, memory, and transcript log reads refuse a symlink anchor or component.
- FR-3: Directory listings skip symlink entries and do not walk a symlinked directory.
- FR-4: A regular file whose name is non-ASCII still reads and writes.

## Non-Functional Requirements

- Security: Default behavior becomes stricter. No new environment variable relaxes the check.
- Performance: One `symlink_metadata` per existing path component.
- Compatibility: In-workspace symlinks are no longer opened by these desktop paths.

## Constraints

- Technical: Keep the check in the desktop bridge. Do not change agent tool path checks in this task.
- Timeline: One fix.

## Success Metrics

- Metric: The outside file bytes are unchanged after a refused write, and a refused read error does not contain those bytes.
- Baseline: Before the fix, a lexical `starts_with` check returned true and `std::fs::write` replaced the outside bytes.

## Non-Goals

- Prompt files under `chat/prompts`.
- Hard links.
