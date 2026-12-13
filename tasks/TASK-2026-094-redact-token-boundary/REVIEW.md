# Review Report

## Scope Reviewed

- Files/modules: `crates/skilllite-sandbox/src/agent_run/redact.rs`, EN/ZH `ARCHITECTURE.md`, EN/ZH `HOME-NODE-CONNECT.md`
- Commits/changes: token-boundary redaction for subscription sandbox stdout

## Findings

- Critical: none remaining. The substring matcher was the bug under review.
- Major: none
- Minor: none

## Quality Gates

- Architecture boundary checks: `pass`
- Security invariants: `pass`
- Required tests executed: `pass`
- Docs sync (EN/ZH): `pass`

## Test Evidence

- Commands run:
  - `cargo fmt --all -- --check` (exit 0)
  - `cargo clippy -p skilllite-sandbox --all-targets -- -D warnings` (exit 0)
  - `cargo test -p skilllite-sandbox` (exit 0)
  - `cargo test -p skilllite --test e2e_minimal` (exit 0, after linking `target/debug/skilllite` next to the test harness)
  - Falsification: `token_starts_at` forced to `true`, then `cargo test -p skilllite-sandbox --lib keeps_hyphenated` (exit 101)
  - `cargo clippy --all-targets -- -D warnings` fails only in pre-existing `crates/skilllite-agent/src/extensions/builtin/helpers.rs:44` (`clippy::needless_bool`). Not part of this change.
- Key outputs:
  - With the boundary removed, `keeps_hyphenated_words_that_only_contain_the_marker` failed: left `ta[redacted]`, right `task-123`.
  - `skilllite-sandbox` lib: `test result: ok. 116 passed; 0 failed; 0 ignored`
  - `e2e_minimal`: `test result: ok. 2 passed; 0 failed`
- Falsifiability: `keeps_hyphenated_words_that_only_contain_the_marker` fails if `sk-` matches inside `task-123`. `redacts_a_delimited_key_after_a_hyphenated_word` fails if `sk-proj-abc_1` or `sk-ant-abc` stays visible.

## Decision

- Merge readiness: `ready`
- Follow-up actions: none. A key glued to a preceding ASCII letter (`xxsk-ant-secret`) is intentionally left visible because `task-proj-` contains the longer prefix.

## Security policy note

- What changed: stdout redaction no longer treats `sk-` as a substring of an ASCII identifier. Delimited `sk-`, `sk-ant-`, and `sk-proj-` tokens are still replaced.
- Default sandbox mounts, network policy, and `SKILLLITE_*` settings are unchanged. A secret concatenated onto a letter or digit can pass through. Keys after whitespace, quotes, `=`, `:`, or non-ASCII characters still redact.
