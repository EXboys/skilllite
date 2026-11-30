# Review Report

## Scope Reviewed

- Files/modules: `crates/skilllite-commands/src/skill/add/discovery.rs`, install docs in `README.md`, `docs/zh/README.md`, `docs/en/GETTING_STARTED.md`, `docs/zh/GETTING_STARTED.md`
- Commits/changes: skill copy refuses a symlink whose canonical target leaves the skill directory, and stops an in-tree directory cycle

## Findings

- Critical: `copy_skill` followed symlinks. Before the fix, both reject tests panicked with `must fail: ()` because the copy returned `Ok(())`.
- Major: None remaining in this change.
- Minor: Workspace `cargo clippy --all-targets -- -D warnings` still reports pre-existing `ReindexMemory` dead_code in `migrate/openclaw.rs`. Not changed here.

## Quality Gates

- Architecture boundary checks: `pass` (copy stays in `skilllite-commands`; no new crate dependency)
- Security invariants: `pass` (install copy is stricter; sandbox levels are unchanged)
- Required tests executed: `pass`
- Docs sync (EN/ZH): `pass` (README and getting-started lines state that an outside symlink is refused)

## Test Evidence

- Commands run:
  - Before the fix: `cargo test -p skilllite-commands --lib copy_skill_ -- --test-threads=1`
  - After the fix: `cargo fmt -p skilllite-commands -- --check`
  - `cargo test -p skilllite-commands --lib`
  - `cargo clippy -p skilllite-commands --all-targets -- -D warnings -A dead_code`
- Key outputs:
  - Before: `symlink file must fail: ()` and `symlink dir must fail: ()`; result `1 passed; 2 failed`
  - After: `copy_skill_` filter `4 passed`; full lib `27 passed; 0 failed`
  - `cargo fmt -p skilllite-commands -- --check` exited 0
  - Clippy with the pre-existing dead_code lint allowed exited 0

## Decision

- Merge readiness: ready
- Follow-up actions: None. Do not treat an excluded directory name such as `node_modules` as an escape; those names are still skipped. Do not fold this into open PR #132.
