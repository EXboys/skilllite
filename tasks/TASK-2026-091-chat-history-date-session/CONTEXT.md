# Technical Context

## Current State

- Relevant crates/files: `crates/skilllite-agent/src/extensions/builtin/chat_data.rs`
- Current behavior: `normalize_date` accepts only ASCII `YYYY-MM-DD` and `YYYYMMDD`. `require_session_key` rejects empty keys and keys containing `/`, `\`, NUL, or `..`. Both `chat_history` and `chat_plan` call these helpers before building a path.

## Architecture Fit

- Layer boundaries involved: agent tool only. No crate dependency change.
- Interfaces to preserve: tool names `chat_history` and `chat_plan`, and optional arguments `date` and `session_key`.

## Dependency and Compatibility

- New dependencies: none.
- Backward compatibility notes: a free-form date or a path-like session key now returns `Invalid date` or `Invalid session_key` instead of panicking or reading outside the chat directory.

## Design Decisions

- Decision: validate the date as ASCII digits instead of slicing every 8-byte string.
  - Rationale: `1月2日` is 8 bytes and index 6 is inside `日`.
  - Alternatives considered: slice with `chars()` and still accept the text.
  - Why rejected: a non-date would still be joined into the transcript path.
- Decision: reject `..` and separators in `session_key` before `Path::join`.
  - Rationale: `transcripts/../../../../../tmp/skilllite-outside-secret.jsonl` exists when the transcripts directory exists, and `read_entries` returned that file.
  - Alternatives considered: canonicalize and compare a prefix after the join.
  - Why rejected: the tool only needs a single session name. Rejecting the bad name avoids the filesystem walk.

## Open Questions

- [x] Docs: the tool parameter text already required `YYYY-MM-DD` or `YYYYMMDD` and now matches the runtime. No command, env, or architecture doc change.
- [x] `structured-signal-first` and `capability-gap-evolution`: no new classification or tool.
