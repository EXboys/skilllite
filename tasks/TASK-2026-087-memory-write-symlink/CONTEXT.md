# Technical Context

## Current State

- Relevant crates/files: `crates/skilllite-agent/src/extensions/memory.rs`
- Current behavior: `resolve_memory_write_path` lexically collapses `rel_path`, rejects a symlinked memory root, and rejects any existing symlink component. The write and the FTS key use that collapsed path.

## Architecture Fit

- Layer boundaries involved: agent tool only. No crate dependency change.
- Interfaces to preserve: `memory_write` arguments `rel_path`, `content`, and `append`.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: `foo/../bar.md` now stores `bar.md`. A symlink that previously received the write is refused.

## Design Decisions

- Decision: collapse `..` before touching the filesystem, then refuse symlinks on the collapsed path.
  - Rationale: writing the raw path lets `sub/../escaped.md` pass the lexical check and land outside memory when `sub` is a symlink.
  - Alternatives considered: reject every `..` component.
  - Why rejected: collapsing preserves the previous in-memory meaning of `notes/../主题.md` without following links.
- Decision: treat a symlinked `memory` directory as an escape.
  - Rationale: `memory_write` would otherwise follow that link for every relative name, including names such as `.ssh/authorized_keys` when the link points at the home directory.

## Open Questions

- [x] Docs: EN and ZH architecture tables now state the refusal. No command or env change.
- [x] `structured-signal-first` and `capability-gap-evolution`: no new classification or tool.
