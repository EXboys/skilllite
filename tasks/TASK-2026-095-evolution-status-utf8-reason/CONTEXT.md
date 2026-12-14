# Technical Context

## Current State

- Relevant crates/files: `crates/skilllite-commands/src/evolution_status.rs` (`cmd_status_human`).
- Current behavior: `reason.len() > 50` selects `&reason[..47]`. `log_evolution_event` stores parse-failure reasons that include up to 200 characters of raw model text. A reproduced string `parse error — raw: ` plus 80 `中` is 261 bytes and is not a character boundary at byte 47.

## Architecture Fit

- Layer boundaries involved: commands only. No new crate dependency.
- Interfaces to preserve: `cmd_status`, `build_evolution_status_snapshot`, and the JSON status payload.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: human status text for non-ASCII reasons may be a few bytes shorter at the cut. ASCII clipping length stays the same.

## Design Decisions

- Decision: walk backward from byte 47 to a character boundary, then append `...`.
  - Rationale: matches the existing desktop helper in `evolution_desktop.rs` and the Rust convention against display byte slices.
  - Alternatives considered: `chars().take(n)` counted by characters instead of bytes.
  - Why rejected: the existing preview budget is a byte length (50 / 47). Character counting would change ASCII clipping length.

## Open Questions

- [x] Structured-signal-first: N/A. This does not classify outcomes or completion.
- [x] Capability-gap evolution: N/A. No new script or tool is required.
- [x] Docs sync: N/A. No command, flag, env var, or documented output contract changes. The human report still prints a shortened reason.
